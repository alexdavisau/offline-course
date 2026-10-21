//! Reading an event's board (Plan 2d Tasks 5 and 7) for the facilitator's
//! and the member's routes: each table's events by its exact learner id
//! (P3), the log rows this binary can read, and the pure scorer
//! ([`crate::eventmode::score`]); for a closed event, the final board
//! kept at the close instead. All of it goes through the board cache
//! ([`crate::eventmode::board`]), so it is read and scored once per
//! change token, however many screens poll. Who may see it is the
//! routes' rule.

use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock};

use axum::http::StatusCode;
use serde_json::{json, Value};

use super::api::{event_error, internal};
use super::{error, ApiError, AppState};
use crate::accounts::unix_seconds;
use crate::eventmode::board::{self, Person, Poll, Source, Stamp};
use crate::eventmode::score::{score, Leaderboard};
use crate::eventmode::{Event, EventError, EventState, Team};
use crate::module::Module;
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

/// The leaderboard of `event`, from its board snapshot ([`poll`]): a
/// closed event's final board when one was kept (never re-scored against
/// the module loaded now), otherwise as scored for the current change
/// token. A closed event without one gets it kept on this first read.
pub(super) fn board(
    state: &AppState,
    server: &ServerState,
    event: &Event,
) -> Result<Leaderboard, BoardError> {
    let poll = poll(state, server, event, None).map_err(BoardError::Api)?;
    poll.snapshot()
        .leaderboard
        .clone()
        .map_err(BoardError::Unscorable)
}

