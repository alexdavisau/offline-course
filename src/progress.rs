use crate::module::{Lesson, Module};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashSet};
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    Attempt,
    Passed,
    Criteria,
    LearnerLinked,
    /// The learner chose Show answer (design §3.7). Never counts as done.
    Revealed,
    /// The learner opened the hint (design §3.9). Halves the lesson's XP.
    Hinted,
}

impl EventKind {
    fn as_str(self) -> &'static str {
        match self {
            EventKind::Attempt => "attempt",
            EventKind::Passed => "passed",
            EventKind::Criteria => "criteria",
            EventKind::LearnerLinked => "learner_linked",
            EventKind::Revealed => "revealed",
            EventKind::Hinted => "hinted",
        }
    }

    fn parse(s: &str) -> Option<Self> {
        match s {
            "attempt" => Some(EventKind::Attempt),
            "passed" => Some(EventKind::Passed),
            "criteria" => Some(EventKind::Criteria),
            "learner_linked" => Some(EventKind::LearnerLinked),
            "revealed" => Some(EventKind::Revealed),
            "hinted" => Some(EventKind::Hinted),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    pub event_id: String,
    pub learner_id: String,
    pub device_id: String,
    pub module_id: String,
    pub module_version: String,
    pub lesson_id: String,
    pub kind: EventKind,
    pub detail: serde_json::Value,
    /// Unix seconds.
    pub at: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Learner {
    pub id: String,
    pub name: String,
}

pub struct ProgressStore {
    conn: Mutex<Connection>,
    /// Whole-history reads so far ([`ProgressStore::history_reads`]).
    history_reads: AtomicU64,
    /// Whole-table walks so far ([`ProgressStore::table_walks`]).
    table_walks: AtomicU64,
}

impl ProgressStore {
    pub fn open(path: &Path) -> anyhow::Result<Self> {
        let mut conn = crate::db::open(path)?;
        crate::db::create_schema(
            &mut conn,
            &"CREATE TABLE IF NOT EXISTS learners (id TEXT PRIMARY KEY, name TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS events (
                 event_id TEXT PRIMARY KEY,
                 learner_id TEXT NOT NULL,
                 device_id TEXT NOT NULL,
                 module_id TEXT NOT NULL,
                 module_version TEXT NOT NULL,
                 lesson_id TEXT NOT NULL,
                 kind TEXT NOT NULL,
                 detail TEXT NOT NULL,
                 at INTEGER NOT NULL,
                 seq INTEGER
             );
             CREATE INDEX IF NOT EXISTS events_learner ON events (learner_id);
             CREATE INDEX IF NOT EXISTS events_kind ON events (kind);
             CREATE INDEX IF NOT EXISTS events_link_local ON events (LINK_LOCAL)
                 WHERE kind = 'learner_linked';
             CREATE INDEX IF NOT EXISTS events_link_server ON events (LINK_SERVER)
                 WHERE kind = 'learner_linked';"
                .replace("LINK_LOCAL", LINK_LOCAL)
                .replace("LINK_SERVER", LINK_SERVER),
        )?;
        migrate_seq(&mut conn)?;
        Ok(ProgressStore {
            conn: Mutex::new(conn),
            history_reads: AtomicU64::new(0),
            table_walks: AtomicU64::new(0),
        })
    }

    /// [`open`](Self::open), plus the server role's `learner_links` table:
    /// which user each linked local learner id belongs to. It guards
    /// uniqueness only; the identity set comes from the events.
    ///
    /// And `lesson_opens` (Plan 2g, spec §3.9): when the server served a
    /// person their own lesson ([`record_open`](Self::record_open)). It is
    /// never an event: never in `events`, a sync pull or `sync-audit`. The
    /// local role never has it.
    pub fn open_server(path: &Path) -> anyhow::Result<Self> {
        let store = Self::open(path)?;
        crate::db::create_schema(
            &mut store.conn(),
            "CREATE TABLE IF NOT EXISTS learner_links (
                 local_id TEXT PRIMARY KEY,
                 user_id TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS lesson_opens (
                 user_id TEXT NOT NULL,
                 lesson_id TEXT NOT NULL,
                 opened_at INTEGER NOT NULL
             );
             CREATE INDEX IF NOT EXISTS lesson_opens_key
                 ON lesson_opens (user_id, lesson_id, opened_at);",
        )?;
        Ok(store)
    }

    /// Records that `user_id` opened `lesson_id` at `now` (Unix seconds),
    /// unless they already have a row for it with `opened_at` in the
    /// preceding [`OPEN_WINDOW`] seconds: at most one row per person, per
    /// lesson, per rolling 24 h, with no calendar day or time zone. The
    /// check is a plain read, so an open inside the window never takes the
    /// database write lock. Otherwise the insert runs in one IMMEDIATE
    /// transaction on the same hold of the store's lock (`write` takes the
    /// lock itself, so it is inlined here); its `WHERE NOT EXISTS` guard
    /// stays, so another process can't double-insert and two simultaneous
    /// opens write one row. `true` when it wrote one. Server role only (the
    /// table is [`open_server`](Self::open_server)'s).
    ///
    /// [`OPEN_WINDOW`]: crate::insights::OPEN_WINDOW
    pub fn record_open(&self, user_id: &str, lesson_id: &str, now: i64) -> anyhow::Result<bool> {
        let since = now.saturating_sub(crate::insights::OPEN_WINDOW);
        let mut conn = self.conn();
        let recent: bool = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM lesson_opens
                           WHERE user_id = ?1 AND lesson_id = ?2 AND opened_at > ?3)",
            params![user_id, lesson_id, since],
            |r| r.get(0),
        )?;
        if recent {
            return Ok(false);
        }
        let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let n = tx.execute(
            "INSERT INTO lesson_opens (user_id, lesson_id, opened_at)
             SELECT ?1, ?2, ?3
             WHERE NOT EXISTS (
                 SELECT 1 FROM lesson_opens
                 WHERE user_id = ?1 AND lesson_id = ?2 AND opened_at > ?4
             )",
            params![user_id, lesson_id, now, since],
        )?;
        tx.commit()?;
        Ok(n == 1)
    }

    /// Up to `limit` `lesson_opens` rows after `after_rowid`, in rowid
    /// order, each with its rowid (the next page's `after_rowid`). Server
    /// role only. Counts no history read: opens are not the event history.
    pub fn opens_page(
        &self,
        after_rowid: i64,
        limit: usize,
    ) -> anyhow::Result<Vec<(i64, crate::insights::Open)>> {
        let conn = self.conn();
        let mut stmt = conn.prepare_cached(
            "SELECT rowid, user_id, lesson_id, opened_at FROM lesson_opens
             WHERE rowid > ?1 ORDER BY rowid LIMIT ?2",
        )?;
        let limit = i64::try_from(limit).unwrap_or(i64::MAX);
        let rows = stmt.query_map(params![after_rowid, limit], |r| {
            Ok((
                r.get(0)?,
                crate::insights::Open {
                    user_id: r.get(1)?,
                    lesson_id: r.get(2)?,
                    at: r.get(3)?,
                },
            ))
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// How many times this store has read a whole history: one per
    /// `read_events`, `read_events_tolerant` or [`readable_events`]
    /// (a table's history) call. A test seam (Plan 2f, D11): a request
    /// reads each acting identity's history once (R6).
    ///
    /// [`readable_events`]: ProgressStore::readable_events
    #[doc(hidden)]
    pub fn history_reads(&self) -> u64 {
        self.history_reads.load(Ordering::Relaxed)
    }

    fn count_history_read(&self) {
        self.history_reads.fetch_add(1, Ordering::Relaxed);
    }

    /// How many whole-table walks have started: one per
    /// [`max_seq_all`](Self::max_seq_all), which every walk (the Insights
    /// read, Plan 2g) begins with. A test seam, like
    /// [`history_reads`](Self::history_reads).
    #[doc(hidden)]
    pub fn table_walks(&self) -> u64 {
        self.table_walks.load(Ordering::Relaxed)
    }

    /// The highest `seq` in the whole `events` table, read or not: where a
    /// whole-table walk stops, so rows appended during it are left for the
    /// next one (0 when empty). Counts one [`table_walks`](Self::table_walks).
    pub fn max_seq_all(&self) -> anyhow::Result<i64> {
        self.table_walks.fetch_add(1, Ordering::Relaxed);
        let max: Option<i64> = self
            .conn()
            .query_row("SELECT MAX(seq) FROM events", [], |r| r.get(0))?;
        Ok(max.unwrap_or(0))
    }

    /// One page of the whole table: up to `limit` rows with
    /// `after < seq <= upto`, in `seq` order, under one hold of the store's
    /// lock (released on return, so a learner's Check waits at most one
    /// page). Rows are read as [`readable_events`](Self::readable_events)
    /// reads them, except that a kind this binary doesn't know is skipped
    /// without counting (ruling S7): only a row that doesn't read (a
    /// `detail` that isn't JSON) counts in `skipped`. `last_seq` is the
    /// last row's `seq`, skipped or not. Counts no history read: this is
    /// no one's history.
    pub fn events_page_all(
        &self,
        after: i64,
        upto: i64,
        limit: usize,
    ) -> anyhow::Result<TolerantPage> {
        let conn = self.conn();
        let mut stmt = conn.prepare_cached(&format!(
            "SELECT {EVENT_COLUMNS}, seq FROM events
             WHERE seq > ?1 AND seq <= ?2 ORDER BY seq LIMIT ?3"
        ))?;
        let limit = i64::try_from(limit).unwrap_or(i64::MAX);
        let rows = stmt.query_map(params![after, upto, limit], |r| {
            Ok((event_row(r), r.get::<_, i64>(9)?))
        })?;
        let mut page = TolerantPage::default();
        for row in rows {
            let (event, seq) = row?;
            page.read += 1;
            page.last_seq = Some(seq);
            match event {
                Ok(Some(e)) => page.events.push(e),
                Ok(None) => {} // a newer binary's kind: skipped, not counted
                Err(_) => page.skipped += 1,
            }
        }
        Ok(page)
    }

    /// `SELECT 1`: the database answers (the healthcheck).
    pub fn ping(&self) -> anyhow::Result<()> {
        self.conn().query_row("SELECT 1", [], |_| Ok(()))?;
        Ok(())
    }

    pub fn create_learner(&self, name: &str) -> anyhow::Result<Learner> {
        let learner = Learner {
            id: uuid::Uuid::new_v4().to_string(),
            name: name.to_string(),
        };
        self.conn().execute(
            "INSERT INTO learners (id, name) VALUES (?1, ?2)",
            params![learner.id, learner.name],
        )?;
        Ok(learner)
    }

    pub fn learners(&self) -> anyhow::Result<Vec<Learner>> {
        let conn = self.conn();
        let mut stmt = conn.prepare("SELECT id, name FROM learners ORDER BY rowid")?;
        let rows = stmt.query_map([], |r| {
            Ok(Learner {
                id: r.get(0)?,
                name: r.get(1)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Idempotent on `event_id`: `true` when the event was new.
    pub fn append(&self, e: &Event) -> anyhow::Result<bool> {
        insert_event(&self.conn(), e)
    }

    /// Appends `events` in one transaction, each idempotent on `event_id`.
    /// Returns, per event, whether it was new.
    pub fn append_all(&self, events: &[Event]) -> anyhow::Result<Vec<bool>> {
        let mut conn = self.conn();
        let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let mut new = Vec::with_capacity(events.len());
        for e in events {
            new.push(insert_event(&tx, e)?);
        }
        tx.commit()?;
        Ok(new)
    }

    /// Reads the learner's history (their whole identity set, per row: a
    /// row this version can't read is left out), lets `decide` look at it,
    /// then appends `e`, all under one lock so overlapping requests cannot
    /// both see "first".
    pub fn append_after<R>(
        &self,
        e: &Event,
        decide: impl FnOnce(&[Event]) -> R,
    ) -> anyhow::Result<R> {
        let conn = self.conn();
        let ids = identity_set(&conn, &e.learner_id)?;
        self.count_history_read();
        let history = read_events_tolerant(&conn, &ids)?.0;
        let r = decide(&history);
        insert_event(&conn, e)?;
        Ok(r)
    }

    /// Appends `e` unless `already` says the history of `e.learner_id`
    /// (that exact id, no identity set, read per row) holds it, under one
    /// lock, so overlapping requests record it once. `true` when it was
    /// appended.
    pub fn append_unless(
        &self,
        e: &Event,
        already: impl FnOnce(&[Event]) -> bool,
    ) -> anyhow::Result<bool> {
        let conn = self.conn();
        self.count_history_read();
        let history = read_events_tolerant(&conn, std::slice::from_ref(&e.learner_id))?.0;
        if already(&history) {
            return Ok(false);
        }
        insert_event(&conn, e)
    }

    /// Every event of the learner's identity set (design §3.4): the
    /// learner and every id linked to them, oldest first.
    pub fn events_for(&self, learner_id: &str) -> anyhow::Result<Vec<Event>> {
        let conn = self.conn();
        let ids = identity_set(&conn, learner_id)?;
        self.count_history_read();
        read_events(&conn, &ids)
    }

    /// Keys of lessons with a Passed event at a revision >= the lesson's
    /// current one, across the learner's identity set.
    pub fn done_lessons(&self, learner_id: &str, m: &Module) -> anyhow::Result<HashSet<String>> {
        Ok(done_keys(&self.events_for(learner_id)?, m))
    }

    /// Keys of lessons with a `passed` event at any revision, across the
    /// learner's identity set. A pass at an old revision still counts: the
    /// phone window opens by what was ever passed (PWA design section 3.3,
    /// "What done means"), unlike [`ProgressStore::done_lessons`].
    pub fn passed_any_revision(
        &self,
        learner_id: &str,
        m: &Module,
    ) -> anyhow::Result<HashSet<String>> {
        Ok(passed_keys(&self.events_for(learner_id)?, m))
    }

    /// `learner_id` and every id joined to it by `learner_linked` events
    /// (each joins `detail.local_id` and `detail.server_id`), followed
    /// transitively. Both roles treat the set as one learner (§3.4). The
    /// learner comes first; the rest are sorted. A table's `team:` id is
    /// never reached through a link (P2).
    pub fn identity_set(&self, learner_id: &str) -> anyhow::Result<Vec<String>> {
        identity_set(&self.conn(), learner_id)
    }

    /// The ids one `learner_linked` event away from `id`, either way: for
    /// a local profile, the accounts it is or was paired with.
    pub fn linked_ids(&self, id: &str) -> anyhow::Result<Vec<String>> {
        let conn = self.conn();
        let mut out = Vec::new();
        for sql in [
            format!(
                "SELECT {LINK_SERVER} FROM events WHERE kind = 'learner_linked' AND {LINK_LOCAL} = ?1"
            ),
            format!(
                "SELECT {LINK_LOCAL} FROM events WHERE kind = 'learner_linked' AND {LINK_SERVER} = ?1"
            ),
        ] {
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map([id], |r| r.get::<_, rusqlite::types::Value>(0))?;
            for v in rows {
                if let rusqlite::types::Value::Text(other) = v? {
                    out.push(other);
                }
            }
        }
        Ok(out)
    }

    /// Up to `limit` events of `ids` with `seq > after`, in `seq` order,
    /// and the `seq` to continue after: the last row read, which may be
    /// an event of a kind this binary skips. `None` when nothing was read.
    /// Fewer than `limit` rows read means there is no more.
    pub fn events_after(
        &self,
        ids: &[String],
        after: i64,
        limit: usize,
    ) -> anyhow::Result<EventPage> {
        let conn = self.conn();
        let limit = i64::try_from(limit).unwrap_or(i64::MAX);
        let sql = format!(
            "SELECT {EVENT_COLUMNS}, seq FROM events
             WHERE learner_id IN ({}) AND seq > ? ORDER BY seq LIMIT ?",
            placeholders(ids.len())
        );
        let mut stmt = conn.prepare(&sql)?;
        let args = ids
            .iter()
            .map(|s| rusqlite::types::Value::from(s.clone()))
            .chain([after.into(), limit.into()]);
        let rows = stmt.query_map(rusqlite::params_from_iter(args), |r| {
            Ok((event_row(r)?, r.get::<_, i64>(9)?))
        })?;
        let mut page = EventPage::default();
        for row in rows {
            let (event, seq) = row?;
            page.read += 1;
            page.last_seq = Some(seq);
            if let Some(event) = event {
                page.events.push(event);
                page.seqs.push(seq);
            }
        }
        Ok(page)
    }

    /// Every event of exactly `ids` (no identity set), with its `seq`, in
    /// `seq` order, and how many rows were left out: a kind this binary
    /// doesn't know, or a row that doesn't read (detail that isn't JSON).
    /// One such row never stops the rest (the event scorer reads with
    /// this; sync keeps [`ProgressStore::events_after`]'s strictness).
    pub fn readable_events(&self, ids: &[String]) -> anyhow::Result<(Vec<(i64, Event)>, usize)> {
        let conn = self.conn();
        self.count_history_read();
        let sql = format!(
            "SELECT {EVENT_COLUMNS}, seq FROM events
             WHERE learner_id IN ({}) ORDER BY seq",
            placeholders(ids.len())
        );
        let mut stmt = conn.prepare(&sql)?;
        let args = ids.iter().map(|s| rusqlite::types::Value::from(s.clone()));
        let rows = stmt.query_map(rusqlite::params_from_iter(args), |r| {
            let seq = r.get::<_, i64>(9).ok();
            Ok(event_row(r).ok().flatten().zip(seq))
        })?;
        let mut out = Vec::new();
        let mut skipped = 0;
        for row in rows {
            match row? {
                Some((event, seq)) => out.push((seq, event)),
                None => skipped += 1,
            }
        }
        Ok((out, skipped))
    }

    /// The highest `seq` of any event of exactly `ids` (no identity set),
    /// read or not: half of an event board's change token. `None` when
    /// there is none.
    pub fn max_seq(&self, ids: &[String]) -> anyhow::Result<Option<i64>> {
        if ids.is_empty() {
            return Ok(None);
        }
        let conn = self.conn();
        let sql = format!(
            "SELECT MAX(seq) FROM events WHERE learner_id IN ({})",
            placeholders(ids.len())
        );
        let args = ids.iter().map(|s| rusqlite::types::Value::from(s.clone()));
        Ok(conn.query_row(&sql, rusqlite::params_from_iter(args), |r| r.get(0))?)
    }

    /// How many events of `ids` recorded by `device_id` have `seq > after`:
    /// this device's events still to sync. Pulled events are left out.
    pub fn count_after(
        &self,
        ids: &[String],
        device_id: &str,
        after: i64,
    ) -> anyhow::Result<usize> {
        let conn = self.conn();
        let sql = format!(
            "SELECT COUNT(*) FROM events WHERE learner_id IN ({}) AND device_id = ? AND seq > ?",
            placeholders(ids.len())
        );
        let args = ids
            .iter()
            .map(|s| rusqlite::types::Value::from(s.clone()))
            .chain([device_id.to_string().into(), after.into()]);
        let n: i64 = conn.query_row(&sql, rusqlite::params_from_iter(args), |r| r.get(0))?;
        Ok(usize::try_from(n).unwrap_or(0))
    }

    /// Runs `f` in one IMMEDIATE transaction on this store's connection,
    /// committing only when it returns `Ok`. A sync push applies its
    /// events, link claims, files and preferences in one of these, so a
    /// failure anywhere leaves nothing applied.
    pub fn write<R, E: From<rusqlite::Error>>(
        &self,
        f: impl FnOnce(&Connection) -> Result<R, E>,
    ) -> Result<R, E> {
        let mut conn = self.conn();
        let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let r = f(&tx)?;
        tx.commit()?;
        Ok(r)
    }

    /// The user a local learner id is linked to (server role).
    pub fn link_owner(&self, local_id: &str) -> anyhow::Result<Option<String>> {
        link_owner(&self.conn(), local_id)
    }

    /// Links `local_id` to `user_id` unless it is already another user's:
    /// `true` when it is now (or was already) `user_id`'s (server role).
    /// Always `false` for a table's `team:` id, which is never linked (P2).
    pub fn claim_link(&self, local_id: &str, user_id: &str) -> anyhow::Result<bool> {
        claim_link(&self.conn(), local_id, user_id)
    }
}

/// [`ProgressStore::link_owner`] on `conn` (inside a [`ProgressStore::write`]).
pub fn link_owner(conn: &Connection, local_id: &str) -> anyhow::Result<Option<String>> {
    Ok(conn
        .query_row(
            "SELECT user_id FROM learner_links WHERE local_id = ?1",
            [local_id],
            |r| r.get(0),
        )
        .optional()?)
}

/// The prefix of an event table's learner id, `team:<team id>` (Plan 2d).
/// Only the server writes under one; no device may pair, push or link one.
pub const TEAM_ID_PREFIX: &str = "team:";

/// Whether `id` is an event table's learner id (P2).
pub fn is_team_id(id: &str) -> bool {
    id.starts_with(TEAM_ID_PREFIX)
}

/// Deletes every progress event recorded under `team_id`, a table's
/// `team:` id, read by that exact id (P3), on `conn` (inside the caller's
/// transaction): only a test event's delete does this (Plan 2d.1). Any
/// other id is refused, so no person's progress can go this way. Returns
/// how many rows went.
pub fn delete_team_events(conn: &Connection, team_id: &str) -> anyhow::Result<usize> {
    if !is_team_id(team_id) {
        anyhow::bail!("only a table's progress can be deleted");
    }
    if !crate::db::has_table(conn, "events")? {
        return Ok(0);
    }
    Ok(conn.execute("DELETE FROM events WHERE learner_id = ?1", [team_id])?)
}

/// [`ProgressStore::claim_link`] on `conn` (inside a [`ProgressStore::write`]).
/// A table's `team:` id is never linked to anyone (P2).
pub fn claim_link(conn: &Connection, local_id: &str, user_id: &str) -> anyhow::Result<bool> {
    if is_team_id(local_id) || is_team_id(user_id) {
        return Ok(false);
    }
    conn.execute(
        "INSERT OR IGNORE INTO learner_links (local_id, user_id) VALUES (?1, ?2)",
        params![local_id, user_id],
    )?;
    Ok(link_owner(conn, local_id)?.as_deref() == Some(user_id))
}

/// The `detail` of `learner_id`'s stored event `event_id`, if it has one
/// that reads.
pub fn event_detail(
    conn: &Connection,
    event_id: &str,
    learner_id: &str,
) -> anyhow::Result<Option<serde_json::Value>> {
    let raw: Option<String> = conn
        .query_row(
            "SELECT detail FROM events WHERE event_id = ?1 AND learner_id = ?2",
            [event_id, learner_id],
            |r| r.get(0),
        )
        .optional()?;
    Ok(raw.and_then(|d| serde_json::from_str(&d).ok()))
}

/// The learner a stored event belongs to, by `event_id`.
pub fn event_owner(conn: &Connection, event_id: &str) -> anyhow::Result<Option<String>> {
    Ok(conn
        .query_row(
            "SELECT learner_id FROM events WHERE event_id = ?1",
            [event_id],
            |r| r.get(0),
        )
        .optional()?)
}

/// One page of [`ProgressStore::events_after`].
#[derive(Debug, Default)]
pub struct EventPage {
    pub events: Vec<Event>,
    /// Each event's `seq`, in the same order.
    pub seqs: Vec<i64>,
    /// Rows read, skipped kinds included.
    pub read: usize,
    pub last_seq: Option<i64>,
}

/// One page of [`ProgressStore::events_page_all`].
#[derive(Debug, Default)]
pub struct TolerantPage {
    /// The readable events of a kind this binary knows, in `seq` order.
    pub events: Vec<Event>,
    /// Rows read, skipped ones included.
    pub read: usize,
    /// Rows that didn't read (a `detail` that isn't JSON).
    pub skipped: usize,
    /// The last row's `seq`, skipped or not: the next page's `after`.
    /// `None` when the page is empty.
    pub last_seq: Option<i64>,
}

const EVENT_COLUMNS: &str =
    "event_id, learner_id, device_id, module_id, module_version, lesson_id, kind, detail, at";

fn placeholders(n: usize) -> String {
    vec!["?"; n].join(", ")
}

/// Gives `events` its `seq` column (the sync cursor), once. Rows written
/// before it existed take their rowid, so the order they were written in
/// is kept; any row still without one (written by an older binary since)
/// is numbered above every existing `seq`. Then `seq` is made unique.
///
/// Known limit while an older binary shares the file: the rows it writes
/// have no `seq`, so `events_after` (pull) skips them until the next open
/// numbers them. They are not lost.
fn migrate_seq(conn: &mut Connection) -> anyhow::Result<()> {
    let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let has_seq = tx
        .prepare("SELECT 1 FROM pragma_table_info('events') WHERE name = 'seq'")?
        .exists([])?;
    if !has_seq {
        tx.execute("ALTER TABLE events ADD COLUMN seq INTEGER", [])?;
    }
    let base: i64 = tx.query_row("SELECT COALESCE(MAX(seq), 0) FROM events", [], |r| r.get(0))?;
    tx.execute(
        "UPDATE events SET seq = ?1 + rowid WHERE seq IS NULL",
        [base],
    )?;
    tx.execute(
        "CREATE UNIQUE INDEX IF NOT EXISTS events_seq ON events (seq)",
        [],
    )?;
    tx.commit()?;
    Ok(())
}

/// A `learner_linked` event's `detail.local_id`, as indexed (NULL for a
/// detail that isn't JSON, so one bad row can't break the index).
const LINK_LOCAL: &str =
    "(CASE WHEN json_valid(detail) THEN json_extract(detail, '$.local_id') END)";
/// The same for `detail.server_id`.
const LINK_SERVER: &str =
    "(CASE WHEN json_valid(detail) THEN json_extract(detail, '$.server_id') END)";

/// [`ProgressStore::identity_set`] on `conn`. Walks the links outward
/// from `learner_id`, two indexed lookups per id reached, so the cost
/// follows the size of this learner's set, not every link in the table.
pub fn identity_set(conn: &Connection, learner_id: &str) -> anyhow::Result<Vec<String>> {
    let mut by_local = conn.prepare(&format!(
        "SELECT {LINK_SERVER} FROM events
         WHERE kind = 'learner_linked' AND {LINK_LOCAL} = ?1"
    ))?;
    let mut by_server = conn.prepare(&format!(
        "SELECT {LINK_LOCAL} FROM events
         WHERE kind = 'learner_linked' AND {LINK_SERVER} = ?1"
    ))?;
    let mut seen = BTreeSet::from([learner_id.to_string()]);
    let mut todo = vec![learner_id.to_string()];
    while let Some(id) = todo.pop() {
        for stmt in [&mut by_local, &mut by_server] {
            let others = stmt.query_map([&id], |r| r.get::<_, rusqlite::types::Value>(0))?;
            for other in others {
                // Only a string id links; a number or a missing side doesn't.
                // A table's `team:` id never joins a set (P2): sync refuses
                // such links, and this keeps one written any other way out.
                if let rusqlite::types::Value::Text(other) = other? {
                    if !is_team_id(&other) && seen.insert(other.clone()) {
                        todo.push(other);
                    }
                }
            }
        }
    }
    seen.remove(learner_id);
    let mut ids = vec![learner_id.to_string()];
    ids.extend(seen);
    Ok(ids)
}

/// [`ProgressStore::events_for`] on `conn` (inside the caller's
/// transaction), per row as [`ProgressStore::append_after`] reads it: a row
/// that doesn't read is left out.
pub fn events_in(conn: &Connection, learner_id: &str) -> anyhow::Result<Vec<Event>> {
    let ids = identity_set(conn, learner_id)?;
    Ok(read_events_tolerant(conn, &ids)?.0)
}

/// Appends `e` under the next `seq` unless its `event_id` is stored:
/// `true` when it was new. One statement, so the `seq` it takes is read
/// and used under the same write lock. Inside a [`ProgressStore::write`]
/// it joins the caller's transaction.
pub fn insert_event(conn: &Connection, e: &Event) -> anyhow::Result<bool> {
    let n = conn.execute(
        &format!(
            "INSERT INTO events ({EVENT_COLUMNS}, seq)
             SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, COALESCE(MAX(seq), 0) + 1 FROM events
             WHERE true
             ON CONFLICT (event_id) DO NOTHING"
        ),
        params![
            e.event_id,
            e.learner_id,
            e.device_id,
            e.module_id,
            e.module_version,
            e.lesson_id,
            e.kind.as_str(),
            serde_json::to_string(&e.detail)?,
            e.at
        ],
    )?;
    Ok(n == 1)
}

/// [`read_events`], per row: a row that doesn't read is left out and
/// counted, never fatal.
fn read_events_tolerant(conn: &Connection, ids: &[String]) -> anyhow::Result<(Vec<Event>, usize)> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {EVENT_COLUMNS} FROM events WHERE learner_id IN ({}) ORDER BY at, seq",
        placeholders(ids.len())
    ))?;
    let rows = stmt.query_map(rusqlite::params_from_iter(ids), |r| {
        Ok(event_row(r).ok().flatten())
    })?;
    let mut out = Vec::new();
    let mut skipped = 0;
    for row in rows {
        match row? {
            Some(e) => out.push(e),
            None => skipped += 1,
        }
    }
    Ok((out, skipped))
}

fn read_events(conn: &Connection, ids: &[String]) -> anyhow::Result<Vec<Event>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {EVENT_COLUMNS} FROM events WHERE learner_id IN ({}) ORDER BY at, seq",
        placeholders(ids.len())
    ))?;
    let rows = stmt.query_map(rusqlite::params_from_iter(ids), event_row)?;
    let rows: Vec<Option<Event>> = rows.collect::<Result<_, _>>()?;
    Ok(rows.into_iter().flatten().collect())
}

/// An event from the first nine columns ([`EVENT_COLUMNS`]); `None` for a
/// kind from a newer binary sharing this data dir. Such a row is skipped,
/// not fatal: the event list only grows, so old readers must cope.
fn event_row(r: &rusqlite::Row) -> rusqlite::Result<Option<Event>> {
    let bad = |i: usize, msg: String| {
        rusqlite::Error::FromSqlConversionFailure(i, rusqlite::types::Type::Text, msg.into())
    };
    let kind: String = r.get(6)?;
    let detail: String = r.get(7)?;
    let Some(kind) = EventKind::parse(&kind) else {
        return Ok(None);
    };
    let detail = serde_json::from_str(&detail).map_err(|e| bad(7, e.to_string()))?;
    Ok(Some(Event {
        event_id: r.get(0)?,
        learner_id: r.get(1)?,
        device_id: r.get(2)?,
        module_id: r.get(3)?,
        module_version: r.get(4)?,
        lesson_id: r.get(5)?,
        kind,
        detail,
        at: r.get(8)?,
    }))
}

/// The `revision` an event was recorded against (0 when absent).
pub fn event_revision(e: &Event) -> u64 {
    e.detail
        .get("revision")
        .and_then(|v| v.as_u64())
        .unwrap_or(0)
}

/// The lesson revision an attempt was checked against (Plan 2g, §3.9):
/// `detail.revision` when it is a JSON unsigned integer. Anything else (no
/// key, a string, a negative number, a float or `null`, as an older app or
/// a device might send) is no revision, never revision 0.
pub fn attempt_revision(e: &Event) -> Option<u64> {
    e.detail.get("revision").and_then(|v| v.as_u64())
}

/// Whether `e` is a pass of `l` at its current revision or later.
/// The caller has already matched `e.lesson_id` to the lesson.
pub fn is_current_pass(e: &Event, l: &Lesson) -> bool {
    e.kind == EventKind::Passed && event_revision(e) >= u64::from(l.revision)
}

/// Keys of `m`'s lessons passed at their current revision, from a learner's events.
pub fn done_keys(events: &[Event], m: &Module) -> HashSet<String> {
    m.lessons()
        .filter(|l| {
            let id = m.lesson_id(l);
            events
                .iter()
                .any(|e| e.lesson_id == id && is_current_pass(e, l))
        })
        .map(|l| l.key.clone())
        .collect()
}

/// Keys of `m`'s lessons with a `passed` event at any revision, from a
/// learner's events ([`ProgressStore::passed_any_revision`]).
pub fn passed_keys(events: &[Event], m: &Module) -> HashSet<String> {
    m.lessons()
        .filter(|l| {
            let id = m.lesson_id(l);
            events
                .iter()
                .any(|e| e.lesson_id == id && e.kind == EventKind::Passed)
        })
        .map(|l| l.key.clone())
        .collect()
}

/// Stable per-install UUID, persisted to `{data}/device_id`.
pub fn device_id(data_dir: &Path) -> std::io::Result<String> {
    let path = data_dir.join("device_id");
    if let Ok(s) = fs::read_to_string(&path) {
        let s = s.trim();
        if !s.is_empty() {
            return Ok(s.to_string());
        }
    }
    let id = uuid::Uuid::new_v4().to_string();
    fs::create_dir_all(data_dir)?;
    fs::write(&path, &id)?;
    Ok(id)
}

/// Copies `{data_dir}/progress.db` to `to` while the server keeps writing,
/// then checks the copy (`trainer backup`).
///
/// The copy uses SQLite's online backup in a single step: one read
/// transaction sees one consistent snapshot, and under WAL it never blocks
/// the writer (a step-by-step copy would restart on every write). The
/// source is opened only through [`crate::db::open`]. `to`'s parent is
/// created (0750) when missing; the copy is written beside `to` under a
/// temporary name, made owner-only before any page lands (it holds password
/// hashes and token hashes), switched to a single self-contained file,
/// checked with `PRAGMA integrity_check`, and only then renamed into place.
pub fn backup(data_dir: &Path, to: &Path) -> anyhow::Result<()> {
    use anyhow::Context;

    let source = data_dir.join("progress.db");
    // A stat, not an open: `db::open` would create an empty database.
    if !source.is_file() {
        anyhow::bail!("there is no database at {}", source.display());
    }
    let parent = to
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    create_private_dir(parent)?;
    let name = to
        .file_name()
        .with_context(|| format!("{} is not a file name", to.display()))?;
    let tmp = parent.join(format!(
        ".{}.partial-{}",
        name.to_string_lossy(),
        uuid::Uuid::new_v4()
    ));
    let result = copy_checked(&source, &tmp).and_then(|()| {
        fs::rename(&tmp, to).with_context(|| format!("cannot write {}", to.display()))
    });
    if result.is_err() {
        for suffix in ["", "-journal", "-wal", "-shm"] {
            let mut p = tmp.as_os_str().to_owned();
            p.push(suffix);
            let _ = fs::remove_file(std::path::PathBuf::from(p));
        }
    }
    result
}

fn copy_checked(source: &Path, tmp: &Path) -> anyhow::Result<()> {
    use anyhow::Context;
    use rusqlite::backup::{Backup, StepResult};

    let src = crate::db::open(source)?;
    let mut dst =
        Connection::open(tmp).with_context(|| format!("cannot create {}", tmp.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(tmp, fs::Permissions::from_mode(0o600))
            .with_context(|| format!("cannot make {} owner-only", tmp.display()))?;
    }
    {
        let copy = Backup::new(&src, &mut dst)?;
        let deadline = std::time::Instant::now() + crate::db::BUSY_TIMEOUT;
        loop {
            match copy.step(-1)? {
                StepResult::Done => break,
                StepResult::More | StepResult::Busy | StepResult::Locked
                    if std::time::Instant::now() < deadline =>
                {
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
                r => anyhow::bail!("the backup did not finish ({r:?})"),
            }
        }
    }
    drop(src);
    // The copy carries the source's WAL flag; make it one portable file.
    let _: String = dst.query_row("PRAGMA journal_mode=DELETE", [], |r| r.get(0))?;
    let problems: Vec<String> = {
        let mut stmt = dst.prepare("PRAGMA integrity_check")?;
        let rows = stmt.query_map([], |r| r.get(0))?;
        rows.collect::<rusqlite::Result<_>>()?
    };
    if problems != ["ok"] {
        anyhow::bail!(
            "the copy failed its integrity check: {}",
            problems.join("; ")
        );
    }
    dst.close().map_err(|(_, e)| e)?;
    Ok(())
}

/// `create_dir_all` with mode 0750 for every directory it creates (the
/// last one set explicitly, whatever the umask).
fn create_private_dir(dir: &Path) -> anyhow::Result<()> {
    use anyhow::Context;
    if dir.is_dir() {
        return Ok(());
    }
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o750);
    }
    builder
        .create(dir)
        .with_context(|| format!("cannot create {}", dir.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(dir, fs::Permissions::from_mode(0o750))
            .with_context(|| format!("cannot set the mode of {}", dir.display()))?;
    }
    Ok(())
}
