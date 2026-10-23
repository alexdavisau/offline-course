//! The Insights read path (Plan 2g, spec §3.4 and §3.6): everything one
//! computation needs, read from the server's stores into an [`Input`].
//!
//! - **The events, once, in pages.** `MAX(seq)` is taken first
//!   ([`ProgressStore::max_seq_all`]), then pages of `seq` up to it
//!   ([`ProgressStore::events_page_all`]), each under one hold of the
//!   store's lock, released between pages, so a learner's Check waits at
//!   most one page and rows appended during the walk wait for the next
//!   one. Nothing calls `events_for` (the `assign::progress` shape).
//! - **The lesson opens**, by rowid, in pages the same way.
//! - **The module set** (one snapshot), the course rows (visibility,
//!   when each became active, which are removed), the live assignments
//!   and whom they reach, the users, and the event tables.
//!
//! **Read only.** Nothing here writes: the event tables come from
//! [`EventStore::table_meta`], not `EventStore::list`, which closes idle
//! events as it reads (controller ruling, overriding M11).
//!
//! **Server role only.** `lesson_opens` and the course store exist on the
//! server only, so [`gather`] refuses the local role with an error rather
//! than returning an empty or partial picture.
//!
//! [`ProgressStore::max_seq_all`]: crate::progress::ProgressStore::max_seq_all
//! [`ProgressStore::events_page_all`]: crate::progress::ProgressStore::events_page_all
//! [`EventStore::table_meta`]: crate::eventmode::EventStore::table_meta

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::Context;

use super::{Input, INSIGHTS_PAGE_ROWS};
use crate::courses::visibility::Visibility;
use crate::web::{AppState, LibrarySource, ModuleSet};

/// How one [`gather_with`] read went: for the lock-hold bench (spec
/// example 12) and its tests.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReadStats {
    /// Pages read under the progress store's lock: event pages and open
    /// pages.
    pub pages: usize,
    /// The longest single page call, lock wait included (an upper bound on
    /// how long it held the lock).
    pub longest_hold: Duration,
}

/// Reads everything one Insights computation needs, in pages of
/// [`INSIGHTS_PAGE_ROWS`]. Blocking: run it in `spawn_blocking`.
pub fn gather(state: &AppState) -> anyhow::Result<Input> {
    Ok(gather_with(
        state,
        state.modules.snapshot(),
        INSIGHTS_PAGE_ROWS,
        &mut || {},
    )?
    .0)
}

/// [`gather`] over the module set `modules` (the cache passes the one it
/// keys the result by, so there is a single snapshot), in pages of
/// `page_rows`, calling `between_pages` after each page of events that has
/// another after it (while the store's lock is not held). A test and
/// bench seam.
#[doc(hidden)]
pub fn gather_with(
    state: &AppState,
    modules: Arc<ModuleSet>,
    page_rows: usize,
    between_pages: &mut dyn FnMut(),
) -> anyhow::Result<(Input, ReadStats)> {
    if !state.is_server() {
        anyhow::bail!("Insights reads the server's stores, and this is the local app");
    }
    let server = state
        .server
        .as_deref()
        .context("the server role has no server state")?;
    let page_rows = page_rows.max(1);
    let store = &state.store;
    let mut stats = ReadStats::default();
    let timed = |stats: &mut ReadStats, t: Instant| {
        stats.pages += 1;
        stats.longest_hold = stats.longest_hold.max(t.elapsed());
    };

    // 1. The events, up to the MAX(seq) taken now.
    let upto = store
        .max_seq_all()
        .context("couldn't read the event table")?;
    let (mut events, mut rows_read, mut skipped_rows) = (Vec::new(), 0, 0);
    let mut after = 0;
    while after < upto {
        let t = Instant::now();
        let page = store
            .events_page_all(after, upto, page_rows)
            .context("couldn't read the event table")?;
        timed(&mut stats, t);
        rows_read += page.read;
        skipped_rows += page.skipped;
        events.extend(page.events);
        match page.last_seq {
            Some(last) if page.read == page_rows && last < upto => {
                after = last;
                between_pages();
            }
            _ => break,
        }
    }

    // 2. The lesson opens, by rowid (server role: the table is there).
    let mut opens = Vec::new();
    let mut after_rowid = 0;
    loop {
        let t = Instant::now();
        let page = store
            .opens_page(after_rowid, page_rows)
            .context("couldn't read the lesson opens")?;
        timed(&mut stats, t);
        let full = page.len() == page_rows;
        if let Some(&(rowid, _)) = page.last() {
            after_rowid = rowid;
        }
        opens.extend(page.into_iter().map(|(_, o)| o));
        if !full {
            break;
        }
    }

    // 3. The module set: `modules`, taken once by the caller.

    // 4. The course rows, live assignments and their reach.
    let (mut visibility, mut active_since, mut removed, mut assignments) =
        (HashMap::new(), HashMap::new(), HashSet::new(), Vec::new());
    if let Some(LibrarySource::Server {
        modules_dir,
        data_dir,
        courses,
    }) = state.modules.source()
    {
        let courses_dir = crate::module::courses_dir(data_dir);
        for c in courses.courses().context("couldn't read the courses")? {
            // A bundled module that shadows an import ignores its rule
            // (visibility.rs).
            if !bundled(&modules, modules_dir.as_deref(), &courses_dir, &c.id) {
                visibility.insert(c.id.clone(), Visibility::parse(&c.visibility_json));
            }
        }
        active_since = courses
            .active_since()
            .context("couldn't read when courses became active")?;
        removed = courses
            .removed_ids()
            .context("couldn't read the removed courses")?;
        for a in courses
            .assignments(None)
            .context("couldn't read the assignments")?
        {
            let reached = courses
                .reached_by(&a)
                .context("couldn't read whom an assignment reaches")?;
            assignments.push((a, reached));
        }
    }

    // 5. The users, and 6. the event tables (read only).
    let users = server.accounts.list().context("couldn't read the users")?;
    let (tables, unreadable_events) = server
        .events
        .table_meta()
        .map_err(|e| anyhow::anyhow!("couldn't read the event tables: {e}"))?;

    Ok((
        Input {
            events,
            rows_read,
            skipped_rows: skipped_rows + unreadable_events,
            opens,
            modules,
            visibility,
            active_since,
            removed,
            users,
            assignments,
            tables,
        },
        stats,
    ))
}

/// Whether loaded module `id` comes from the server's `--modules` folder
/// rather than `{data}/courses` (as `Viewer::bundled` decides it).
fn bundled(
    set: &ModuleSet,
    modules_dir: Option<&std::path::Path>,
    courses_dir: &std::path::Path,
    id: &str,
) -> bool {
    let Some(dir) = modules_dir else {
        return false;
    };
    set.modules
        .iter()
        .any(|m| m.id == id && m.root.starts_with(dir) && !m.root.starts_with(courses_dir))
}
