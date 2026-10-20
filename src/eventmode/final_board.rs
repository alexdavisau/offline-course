//! A closed event's final board (Plan 2d Task 5, fix round 1): the
//! leaderboard as it stood at the close, kept in `em_final_boards`, so
//! a later redeploy of the module never changes or breaks it. Written
//! once per event and never updated.

use rusqlite::{params, OptionalExtension};

use super::score::Leaderboard;
use super::{get_event, EventError, EventResult, EventState, EventStore};

impl EventStore {
    /// Keeps `board` as the final board of `id`, a closed event. The first
    /// board kept wins: a second call changes nothing and returns `false`.
    pub fn freeze_board(&self, id: &str, board: &Leaderboard) -> EventResult<bool> {
        let json = serde_json::to_string(board)?;
        let now = self.now();
        let conn = self.conn();
        if get_event(&conn, id)?.state != EventState::Closed {
            return Err(EventError::Conflict(
                "Only a closed event's board is kept".into(),
            ));
        }
        let n = conn.execute(
            "INSERT OR IGNORE INTO em_final_boards (event_id, at, board_json) VALUES (?1, ?2, ?3)",
            params![id, now, json],
        )?;
        Ok(n == 1)
    }

    /// The final board kept for `id`: `None` when none was kept, and
    /// [`EventError::Unreadable`] when the stored one doesn't fit this
    /// binary.
    pub fn final_board(&self, id: &str) -> EventResult<Option<Leaderboard>> {
        let conn = self.conn();
        let json: Option<String> = conn
            .query_row(
                "SELECT board_json FROM em_final_boards WHERE event_id = ?1",
                [id],
                |r| r.get(0),
            )
            .optional()?;
        json.map(|j| {
            serde_json::from_str(&j)
                .map_err(|e| EventError::Unreadable(format!("the final board doesn't read: {e}")))
        })
        .transpose()
    }
}
