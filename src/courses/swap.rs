//! The library gate and `swap` (Plan 2e, E1, E2, E7): the only way the
//! course the server loads is changed after start-up, other than a new
//! id's first activation in [`super::vet`].
//!
//! A swap (activate a version, remove a course, restore a removed one)
//! holds `ServerState.library_gate` to write, on a blocking thread, across
//! every step:
//! 1. **Live events win.** Any event on the course in `lobby`, `running`,
//!    `paused` or `revealed` refuses it (409, naming the event). 2d's
//!    events play the `module_version` they started with and refuse every
//!    acting route once the loaded version differs, so nothing ever
//!    changes a course a live event uses.
//! 2. **Final boards first.** Each closed event on the course that plays
//!    the loaded version and has no final board kept gets it scored and
//!    kept now, as 2d's leaderboard read does; after the change it could
//!    no longer be scored. A keep that fails refuses the swap, naming the
//!    event.
//! 3. **Commit**: [`CourseStore::activate`], [`CourseStore::remove`] or
//!    [`CourseStore::restore`], each one transaction with its `cm_log`
//!    row.
//! 4. **Reload** the library.
//! 5. **Saved answers**: answers a phone sent while the version now loaded
//!    was deleted are recorded ([`crate::web::replay_saved`]), after the
//!    gate is let go. [`swap_held`]'s callers do this themselves.
//!
//! Creating an event, opening its lobby and Start take the same gate to
//! read across their module snapshot and their write, so none of them can
//! land between a swap's check and its reload. The gate is always taken
//! before the reload's own lock, never the other way round. Draft events
//! follow the course as loaded (2d `follow_loaded`), so a swap is allowed
//! with drafts on the course; [`SwapReport`] names them.

use std::sync::Arc;

use serde::Serialize;

use super::{CourseState, CourseStore, Refusal};
use crate::eventmode::EventState;
use crate::web::{AppState, LibrarySource};

/// A change to what the server loads for one imported course.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    /// Load `version` of `course`: an update, or a roll back to a kept
    /// version.
    Activate { course: String, version: String },
    /// Unload `course` and mark it removed.
    Remove { course: String },
    /// Bring a removed `course` back with `version` (a re-import from the
    /// same source).
    Restore { course: String, version: String },
}

impl Change {
    pub fn course(&self) -> &str {
        match self {
            Change::Activate { course, .. }
            | Change::Remove { course }
            | Change::Restore { course, .. } => course,
        }
    }
}

/// An event a swap names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct NamedEvent {
    pub id: String,
    pub title: String,
}

/// What a swap did.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SwapReport {
    pub course: String,
    /// The version loaded before, if any.
    pub from: Option<String>,
    /// The version loaded now; `None` after a removal.
    pub to: Option<String>,
    /// Draft events on the course: they follow the course as loaded now
    /// (on their next read, and again when their lobby opens). After a
    /// removal they can't open until the course is back.
    pub drafts_following: Vec<NamedEvent>,
    /// Closed events whose final board was kept first (E2).
    pub boards_kept: Vec<NamedEvent>,
}

/// Why a swap refused: a live event uses the course.
pub fn in_use(title: &str) -> String {
    format!("In use by the live event {title}; try again after it closes")
}

/// Why a swap refused: a closed event's final board couldn't be kept.
pub fn board_not_kept(title: &str) -> String {
    format!("Couldn't keep the final results of {title}; open its leaderboard, then try again")
}

/// The course store a server library reads, if this server takes imports.
pub fn course_store(state: &AppState) -> Option<Arc<CourseStore>> {
    match state.modules.source() {
        Some(LibrarySource::Server { courses, .. }) => Some(courses.clone()),
        _ => None,
    }
}

/// [`swap_blocking`] on a blocking thread, so neither the gate's wait nor
/// the reload's file reads hold an async worker.
pub async fn swap(
    state: &AppState,
    change: Change,
    by: Option<&str>,
) -> Result<SwapReport, Refusal> {
    let state = state.clone();
    let by = by.map(str::to_string);
    tokio::task::spawn_blocking(move || swap_blocking(&state, &change, by.as_deref()))
        .await
        .map_err(|e| Refusal::Store(anyhow::anyhow!("the course change stopped: {e}")))?
}

/// The swap itself, as `by` (a user id; `None` is the scheduler), under
/// the library gate's write lock. Blocking: call it from a blocking
/// thread ([`swap`], or a vetting job's body).
pub fn swap_blocking(
    state: &AppState,
    change: &Change,
    by: Option<&str>,
) -> Result<SwapReport, Refusal> {
    let server = state
        .server
        .as_deref()
        .ok_or_else(|| Refusal::Conflict("course changes are on the server only".into()))?;
    course_store(state).ok_or_else(|| {
        Refusal::Conflict("this server's library can't take imported courses".into())
    })?;
    let gate = server
        .library_gate
        .write()
        .unwrap_or_else(|e| e.into_inner());
    let report = swap_held(state, &gate, change, by)?;
    // 4. Reload, still under the gate (gate, then the reload's own lock).
    if report.from != report.to {
        state.modules.reload();
    }
    drop(gate);
    // Answers a phone sent while this version was deleted (Phase 17).
    if let Some(to) = &report.to {
        crate::web::replay_logged(state, &report.course, to);
    }
    Ok(report)
}

