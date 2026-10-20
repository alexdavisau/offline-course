//! Reading an event's leaderboard (Plan 2d Task 5) for the facilitator's
//! and the member's routes: each table's events by its exact learner id
//! (P3), the log rows this binary can read, and the pure scorer
//! ([`crate::eventmode::score`]); for a closed event, the final board
//! kept at the close instead. Who may see it is the routes' rule.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use axum::http::StatusCode;
use serde_json::{json, Value};

use super::api::{event_error, internal};
use super::{error, ApiError, AppState};
use crate::eventmode::score::{score, Leaderboard};
use crate::eventmode::{Event, EventError, EventState};
use crate::server::ServerState;

/// Why a board can't be scored: the event's module isn't loaded.
pub const MODULE_MISSING: &str = "The module this event plays isn't loaded, so it can't be scored";
/// Why a board can't be scored: the loaded module is another version.
pub const MODULE_CHANGED: &str =
    "The module this event plays was replaced by another version, so it can't be scored";

/// Why a board can't be read: the module can't score it (409), or
/// anything else.
pub(super) enum BoardError {
    Unscorable(&'static str),
    Api(ApiError),
}

impl From<BoardError> for ApiError {
    fn from(e: BoardError) -> Self {
        match e {
            BoardError::Unscorable(why) => error(StatusCode::CONFLICT, why),
            BoardError::Api(e) => e,
        }
    }
}

/// The leaderboard of `event`: a closed event's final board when one was
/// kept (never re-scored against the module loaded now), otherwise scored
/// now. A closed event without one gets it kept on this first read.
pub(super) fn board(
    state: &AppState,
    server: &ServerState,
    event: &Event,
) -> Result<Leaderboard, BoardError> {
    if event.state != EventState::Closed {
        return score_now(state, server, event);
    }
    match server.events.final_board(&event.id) {
        Ok(Some(board)) => return Ok(board),
        Ok(None) => {}
        Err(EventError::Unreadable(why)) => {
            (server.log)(format!("leaderboard: event {}: {why}", event.id));
        }
        Err(e) => return Err(BoardError::Api(event_error(e))),
    }
    let board = score_now(state, server, event)?;
    keep(server, event, &board);
    Ok(board)
}

/// Keeps the final board of `event`, just closed, as it stands now. When it
/// can't be scored the close still stands, the reason is logged, and the
/// first later read that can score it keeps it.
pub(super) fn freeze_at_close(state: &AppState, server: &ServerState, event: &Event) {
    match score_now(state, server, event) {
        Ok(board) => keep(server, event, &board),
        Err(BoardError::Unscorable(why)) => (server.log)(format!(
            "leaderboard: event {} closed without a final board: {why}",
            event.id
        )),
        Err(BoardError::Api(_)) => (server.log)(format!(
            "leaderboard: event {} closed without a final board: the board couldn't be read",
            event.id
        )),
    }
}

fn keep(server: &ServerState, event: &Event, board: &Leaderboard) {
    if let Err(e) = server.events.freeze_board(&event.id, board) {
        (server.log)(format!(
            "leaderboard: event {}: the final board wasn't kept: {e}",
            event.id
        ));
    }
}

/// The leaderboard of `event`, scored now against the loaded module.
fn score_now(
    state: &AppState,
    server: &ServerState,
    event: &Event,
) -> Result<Leaderboard, BoardError> {
    let set = state.modules.snapshot();
    let m = set
        .modules
        .iter()
        .find(|m| m.id == event.module_id)
        .ok_or(BoardError::Unscorable(MODULE_MISSING))?;
    // Events are scored for the event's module version only.
    if m.version != event.module_version {
        return Err(BoardError::Unscorable(MODULE_CHANGED));
    }
    let api = |e: ApiError| BoardError::Api(e);
    let teams = server
        .events
        .teams(&event.id)
        .map_err(|e| api(event_error(e)))?;
    let (log, mut skipped) = server
        .events
        .readable_log_counted(&event.id)
        .map_err(|e| api(event_error(e)))?;
    let mut events = HashMap::new();
    for t in &teams {
        let (list, unread) = state
            .store
            .readable_events(std::slice::from_ref(&t.learner_id))
            .map_err(|e| api(internal(e)))?;
        skipped += unread;
        events.insert(t.id.clone(), list);
    }
    let board = score(&event.settings, m, &teams, &events, &log, &state.device_id);
    skipped += board.skipped;
    if skipped > 0 {
        log_skipped(server, &event.id, skipped);
    }
    Ok(board)
}

/// A log line for rows the scorer left out (written by a newer version),
/// once per event per process and again whenever their number grows, so a
/// polled board doesn't repeat it but new damage is never silent.
fn log_skipped(server: &ServerState, event_id: &str, skipped: usize) {
    static LOGGED: OnceLock<Mutex<HashMap<String, usize>>> = OnceLock::new();
    let grew = {
        let mut logged = LOGGED
            .get_or_init(Default::default)
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let last = logged.entry(event_id.to_string()).or_insert(0);
        let grew = skipped > *last;
        *last = (*last).max(skipped);
        grew
    };
    if grew {
        (server.log)(format!(
            "leaderboard: event {event_id} skipped {skipped} rows this version can't read"
        ));
    }
}

/// The board as both routes return it.
pub(super) fn board_json(event: &Event, board: &Leaderboard) -> Value {
    json!({
        "event": {"id": event.id, "title": event.title, "state": event.state},
        "bonus_mode": board.bonus_mode,
        "rows": board.rows,
    })
}
