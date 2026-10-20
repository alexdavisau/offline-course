//! A member's event routes (Plan 2d Tasks 3 and 5, design §3.10): the
//! status a member's screen polls, picking a table in a `self_select`
//! event, and the leaderboard from the reveal (Alex Q7). Server role only,
//! behind the session; each answers about the caller's own event and
//! nothing else. A test event's members never see a score, a rank or the
//! leaderboard, before or after the reveal (Plan 2d.1).

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};

use super::api::{event_error, internal};
use super::auth::server_state;
use super::leaderboard;
use super::{error, ApiError, ApiJson, AppState};
use crate::accounts::{unix_seconds, User};
use crate::eventmode::identity::UNREADABLE_MEMBER;
use crate::eventmode::{Event, EventError, EventState, SeatBy, Team, TeamMode};
use crate::server::ServerState;

type ApiResult = Result<Response, ApiError>;

/// Mounted with the learner routes, behind the session, on the server only.
pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/event/status", get(status))
        .route("/api/event/team", post(choose_team))
        .route("/api/event/leaderboard", get(leaderboard))
}

fn server_of(state: &AppState) -> Result<Arc<ServerState>, ApiError> {
    server_state(state)
        .cloned()
        .ok_or_else(|| error(StatusCode::NOT_FOUND, "no such endpoint"))
}

/// An [`EventError`] for a member: an event this version can't read is
/// [`UNREADABLE_MEMBER`], whatever the detail.
fn member_error(e: EventError) -> ApiError {
    match e {
        EventError::Unreadable(_) => error(StatusCode::CONFLICT, UNREADABLE_MEMBER),
        e => event_error(e),
    }
}

/// The caller's event: their live one, or the one they were in that
/// closed in the last 7 days, with their table.
fn my_event(server: &ServerState, user: &str) -> Result<Option<(Event, Option<Team>)>, ApiError> {
    if let Some(found) = server.events.live_membership(user).map_err(member_error)? {
        return Ok(Some(found));
    }
    match server
        .events
        .recent_closed_membership(user)
        .map_err(member_error)?
    {
        Some(event) => {
            let team = team_of(server, &event, user)?;
            Ok(Some((event, team)))
        }
        None => Ok(None),
    }
}

/// Whether members see the leaderboard: from the reveal on, the close
/// included (Alex Q7, a fixed rule), but never for an event aborted
/// before its reveal, and never for a test event (Plan 2d.1). A closed
/// event's answer comes from its board snapshot, read once per change
/// token.
fn leaderboard_visible(
    state: &AppState,
    server: &ServerState,
    event: &Event,
) -> Result<bool, ApiError> {
    if event.settings.test {
        return Ok(false);
    }
    Ok(match event.state {
        EventState::Revealed => true,
        EventState::Closed => {
            leaderboard::poll(state, server, event, None)?
                .snapshot()
                .revealed
        }
        _ => false,
    })
}

/// What a member is told before the reveal.
pub const LEADERBOARD_LATER: &str = "The leaderboard opens at the reveal";
/// What a member of an event closed before its reveal is told.
pub const EVENT_ENDED: &str = "This event ended.";
/// What a member of a test event is told when they ask for its board.
pub const TEST_RESULTS_HIDDEN: &str = "Results are hidden for a test event";
/// What a member of a closed test event is told (its results stay hidden).
pub const TEST_EVENT_ENDED: &str = "This test event has ended.";