/// Steps 1 to 3 of a swap for a caller already holding the library gate
/// to write (`_gate` is that hold), which then reloads the library
/// itself once: **Update all** applies several courses under one hold and
/// one reload ([`super::updates::apply`]). Until that reload the library
/// still serves what it did, so the caller must reload before letting go
/// of the gate whenever a report's `from` and `to` differ.
pub fn swap_held(
    state: &AppState,
    _gate: &std::sync::RwLockWriteGuard<'_, ()>,
    change: &Change,
    by: Option<&str>,
) -> Result<SwapReport, Refusal> {
    let server = state
        .server
        .as_deref()
        .ok_or_else(|| Refusal::Conflict("course changes are on the server only".into()))?;
    let store = course_store(state).ok_or_else(|| {
        Refusal::Conflict("this server's library can't take imported courses".into())
    })?;
    let course = change.course();

    let row = store
        .course(course)
        .map_err(Refusal::Store)?
        .ok_or_else(|| Refusal::NotFound(format!("No imported course {course}")))?;
    if matches!(change, Change::Remove { .. }) && row.state == CourseState::Removed {
        return Err(Refusal::Conflict(format!("{course} is already removed")));
    }
    // A `--modules` folder that now has this id shadows the import: that
    // course is what's loaded, and its events and boards aren't this
    // course's. Only a removal is left to such a course, and it changes
    // nothing that is loaded, so steps 1 and 2 don't apply.
    let shadowed = match state.modules.source() {
        Some(crate::web::LibrarySource::Server { modules_dir, .. }) => {
            crate::module::bundled_ids(modules_dir.as_deref()).contains(course)
        }
        _ => false,
    };
    if shadowed && !matches!(change, Change::Remove { .. }) {
        return Err(Refusal::Conflict(crate::module::modules_flag_refusal(
            course,
        )));
    }

    // 1. Live events win.
    let live = if shadowed {
        Vec::new()
    } else {
        server
            .events
            .live_events_for_module(course)
            .map_err(|e| Refusal::Store(anyhow::anyhow!("{e}")))?
    };
    if let Some((_, title, _)) = live.first() {
        return Err(Refusal::InUse(in_use(title)));
    }

    // 2. Final boards first, for the version loaded now.
    let loaded = {
        let set = state.modules.snapshot();
        set.modules
            .iter()
            .find(|m| m.id == course)
            .map(|m| m.version.clone())
    };
    let mut boards_kept = Vec::new();
    let closed = if shadowed {
        Vec::new()
    } else {
        server
            .events
            .events_for_module(course, &[EventState::Closed])
            .map_err(|e| Refusal::Store(anyhow::anyhow!("{e}")))?
    };
    for ev in closed {
        if ev.board_kept || Some(&ev.module_version) != loaded.as_ref() {
            continue;
        }
        let kept = server
            .events
            .get(&ev.id)
            .map_err(|e| e.to_string())
            .and_then(|event| crate::web::leaderboard::keep_final_board(state, server, &event));
        if let Err(why) = kept {
            (server.log)(format!(
                "courses: the final board of event {} wasn't kept before a change to {course}: {why}",
                ev.id
            ));
            return Err(Refusal::Conflict(board_not_kept(&ev.title)));
        }
        boards_kept.push(NamedEvent {
            id: ev.id,
            title: ev.title,
        });
    }

    // 3. Commit.
    let from = row
        .active_version
        .clone()
        .filter(|_| row.state == CourseState::Active);
    let to = match change {
        Change::Activate { version, .. } => {
            store.activate(course, version, by)?;
            Some(version.clone())
        }
        Change::Restore { version, .. } => {
            store.restore(course, version, by)?;
            Some(version.clone())
        }
        Change::Remove { .. } => {
            store.remove(course, by)?;
            None
        }
    };
    // Named for the person; the change stands whether or not they read.
    let drafts_following = match server
        .events
        .events_for_module(course, &[EventState::Draft])
    {
        Ok(list) => list
            .into_iter()
            .map(|e| NamedEvent {
                id: e.id,
                title: e.title,
            })
            .collect(),
        Err(e) => {
            (server.log)(format!(
                "courses: the draft events on {course} couldn't be listed: {e}"
            ));
            Vec::new()
        }
    };
    Ok(SwapReport {
        course: course.to_string(),
        from,
        to,
        drafts_following,
        boards_kept,
    })
}
