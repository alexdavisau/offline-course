//! Deleting a test event (Plan 2d.1): a rehearsal leaves nothing behind
//! that a report or certificate could count.
//!
//! Only a test event, and only in `draft` (nothing played yet) or once
//! `closed`. One IMMEDIATE transaction removes its tables, its roster and
//! its final board, and everything recorded under its tables' `team:` ids
//! (progress events, working files and their change counter), and nothing
//! else: no person's own progress, and no other event's rows.
//!
//! Two kinds of row stay, because the log is append-only by trigger
//! (`em_log_no_delete`) and the delete honours that instead of going
//! round it:
//!
//! - the event's `em_log` rows, its audit trail;
//! - the `em_events` row itself, which those log rows reference (the
//!   foreign key holds). It is marked deleted in `em_deleted_events`
//!   (append-only too), with when, by whom and what went, and every read
//!   of events leaves it out, so it is never listed, opened or played
//!   again. A draft is first closed (a `transition` log row with
//!   `deleted: true`), so even a binary from before 2d.1, which doesn't
//!   know the mark, finds it closed.

use rusqlite::params;

use super::{
    get_event, record, teams_of, EventError, EventResult, EventState, EventStore, LogKind, Record,
};

/// What [`EventStore::delete_test_event`] removed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deleted {
    pub title: String,
    /// The state it was deleted from.
    pub state: EventState,
    pub tables: usize,
    pub members: usize,
    pub progress_events: usize,
    pub work_files: usize,
    pub final_board: bool,
    /// The event's log rows, kept (append-only).
    pub log_rows_kept: usize,
}

/// Why a delete is refused for an event that isn't a test.
pub const NOT_A_TEST: &str = "Only a test event can be deleted; a real event's results are kept";

impl EventStore {
    /// Deletes test event `id` (see the module notes) as `by`: 409 for a
    /// real event, or a test event that is neither in `draft` nor `closed`.
    pub fn delete_test_event(&self, id: &str, by: &str) -> EventResult<Deleted> {
        self.write(|tx, now| {
            let ev = get_event(tx, id)?;
            if !ev.settings.test {
                return Err(EventError::Conflict(NOT_A_TEST.into()));
            }
            if !matches!(ev.state, EventState::Draft | EventState::Closed) {
                return Err(EventError::Conflict(format!(
                    "A test event can be deleted in draft or once it is closed; \
                     this one is {}. Close it first.",
                    ev.state.as_str()
                )));
            }
            if ev.state == EventState::Draft {
                tx.execute(
                    "UPDATE em_events SET state = ?2 WHERE id = ?1",
                    params![id, EventState::Closed.as_str()],
                )?;
                record(
                    tx,
                    &Record {
                        event_id: id,
                        at: now,
                        actor: by,
                        kind: LogKind::Transition,
                        team_id: None,
                        user_id: None,
                        data: serde_json::json!({
                            "from": ev.state.as_str(),
                            "to": EventState::Closed.as_str(),
                            "deleted": true,
                        }),
                    },
                )?;
            }
            let teams = teams_of(tx, id)?;
            let mut progress_events = 0;
            let mut work_files = 0;
            for t in &teams {
                progress_events += crate::progress::delete_team_events(tx, &t.learner_id)
                    .map_err(EventError::Db)?;
                work_files += crate::accounts::files::delete_team_files(tx, &t.learner_id)
                    .map_err(EventError::Db)?;
            }
            let members = tx.execute("DELETE FROM em_members WHERE event_id = ?1", [id])?;
            let final_board =
                tx.execute("DELETE FROM em_final_boards WHERE event_id = ?1", [id])? > 0;
            tx.execute("DELETE FROM em_teams WHERE event_id = ?1", [id])?;
            let log_rows_kept = tx.query_row(
                "SELECT COUNT(*) FROM em_log WHERE event_id = ?1",
                [id],
                |r| r.get::<_, i64>(0),
            )? as usize;
            let out = Deleted {
                title: ev.title.clone(),
                state: ev.state,
                tables: teams.len(),
                members,
                progress_events,
                work_files,
                final_board,
                log_rows_kept,
            };
            tx.execute(
                "INSERT INTO em_deleted_events (event_id, at, actor_user_id, data_json) \
                 VALUES (?1, ?2, ?3, ?4)",
                params![
                    id,
                    now,
                    by,
                    serde_json::json!({
                        "title": out.title,
                        "from": out.state.as_str(),
                        "tables": out.tables,
                        "members": out.members,
                        "progress_events": out.progress_events,
                        "work_files": out.work_files,
                        "final_board": out.final_board,
                        "log_rows_kept": out.log_rows_kept,
                    })
                    .to_string()
                ],
            )?;
            Ok(out)
        })
    }
}