/// `GET /api/event/status`: the caller's live event, or the one they were
/// in that closed in the last 7 days (with its board visible), or
/// `{event: null}`. `score`, `rank` and `bonus_mode` join from the reveal
/// (Tasks 5 and 5b);
/// a closed event's come from its final board. When the board can't be
/// scored, `score_unavailable` says why instead. An event closed before
/// its reveal has `notice` "This event ended." and no board; a closed
/// test event has "This test event has ended." A test
/// event's status says `test: true` and never carries the board: no
/// `score`, `rank` or `bonus_mode`, and `leaderboard_visible` is false.
///
/// Each poll of a live event marks the caller active on the facilitator's
/// board (in memory, Task 7). From the reveal on, the board, the reveal
/// and the clock come from the event's board snapshot, so polls between
/// changes neither score nor read the log.
async fn status(State(state): State<AppState>, Extension(user): Extension<User>) -> ApiResult {
    let server = server_of(&state)?;
    let body = match my_event(&server, &user.id)? {
        Some((event, team)) => {
            let now = unix_seconds(server.clock.now());
            if event.state.is_live() {
                server.presence.seen(&event.id, &user.id, now);
            }
            let snap = match event.state {
                EventState::Revealed | EventState::Closed => Some(
                    leaderboard::poll(&state, &server, &event, None)?
                        .snapshot()
                        .clone(),
                ),
                _ => None,
            };
            let visible = !event.settings.test
                && match (event.state, &snap) {
                    (EventState::Revealed, _) => true,
                    (EventState::Closed, Some(s)) => s.revealed,
                    _ => false,
                };
            let elapsed = match &snap {
                Some(s) => s.elapsed(now),
                None => server.events.elapsed(&event.id).map_err(member_error)?,
            };
            let mut body = status_json(&server, &event, team.as_ref(), visible, elapsed)?;
            if event.state == EventState::Closed && !visible {
                body["notice"] = json!(if event.settings.test {
                    TEST_EVENT_ENDED
                } else {
                    EVENT_ENDED
                });
            }
            if visible {
                // The rule the board was scored under, so the screen can
                // label it: a closed event's is its final board's.
                let mode = match snap.as_ref().map(|s| &s.leaderboard) {
                    Some(Ok(board)) => board.bonus_mode,
                    _ => event.settings.bonus_mode,
                };
                body["bonus_mode"] = json!(mode);
            }
            if let (Some(t), true, Some(snap)) = (&team, visible, &snap) {
                // A board that can't be scored costs the score, never the
                // status that tells the member's screen where the event is.
                match &snap.leaderboard {
                    Ok(board) => {
                        if let Some(row) = board.rows.iter().find(|r| r.team_id == t.id) {
                            body["score"] = json!(row.total);
                            body["rank"] = json!(row.rank);
                        }
                    }
                    Err(why) => body["score_unavailable"] = json!(why),
                }
            }
            body
        }
        None => json!({ "event": null }),
    };
    Ok(Json(body).into_response())
}

/// `GET /api/event/leaderboard`: the board of the caller's event (as
/// [`status`] finds it), from the reveal on; 403 before, and always for a
/// test event ([`TEST_RESULTS_HIDDEN`]); 404 when they aren't in one.
/// Only ever the caller's own event.
async fn leaderboard(State(state): State<AppState>, Extension(user): Extension<User>) -> ApiResult {
    let server = server_of(&state)?;
    let Some((event, _)) = my_event(&server, &user.id)? else {
        return Err(error(StatusCode::NOT_FOUND, "You aren't in an event"));
    };
    if event.settings.test {
        return Err(error(StatusCode::FORBIDDEN, TEST_RESULTS_HIDDEN));
    }
    if !leaderboard_visible(&state, &server, &event)? {
        let why = if event.state == EventState::Closed {
            EVENT_ENDED
        } else {
            LEADERBOARD_LATER
        };
        return Err(error(StatusCode::FORBIDDEN, why));
    }
    let board = leaderboard::board(&state, &server, &event)?;
    Ok(Json(leaderboard::board_json(&event, &board)).into_response())
}

/// `user`'s table in `event`, from its roster.
fn team_of(server: &ServerState, event: &Event, user: &str) -> Result<Option<Team>, ApiError> {
    let member = server
        .events
        .members(&event.id)
        .map_err(member_error)?
        .into_iter()
        .find(|m| m.user_id == user);
    let Some(team_id) = member.and_then(|m| m.team_id) else {
        return Ok(None);
    };
    Ok(server
        .events
        .teams(&event.id)
        .map_err(member_error)?
        .into_iter()
        .find(|t| t.id == team_id))
}