/// Keeps the final board of `event`, just closed, as it stands now. When it
/// can't be scored the close still stands, the reason is logged, and the
/// first later read that can score it keeps it.
pub(super) fn freeze_at_close(state: &AppState, server: &ServerState, event: &Event) {
    match board(state, server, event) {
        // `poll` kept it.
        Ok(_) => {}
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

/// Keeps the final board of `event`, a closed event, as 2d's leaderboard
/// read does ([`poll`]), for a course change that is about to make it
/// unscorable (Plan 2e `swap`, E2). `Ok` once a final board is kept (now
/// or earlier); `Err` with the reason when it can't be scored or kept.
pub(crate) fn keep_final_board(
    state: &AppState,
    server: &ServerState,
    event: &Event,
) -> Result<(), String> {
    if event.state != EventState::Closed {
        return Err("the event isn't closed".into());
    }
    let poll = poll(state, server, event, None).map_err(|_| "the board couldn't be read")?;
    if let Err(why) = &poll.snapshot().leaderboard {
        return Err((*why).to_string());
    }
    match server.events.final_board(&event.id) {
        Ok(Some(_)) => Ok(()),
        Ok(None) => Err("the final board wasn't kept".into()),
        // A row is there: the results are kept, in a form a newer version wrote.
        Err(EventError::Unreadable(_)) => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}

/// Keeps `board` as `event`'s final board; whether it is kept now (by this
/// call or an earlier one).
fn keep(server: &ServerState, event: &Event, board: &Leaderboard) -> bool {
    match server.events.freeze_board(&event.id, board) {
        Ok(_) => true,
        Err(e) => {
            (server.log)(format!(
                "leaderboard: event {}: the final board wasn't kept: {e}",
                event.id
            ));
            false
        }
    }
}

/// The current change token of `event` ([`board::token`]): its version
/// and the latest progress `seq` under its tables' learner ids. Returns
/// the tables too, read for it.
fn token_of(
    state: &AppState,
    server: &ServerState,
    event: &Event,
) -> Result<(String, Vec<Team>), ApiError> {
    let teams = server.events.teams(&event.id).map_err(event_error)?;
    let ids: Vec<String> = teams.iter().map(|t| t.learner_id.clone()).collect();
    let max = state.store.max_seq(&ids).map_err(internal)?;
    Ok((board::token(event.version, max), teams))
}

/// A poll of `event`'s board ([`board::build`]): cached per change token
/// and loaded module set, so a poll whose token hasn't moved neither
/// reads the event's progress or log nor scores. With `since` equal to
/// the token it is [`Poll::Unchanged`].
pub(super) fn poll(
    state: &AppState,
    server: &ServerState,
    event: &Event,
    since: Option<&str>,
) -> Result<Poll, ApiError> {
    let (token, teams) = token_of(state, server, event)?;
    let set = state.modules.snapshot();
    let stamp = Stamp::new(set.clone());
    let module = match set.modules.iter().find(|m| m.id == event.module_id) {
        None => Err(MODULE_MISSING),
        // Events are scored for the event's module version only.
        Some(m) if m.version != event.module_version => Err(MODULE_CHANGED),
        Some(m) => Ok(m),
    };
    let poll = board::build(
        &server.boards,
        &event.id,
        &token,
        &stamp,
        since,
        || load(state, server, event, module, teams),
        score,
    )?;
    if let Poll::Built(snap) = &poll {
        if snap.skipped > 0 {
            log_skipped(server, &event.id, snap.skipped);
        }
    }
    // A closed event's board is kept on the read that built it, and, if
    // that keep failed, on every read after until one succeeds, whatever
    // the token does (Task 7 review M1).
    let snap = poll.snapshot();
    if event.state == EventState::Closed && snap.needs_keeping() {
        if let Ok(b) = &snap.leaderboard {
            if keep(server, event, b) {
                snap.mark_kept();
            }
        }
    }
    Ok(poll)
}

/// Reads what a board is built from: the roster with display names, each
/// table's events by its exact learner id (P3), the readable log, and a
/// closed event's final board.
fn load<'a>(
    state: &'a AppState,
    server: &ServerState,
    event: &'a Event,
    module: Result<&'a Module, &'static str>,
    teams: Vec<Team>,
) -> Result<Source<'a>, ApiError> {
    let final_board = if event.state == EventState::Closed {
        match server.events.final_board(&event.id) {
            Ok(b) => b,
            Err(EventError::Unreadable(why)) => {
                (server.log)(format!("leaderboard: event {}: {why}", event.id));
                None
            }
            Err(e) => return Err(event_error(e)),
        }
    } else {
        None
    };
    let (log, mut read_skipped) = server
        .events
        .readable_log_counted(&event.id)
        .map_err(event_error)?;
    let members = server.events.members(&event.id).map_err(event_error)?;
    let named: HashSet<&str> = members
        .iter()
        .map(|m| m.user_id.as_str())
        .chain(log.iter().filter_map(|r| r.user_id.as_deref()))
        .collect();
    let names: HashMap<String, String> = server
        .accounts
        .list()
        .map_err(internal)?
        .into_iter()
        .filter(|u| named.contains(u.id.as_str()))
        .map(|u| (u.id, u.display_name))
        .collect();
    let roster = members
        .into_iter()
        .map(|m| Person {
            display_name: names
                .get(&m.user_id)
                .cloned()
                .unwrap_or_else(|| UNKNOWN_PERSON.to_string()),
            user_id: m.user_id,
            team_id: m.team_id,
        })
        .collect();
    let mut events = HashMap::new();
    for t in &teams {
        let (list, unread) = state
            .store
            .readable_events(std::slice::from_ref(&t.learner_id))
            .map_err(internal)?;
        read_skipped += unread;
        events.insert(t.id.clone(), list);
    }
    Ok(Source {
        event,
        module,
        teams,
        roster,
        names,
        events,
        log,
        final_board,
        read_skipped,
        server_device: &state.device_id,
        now: unix_seconds(server.clock.now()),
    })
}

/// The name shown for a roster entry whose account can't be found.
const UNKNOWN_PERSON: &str = "Unknown person";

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
        // `test`: a facilitator's projector badges a test event's board
        // (members never get one, Plan 2d.1).
        "event": {"id": event.id, "title": event.title, "state": event.state,
                  "test": event.settings.test},
        "bonus_mode": board.bonus_mode,
        "rows": board.rows,
    })
}
