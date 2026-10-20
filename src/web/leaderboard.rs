//! Reading an event's leaderboard (Plan 2d Task 5) for the facilitator's
//! and the member's routes: each table's events by its exact learner id
//! (P3), the log rows this binary can read, and the pure scorer
//! ([`crate::eventmode::score`]). Who may see it is the routes' rule.

use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock};

use axum::http::StatusCode;
use serde_json::{json, Value};

use super::api::{event_error, internal};
use super::{error, ApiError, AppState};
use crate::eventmode::score::{score, Leaderboard};
use crate::eventmode::Event;
use crate::server::ServerState;

/// Why a board can't be scored: the event's module isn't loaded.
pub const MODULE_MISSING: &str = "The module this event plays isn't loaded, so it can't be scored";
/// Why a board can't be scored: the loaded module is another version.
pub const MODULE_CHANGED: &str =
    "The module this event plays was replaced by another version, so it can't be scored";

/// The leaderboard of `event`, scored now.
pub(super) fn board(
    state: &AppState,
    server: &ServerState,
    event: &Event,
) -> Result<Leaderboard, ApiError> {
    let set = state.modules.snapshot();
    let m = set
        .modules
        .iter()
        .find(|m| m.id == event.module_id)
        .ok_or_else(|| error(StatusCode::CONFLICT, MODULE_MISSING))?;
    // Events are scored for the event's module version only.
    if m.version != event.module_version {
        return Err(error(StatusCode::CONFLICT, MODULE_CHANGED));
    }
    let teams = server.events.teams(&event.id).map_err(event_error)?;
    let (log, mut skipped) = server
        .events
        .readable_log_counted(&event.id)
        .map_err(event_error)?;
    let mut events = HashMap::new();
    for t in &teams {
        let (list, unread) = state
            .store
            .readable_events(std::slice::from_ref(&t.learner_id))
            .map_err(internal)?;
        skipped += unread;
        events.insert(t.id.clone(), list);
    }
    let board = score(&event.settings, m, &teams, &events, &log, &state.device_id);
    skipped += board.skipped;
    if skipped > 0 {
        log_skipped_once(server, &event.id, skipped);
    }
    Ok(board)
}

/// One log line per event per process for rows the scorer left out
/// (written by a newer version), so a polled board doesn't repeat it.
fn log_skipped_once(server: &ServerState, event_id: &str, skipped: usize) {
    static LOGGED: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
    let first = LOGGED
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(event_id.to_string());
    if first {
        (server.log)(format!(
            "leaderboard: event {event_id} skipped {skipped} rows this version can't read"
        ));
    }
}

/// The board as both routes return it.
pub(super) fn board_json(event: &Event, board: &Leaderboard) -> Value {
    json!({
        "event": {"id": event.id, "title": event.title, "state": event.state},
        "rows": board.rows,
    })
}