/// What a member's screen shows: the event (with the module it plays), their table and its members'
/// display names, the tables to pick from (self-select only), and whether
/// they may pick and see the board.
fn status_json(
    server: &ServerState,
    event: &Event,
    team: Option<&Team>,
    leaderboard_visible: bool,
    elapsed: i64,
) -> Result<Value, ApiError> {
    let team_json = match team {
        Some(t) => {
            let mut names = Vec::new();
            for m in server.events.members(&event.id).map_err(member_error)? {
                if m.team_id.as_deref() == Some(t.id.as_str()) {
                    if let Some(u) = server.accounts.get(&m.user_id).map_err(internal)? {
                        names.push(u.display_name);
                    }
                }
            }
            json!({"id": t.id, "name": t.name, "members": names})
        }
        None => Value::Null,
    };
    let self_select = event.settings.team_mode == TeamMode::SelfSelect;
    let tables: Vec<Value> = if self_select {
        server
            .events
            .teams(&event.id)
            .map_err(member_error)?
            .into_iter()
            .map(|t| json!({"id": t.id, "name": t.name}))
            .collect()
    } else {
        Vec::new()
    };
    Ok(json!({
        "event": {
            "id": event.id,
            "title": event.title,
            // The module the event plays, so a member's screen can open it.
            "module_id": event.module_id,
            "state": event.state,
            "elapsed": elapsed,
            "duration_min": event.settings.duration_min,
            "team_mode": event.settings.team_mode,
            "test": event.settings.test,
        },
        "team": team_json,
        "tables": tables,
        "can_choose_team": self_select && event.state == EventState::Lobby,
        "leaderboard_visible": leaderboard_visible,
    }))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TeamChoice {
    team: String,
}

/// `POST /api/event/team` with `{team}`: a member of a `self_select` event
/// picks or switches table, until it starts running (409 with the reason
/// otherwise, as in an `assigned` event). Returns their status.
async fn choose_team(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    ApiJson(body): ApiJson<TeamChoice>,
) -> ApiResult {
    let server = server_of(&state)?;
    let Some((event, _)) = server
        .events
        .live_membership(&user.id)
        .map_err(member_error)?
    else {
        return Err(error(StatusCode::NOT_FOUND, "You aren't in a live event"));
    };
    match server
        .events
        .seat(&event.id, &user.id, Some(&body.team), SeatBy::Member)
    {
        Ok(()) => {}
        // "The facilitator assigns tables in this event": a rule of the
        // event, like the start, so the same 409.
        Err(EventError::Forbidden(why)) => return Err(error(StatusCode::CONFLICT, why)),
        Err(e) => return Err(member_error(e)),
    }
    let team = team_of(&server, &event, &user.id)?;
    let event = server.events.get(&event.id).map_err(member_error)?;
    let visible = leaderboard_visible(&state, &server, &event)?;
    let elapsed = server.events.elapsed(&event.id).map_err(member_error)?;
    Ok(Json(status_json(
        &server,
        &event,
        team.as_ref(),
        visible,
        elapsed,
    )?)
    .into_response())
}

/// `/api/me`'s `event` for a member of a live event: `{id, title, team?}`,
/// or `{id, title, unreadable: true, reason}` for one this version can't
/// read; `None` for anyone else.
pub(super) fn me_event(server: &ServerState, user: &str) -> Result<Option<Value>, ApiError> {
    match server.events.live_membership(user) {
        Ok(Some((event, team))) => {
            let mut v = json!({"id": event.id, "title": event.title});
            if let Some(t) = team {
                v["team"] = json!({"id": t.id, "name": t.name});
            }
            Ok(Some(v))
        }
        Ok(None) => Ok(None),
        Err(EventError::Unreadable(_)) => Ok(server
            .events
            .live_event_ref(user)
            .map_err(event_error)?
            .map(|r| {
                json!({"id": r.id, "title": r.title, "unreadable": true,
                       "reason": UNREADABLE_MEMBER})
            })),
        Err(e) => Err(event_error(e)),
    }
}
