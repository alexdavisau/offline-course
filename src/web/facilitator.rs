//! The facilitator's event routes (Plan 2d Tasks 2, 3, 5, 6 and 7, design
//! §3.10): events, their settings and tables, the lifecycle control
//! (Start, Pause, Resume, Reveal and Close), the leaderboard, prizes, the
//! live board, and the
//! roster: finding learners, adding them, seating and removing them. Mounted only from
//! `roles::facilitator_handlers`, behind the facilitator role, and only in
//! the server role.
//!
//! Events are shared by every facilitator (co-facilitators in a big room);
//! `created_by` records who made one. Every write appends to `em_log` with
//! the acting user's id (the store does that) and logs one audit line
//! (§3.12): the action, the event id, the actor's username and what was
//! touched (a member's username, a table's name, an award's points and
//! log `seq`, a move's from and to), never an award's label or a secret.
//! Names are quoted, so a name can't add a line.
//!
//! Before the start (`draft` or `lobby`) the facilitator's reads and
//! writes bring an event to the course as loaded now ([`follow`], I1).

use std::collections::HashMap;
use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::{Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post, MethodRouter};
use axum::{Extension, Json};
use serde::Deserialize;
use serde_json::{json, Value};

use super::api::{event_error, has_sandbox, internal};
use super::auth::{card_origin, server_state};
use super::{error, ApiError, ApiJson, AppState, OptionalJson};
use crate::accounts::{unix_seconds, username_key, User, UserRole};
use crate::eventmode::board::Poll;
use crate::eventmode::{
    runs_in_event, Event, EventError, EventSettings, EventState, SeatBy, Team, MAX_TABLES,
};
use crate::server::ServerState;

type ApiResult = Result<Response, ApiError>;

/// The facilitator's routes, for `roles::facilitator_handlers`.
pub(super) fn handlers() -> Vec<(Method, &'static str, MethodRouter<AppState>)> {
    vec![
        (Method::GET, "/api/facilitator/events", get(list_events)),
        (Method::POST, "/api/facilitator/events", post(create_event)),
        (
            Method::GET,
            "/api/facilitator/events/{id}",
            get(event_detail),
        ),
        (
            Method::PATCH,
            "/api/facilitator/events/{id}",
            patch(update_event),
        ),
        (
            Method::DELETE,
            "/api/facilitator/events/{id}",
            axum::routing::delete(delete_event),
        ),
        (
            Method::POST,
            "/api/facilitator/events/{id}/teams",
            post(add_team),
        ),
        (
            Method::PATCH,
            "/api/facilitator/events/{id}/teams/{team}",
            patch(rename_team),
        ),
        (
            Method::POST,
            "/api/facilitator/events/{id}/transition",
            post(transition),
        ),
        (
            Method::GET,
            "/api/facilitator/events/{id}/leaderboard",
            get(leaderboard),
        ),
        (
            Method::GET,
            "/api/facilitator/events/{id}/board",
            get(live_board),
        ),
        (
            Method::POST,
            "/api/facilitator/events/{id}/awards",
            post(award),
        ),
        (
            Method::POST,
            "/api/facilitator/events/{id}/awards/{award}/void",
            post(void_award),
        ),
        (Method::GET, "/api/facilitator/modules", get(event_modules)),
        (Method::GET, "/api/facilitator/users", get(find_users)),
        (
            Method::POST,
            "/api/facilitator/events/{id}/members",
            post(add_members),
        ),
        (
            Method::PATCH,
            "/api/facilitator/events/{id}/members/{user}",
            patch(seat_member),
        ),
        (
            Method::DELETE,
            "/api/facilitator/events/{id}/members/{user}",
            axum::routing::delete(remove_member),
        ),
    ]
}

/// The server state; these routes are never mounted in the local app.
fn server_of(state: &AppState) -> Result<Arc<ServerState>, ApiError> {
    server_state(state)
        .cloned()
        .ok_or_else(|| error(StatusCode::NOT_FOUND, "no such endpoint"))
}

fn bad_request(message: impl Into<String>) -> ApiError {
    error(StatusCode::BAD_REQUEST, message)
}

/// The audit line for one facilitator write (§3.12), with `detail`, what
/// it touched, when there is any.
fn audit(server: &ServerState, action: &str, event_id: &str, actor: &User, detail: &str) {
    let detail = if detail.is_empty() {
        String::new()
    } else {
        format!(" {detail}")
    };
    (server.log)(format!(
        "facilitator: action {action} event {event_id} actor {}{detail}",
        actor.username
    ));
}

/// A table's name for an audit line, quoted, or its id when it is gone.
fn table_label(server: &ServerState, event_id: &str, team_id: Option<&str>) -> String {
    let Some(team_id) = team_id else {
        return "none".to_string();
    };
    server
        .events
        .teams(event_id)
        .ok()
        .and_then(|ts| ts.into_iter().find(|t| t.id == team_id))
        .map_or_else(|| format!("id {team_id}"), |t| format!("{:?}", t.name))
}

/// A person's username for an audit line, quoted, or their id when the
/// account is gone.
fn user_label(server: &ServerState, user_id: &str) -> String {
    match server.accounts.get(user_id) {
        Ok(Some(u)) => format!("{:?}", u.username),
        _ => format!("id {user_id}"),
    }
}

/// Before the start, brings event `id` to the course as loaded now
/// ([`crate::eventmode::EventStore::follow_loaded`]), with an audit line
/// when it moves. Returns the event and, when its settings no longer fit
/// the course, what doesn't fit.
fn follow(
    state: &AppState,
    server: &ServerState,
    id: &str,
    actor: &User,
) -> Result<(Event, Option<String>), ApiError> {
    let before = server.events.get(id).map_err(event_error)?;
    if !matches!(before.state, EventState::Draft | EventState::Lobby) {
        return Ok((before, None));
    }
    let set = state.modules.snapshot();
    let m = set.modules.iter().find(|m| m.id == before.module_id);
    let (event, why) = server
        .events
        .follow_loaded(id, m, has_sandbox(state), &actor.id)
        .map_err(event_error)?;
    if event.module_version != before.module_version {
        audit(
            server,
            "follow_course",
            id,
            actor,
            &course_moved(&before, &event),
        );
    }
    Ok((event, why))
}

/// The audit detail for an event that now plays another module version.
fn course_moved(before: &Event, after: &Event) -> String {
    format!(
        "module_version {:?} to {:?}",
        before.module_version, after.module_version
    )
}
/// The event as the facilitator console sees it: the event (with its
/// settings and state), its tables, its roster and the origin cards print.
fn detail_json(server: &ServerState, id: &str) -> Result<Value, ApiError> {
    detail_json_with(server, id, None)
}

/// [`detail_json`], with `course_changed`: why the event's settings no
/// longer fit the course as loaded now, when they don't.
fn detail_json_with(
    server: &ServerState,
    id: &str,
    course_changed: Option<String>,
) -> Result<Value, ApiError> {
    let (event, teams, members) = server.events.detail(id).map_err(event_error)?;
    let names: HashMap<&str, &str> = teams
        .iter()
        .map(|t| (t.id.as_str(), t.name.as_str()))
        .collect();
    let mut roster = Vec::with_capacity(members.len());
    for m in &members {
        let user = server.accounts.get(&m.user_id).map_err(internal)?;
        roster.push(json!({
            "user_id": m.user_id,
            "username": user.as_ref().map(|u| &u.username),
            "display_name": user.as_ref().map(|u| &u.display_name),
            "team_id": m.team_id,
            "table": m.team_id.as_deref().and_then(|t| names.get(t)),
        }));
    }
    let mut v = detail_value(server, &event, &teams, json!(roster));
    if let Some(why) = course_changed {
        v["course_changed"] = json!(why);
    }
    Ok(v)
}

fn detail_value(server: &ServerState, event: &Event, teams: &[Team], roster: Value) -> Value {
    let mut v = json!(event);
    v["teams"] = json!(teams);
    v["roster"] = roster;
    v["card_origin"] = json!(card_origin(&server.config));
    v
}

/// Every event, newest first, with its number of tables and members. An
/// event this version can't read is listed with `unreadable: true` and a
/// `reason`, never failing the list.
async fn list_events(State(state): State<AppState>) -> ApiResult {
    let server = server_of(&state)?;
    let list: Vec<Value> = server
        .events
        .summaries()
        .map_err(event_error)?
        .into_iter()
        .map(|row| match row {
            Ok(s) => json!({
                "id": s.event.id,
                "title": s.event.title,
                "module_id": s.event.module_id,
                "state": s.event.state,
                "team_mode": s.event.settings.team_mode,
                "bonus_mode": s.event.settings.bonus_mode,
                // A test event (Plan 2d.1), so a report or certificate
                // can leave it out.
                "test": s.event.settings.test,
                "tables": s.tables,
                "members": s.members,
                "created_by": s.event.created_by,
                "created_at": s.event.created_at,
                // When it was last opened, started or resumed, and when it
                // closes itself if nothing changes (a day after its last
                // change, or a week while paused).
                "live_since": s.live_since,
                "auto_close_at": s.auto_close_at,
            }),
            // Listed, so the console can say so; its detail and actions
            // answer 409 with the same reason.
            Err(u) => json!({
                "id": u.id,
                "title": u.title,
                "state": null,
                "unreadable": true,
                "reason": u.reason,
            }),
        })
        .collect();
    Ok(Json(list).into_response())
}

/// `GET /api/facilitator/modules`: the modules an event can play on this
/// server (their default settings validate, sandbox or not), for the
/// console: `{id, title, version, defaults, chapters, lesson_titles}`
/// (`lesson_titles` maps each lesson key to its title), each
/// chapter `{dir, title, lessons, needs_local}`, where `needs_local`
/// counts its lessons that can't be in an event here (they need the
/// learner's own computer, or run learner Python).
async fn event_modules(State(state): State<AppState>) -> ApiResult {
    server_of(&state)?;
    let sandbox_on = has_sandbox(&state);
    let set = state.modules.snapshot();
    let list: Vec<Value> = set
        .modules
        .iter()
        .filter_map(|m| {
            let defaults = EventSettings::default_for(m, sandbox_on);
            defaults.validate(m, sandbox_on).ok()?;
            let chapters: Vec<Value> = m
                .chapters
                .iter()
                .map(|c| {
                    let needs_local = c
                        .lessons
                        .iter()
                        .filter(|l| runs_in_event(l, sandbox_on).is_err())
                        .count();
                    json!({
                        "dir": c.dir,
                        "title": c.title,
                        "lessons": c.lessons.len(),
                        "needs_local": needs_local,
                    })
                })
                .collect();
            // The board names lessons by key; the console shows these.
            let titles: serde_json::Map<String, Value> = m
                .lessons()
                .map(|l| (l.key.clone(), json!(l.title)))
                .collect();
            Some(json!({
                "id": m.id,
                "title": m.title,
                "version": m.version,
                "defaults": defaults,
                "chapters": chapters,
                "lesson_titles": titles,
            }))
        })
        .collect();
    Ok(Json(list).into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewEvent {
    title: String,
    module_id: String,
    /// Laid over the module's defaults ([`EventSettings::default_for`]).
    settings: Option<Value>,
    /// "Table 1…n".
    tables: Option<usize>,
    /// Or the tables' names.
    names: Option<Vec<String>>,
}

/// The tables a new event starts with: `tables` (1 to [`MAX_TABLES`])
/// named "Table 1…n", or `names`. The count is checked before any name is
/// made, so a huge `tables` costs nothing.
fn table_names(tables: Option<usize>, names: Option<Vec<String>>) -> Result<Vec<String>, ApiError> {
    let out_of_range = || bad_request(format!("An event starts with 1 to {MAX_TABLES} tables"));
    match (tables, names) {
        (Some(n), None) if (1..=MAX_TABLES).contains(&n) => {
            Ok((1..=n).map(|i| format!("Table {i}")).collect())
        }
        (None, Some(names)) if (1..=MAX_TABLES).contains(&names.len()) => Ok(names),
        (Some(_), None) | (None, Some(_)) => Err(out_of_range()),
        _ => Err(bad_request(format!(
            "Give either tables (1 to {MAX_TABLES}) or names"
        ))),
    }
}

/// Creates a draft event with its tables: 201 with the event as
/// [`event_detail`] shows it.
async fn create_event(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    ApiJson(body): ApiJson<NewEvent>,
) -> ApiResult {
    let server = server_of(&state)?;
    let names = table_names(body.tables, body.names)?;
    // The library gate (Plan 2e, E1), read across the snapshot and the
    // write, so a course change can't land between them.
    let gate = server
        .library_gate
        .read()
        .unwrap_or_else(|e| e.into_inner());
    let set = state.modules.snapshot();
    let m = set
        .modules
        .iter()
        .find(|m| m.id == body.module_id)
        .ok_or_else(|| bad_request(format!("There is no module \"{}\"", body.module_id)))?;
    let sandbox_on = has_sandbox(&state);
    let mut settings = EventSettings::default_for(m, sandbox_on);
    if let Some(patch) = &body.settings {
        settings = settings
            .patched(patch)
            .map_err(|e| event_error(EventError::Invalid(e)))?;
    }
    let (event, teams) = server
        .events
        .create_with_tables(&body.title, m, settings, sandbox_on, &names, &actor.id)
        .map_err(event_error)?;
    drop(gate);
    audit(
        &server,
        "create",
        &event.id,
        &actor,
        &format!("module {:?} tables {}", event.module_id, teams.len()),
    );
    // Built from what the create's own transaction returned (no roster yet,
    // no further reads), so nothing after the commit can fail and tempt a
    // retry into a duplicate event.
    let body = detail_value(&server, &event, &teams, json!([]));
    Ok((StatusCode::CREATED, Json(body)).into_response())
}

/// The event as the console shows it; before the start it first follows
/// the course as loaded now, and says (`course_changed`) when its settings
/// no longer fit it.
async fn event_detail(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    Path(id): Path<String>,
) -> ApiResult {
    let server = server_of(&state)?;
    let (_, why) = follow(&state, &server, &id, &actor)?;
    Ok(Json(detail_json_with(&server, &id, why)?).into_response())
}

/// Before the start, a board can't be drawn for settings that no longer
/// fit the course: 409 saying what doesn't.
fn followed_for_board(
    state: &AppState,
    server: &ServerState,
    id: &str,
    actor: &User,
) -> Result<Event, ApiError> {
    match follow(state, server, id, actor)? {
        (_, Some(why)) => Err(error(StatusCode::CONFLICT, why)),
        (event, None) => Ok(event),
    }
}

/// `GET …/leaderboard`: the event's board, in any state (the facilitator
/// always sees it), with each table's breakdown; a closed event's is the
/// final board kept at the close.
async fn leaderboard(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    Path(id): Path<String>,
) -> ApiResult {
    let server = server_of(&state)?;
    let event = followed_for_board(&state, &server, &id, &actor)?;
    let board = super::leaderboard::board(&state, &server, &event)?;
    Ok(Json(super::leaderboard::board_json(&event, &board)).into_response())
}

/// `GET …/board?since=<token>`: the live board (Task 7), in any state.
/// With `since` equal to the event's change token it is
/// `{unchanged: true, token, live}`, read without scoring and without the
/// event's progress or log; `live` carries only what moves without a new
/// token (`elapsed`, `remaining`, and each table's members with `active`).
/// Otherwise the whole board: `{event, token, bonus_mode, header, tables}`.
/// 409 when the event's module can't draw it (missing, or another
/// version loaded).
async fn live_board(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> ApiResult {
    let server = server_of(&state)?;
    let event = followed_for_board(&state, &server, &id, &actor)?;
    let since = q.get("since").map(String::as_str);
    let poll = super::leaderboard::poll(&state, &server, &event, since)?;
    let now = unix_seconds(server.clock.now());
    let active = server.presence.active(&event.id, now);
    let snap = poll.snapshot();
    if let Poll::Unchanged(_) = poll {
        return Ok(Json(snap.unchanged_json(&active, now)).into_response());
    }
    let mut body = snap
        .board_json(&active, now)
        .map_err(|why| error(StatusCode::CONFLICT, why))?;
    body["event"] = json!({"id": event.id, "title": event.title, "state": event.state});
    Ok(Json(body).into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EventPatch {
    title: Option<String>,
    /// Laid over the current settings, key by key.
    settings: Option<Value>,
    /// Laid over the current points, key by key.
    points: Option<Value>,
}

/// Changes the title (until the event closes), or the settings and points
/// (in `draft` or `lobby` only, 409 after). New settings are validated
/// again against the event's module.
async fn update_event(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    Path(id): Path<String>,
    ApiJson(body): ApiJson<EventPatch>,
) -> ApiResult {
    let server = server_of(&state)?;
    let patch = match (body.settings, body.points) {
        (None, None) => None,
        (settings, points) => {
            let mut patch = settings.unwrap_or_else(|| json!({}));
            if !patch.is_object() {
                return Err(bad_request("The settings are an object"));
            }
            if let Some(points) = points {
                patch["points"] = match patch.get("points") {
                    Some(given) => crate::eventmode::settings::merged(given, &points),
                    None => points,
                };
            }
            Some(patch)
        }
    };
    if body.title.is_none() && patch.is_none() {
        return Err(bad_request("Give a title, settings or points to change"));
    }
    let event = server.events.get(&id).map_err(event_error)?;
    let set = state.modules.snapshot();
    let m = set.modules.iter().find(|m| m.id == event.module_id);
    if patch.is_some() && m.is_none() {
        return Err(error(
            StatusCode::CONFLICT,
            format!(
                "The module {} isn't loaded on this server, so the settings can't change",
                event.module_id
            ),
        ));
    }
    let (after, changed) = server
        .events
        .update(
            &id,
            m,
            body.title.as_deref(),
            patch.as_ref(),
            has_sandbox(&state),
            &actor.id,
        )
        .map_err(event_error)?;
    if changed {
        let mut what = Vec::new();
        if after.title != event.title {
            what.push("title".to_string());
        }
        if after.settings != event.settings {
            what.push("settings".to_string());
        }
        if after.module_version != event.module_version {
            what.push(course_moved(&event, &after));
        }
        audit(&server, "update", &id, &actor, &what.join(" "));
    }
    Ok(Json(detail_json(&server, &id)?).into_response())
}

/// `DELETE /api/facilitator/events/{id}`: deletes a test event, in draft
/// or once closed (409 with the reason for a real event, or in any other
/// state): its tables, roster and final board, and its tables' progress
/// and working files, nothing else ([`crate::eventmode::deletion`]). Its
/// log rows stay (append-only), and so does its row, marked deleted:
/// nothing lists or opens it again. Returns what went, as counts.
async fn delete_event(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    Path(id): Path<String>,
) -> ApiResult {
    let server = server_of(&state)?;
    // The library gate (Plan 2e, E1), read across the delete: a course
    // change lists the course's closed events and then keeps their boards,
    // so it sees this one either whole or gone, never vanishing between.
    let gate = server
        .library_gate
        .read()
        .unwrap_or_else(|e| e.into_inner());
    let d = server
        .events
        .delete_test_event(&id, &actor.id)
        .map_err(event_error)?;
    drop(gate);
    server.boards.forget(&id);
    // Its tables' events are gone (Plan 2g: Insights reads event tables).
    server.insights.invalidate();
    audit(
        &server,
        "delete_test_event",
        &id,
        &actor,
        &format!(
            "title {:?} from {} tables {} members {} progress_events {} work_files {} \
             final_board {} log_rows_kept {}",
            d.title,
            d.state.as_str(),
            d.tables,
            d.members,
            d.progress_events,
            d.work_files,
            d.final_board,
            d.log_rows_kept
        ),
    );
    Ok(Json(json!({
        "deleted": id,
        "tables": d.tables,
        "members": d.members,
        "progress_events": d.progress_events,
        "work_files": d.work_files,
        "final_board": d.final_board,
        "log_rows_kept": d.log_rows_kept,
    }))
    .into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewTeam {
    name: Option<String>,
}

/// Adds a table (in `draft`, `lobby` or `running`, so a late table can
/// start): 201 with the table.
async fn add_team(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    Path(id): Path<String>,
    OptionalJson(body): OptionalJson<NewTeam>,
) -> ApiResult {
    let server = server_of(&state)?;
    let name = body.and_then(|b| b.name);
    let team = server
        .events
        .add_team(&id, name.as_deref(), &actor.id)
        .map_err(event_error)?;
    audit(
        &server,
        "add_table",
        &id,
        &actor,
        &format!("table {:?}", team.name),
    );
    Ok((StatusCode::CREATED, Json(team)).into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TeamRename {
    name: String,
}

async fn rename_team(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    Path((id, team)): Path<(String, String)>,
    ApiJson(body): ApiJson<TeamRename>,
) -> ApiResult {
    let server = server_of(&state)?;
    let before = table_label(&server, &id, Some(&team));
    let team = server
        .events
        .rename_team(&id, &team, &body.name, &actor.id)
        .map_err(event_error)?;
    audit(
        &server,
        "rename_table",
        &id,
        &actor,
        &format!("table {before} to {:?}", team.name),
    );
    Ok(Json(team).into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Transition {
    to: String,
}

/// Start, Pause, Resume, Reveal and Close: `{to}` through the state
/// machine. An illegal move is 409 with the reason. Opening the lobby and
/// Start bring the event to the course as loaded now, or are 409 naming
/// what in its settings no longer fits (I1). Closing keeps the final
/// board.
async fn transition(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    Path(id): Path<String>,
    ApiJson(body): ApiJson<Transition>,
) -> ApiResult {
    let server = server_of(&state)?;
    let to = EventState::parse(&body.to).ok_or_else(|| {
        bad_request("The state to move to is one of lobby, running, paused, revealed or closed")
    })?;
    // Opening the lobby and Start bring the event to the course as loaded
    // now: the library gate (Plan 2e, E1) is read across the snapshot and
    // the write, so a course change can't land between them.
    let gate = matches!(to, EventState::Lobby | EventState::Running).then(|| {
        server
            .library_gate
            .read()
            .unwrap_or_else(|e| e.into_inner())
    });
    let before = server.events.get(&id).map_err(event_error)?;
    let set = state.modules.snapshot();
    let loaded = set.modules.iter().find(|m| m.id == before.module_id);
    let event = server
        .events
        .transition(&id, to, loaded, has_sandbox(&state), &actor.id)
        .map_err(event_error)?;
    drop(gate);
    let mut detail = format!("from {} to {}", before.state.as_str(), to.as_str());
    if event.module_version != before.module_version {
        detail = format!("{detail} {}", course_moved(&before, &event));
    }
    audit(
        &server,
        &format!("transition_{}", to.as_str()),
        &id,
        &actor,
        &detail,
    );
    if to == EventState::Closed {
        // The final board, as it stands at the close (never re-scored).
        super::leaderboard::freeze_at_close(&state, &server, &event);
    }
    Ok(Json(event).into_response())
}

// ------------------------------------------------------------- prizes

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewAward {
    team: String,
    points: i64,
    label: String,
}

/// `POST …/awards` with `{team, points, label}`: a prize (or a penalty)
/// for one table, -1000 to 1000 points, a plain-text label of 1 to 60
/// characters. Allowed while running, paused or revealed; 409 otherwise.
/// 201 with `{award, team, points, label}`: `award` is the log `seq` a
/// void names. It shows only in the leaderboard breakdown.
async fn award(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    Path(id): Path<String>,
    ApiJson(body): ApiJson<NewAward>,
) -> ApiResult {
    let server = server_of(&state)?;
    let seq = server
        .events
        .award(&id, &body.team, body.points, &body.label, &actor.id)
        .map_err(event_error)?;
    audit(
        &server,
        "award",
        &id,
        &actor,
        &format!(
            "table {} points {} award {seq}",
            table_label(&server, &id, Some(&body.team)),
            body.points
        ),
    );
    Ok((
        StatusCode::CREATED,
        Json(json!({
            "award": seq,
            "team": body.team,
            "points": body.points,
            "label": body.label.trim(),
        })),
    )
        .into_response())
}

/// `POST …/awards/{award}/void`: cancels the award at that log `seq` (the
/// award stays in the log). 404 for a row this event doesn't have; 409
/// for one that isn't an award, one already voided, or after the close.
async fn void_award(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    Path((id, award)): Path<(String, String)>,
) -> ApiResult {
    let server = server_of(&state)?;
    let seq: i64 = award
        .parse()
        .map_err(|_| error(StatusCode::NOT_FOUND, "No such award in this event"))?;
    let void = server
        .events
        .void_award(&id, seq, &actor.id)
        .map_err(event_error)?;
    audit(
        &server,
        "void_award",
        &id,
        &actor,
        &format!("award {seq} void {void}"),
    );
    Ok(Json(json!({"award": seq, "void": void})).into_response())
}

// ------------------------------------------------------------- the roster

/// The most people the picker returns.
const MAX_PICKED: usize = 50;
/// The most names one add request may carry.
const MAX_ADDED: usize = 200;

/// `GET /api/facilitator/users?q=[&event=<id>]`: up to 50 enabled
/// accounts that can play (learners; with `event` naming a test event,
/// facilitators too, Plan 2d.1) whose username or display name contains
/// `q` (any case), by username: `{id, username, display_name,
/// live_event?}`. Nothing else about a user: no roles, no password or
/// session data.
async fn find_users(
    State(state): State<AppState>,
    Query(q): Query<HashMap<String, String>>,
) -> ApiResult {
    let server = server_of(&state)?;
    let wanted = q
        .get("q")
        .map(|q| q.trim().to_lowercase())
        .unwrap_or_default();
    let test = match q.get("event") {
        Some(id) => server.events.get(id).map_err(event_error)?.settings.test,
        None => false,
    };
    let mut out = Vec::new();
    for u in pickable(&server, &wanted, test)? {
        let mut row = json!({
            "id": u.id,
            "username": u.username,
            "display_name": u.display_name,
        });
        // From the event's plain columns, so an event this version can't
        // read still shows.
        if let Some(live) = server.events.live_event_ref(&u.id).map_err(event_error)? {
            row["live_event"] = json!({"id": live.id, "title": live.title});
        }
        out.push(row);
    }
    Ok(Json(out).into_response())
}

/// The people picker's search, shared with the course managers' picker
/// (`GET /api/manage/people`, Plan 2e E38): up to [`MAX_PICKED`] enabled
/// learners (and facilitators too with `facilitators`) whose username or
/// display name contains `wanted` (already lower-cased), by username.
pub(super) fn pickable(
    server: &ServerState,
    wanted: &str,
    facilitators: bool,
) -> Result<Vec<User>, ApiError> {
    let mut users: Vec<User> = server
        .accounts
        .list()
        .map_err(internal)?
        .into_iter()
        .filter(|u| {
            !u.disabled
                && (u.has_role(UserRole::Learner)
                    || (facilitators && u.has_role(UserRole::Facilitator)))
        })
        .filter(|u| {
            wanted.is_empty()
                || username_key(&u.username).contains(wanted)
                || u.display_name.to_lowercase().contains(wanted)
        })
        .collect();
    users.sort_by_key(|u| username_key(&u.username));
    users.truncate(MAX_PICKED);
    Ok(users)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewMembers {
    #[serde(default)]
    user_ids: Vec<String>,
    /// Pasted usernames, one per entry; blank ones are skipped.
    #[serde(default)]
    usernames: Vec<String>,
    /// The table to seat them at.
    team: Option<String>,
}

/// `POST /api/facilitator/events/{id}/members`: adds each person named by
/// id or username (Task 1's rules), one at a time, so a pasted list
/// reports unknown names and people already in another live event
/// without failing the rest: `{added, refused: [{username, reason}],
/// already}`. Someone already on the roster is listed in `already`. The
/// event, its state and the table are checked first, for the whole
/// request.
async fn add_members(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    Path(id): Path<String>,
    ApiJson(body): ApiJson<NewMembers>,
) -> ApiResult {
    let server = server_of(&state)?;
    let names: Vec<&str> = body
        .usernames
        .iter()
        .map(|n| n.trim())
        .filter(|n| !n.is_empty())
        .collect();
    if body.user_ids.is_empty() && names.is_empty() {
        return Err(bad_request("Give user_ids or usernames to add"));
    }
    if body.user_ids.len() + names.len() > MAX_ADDED {
        return Err(bad_request(format!(
            "Add at most {MAX_ADDED} people at a time"
        )));
    }
    let event = server.events.get(&id).map_err(event_error)?;
    if !event.state.before_reveal() {
        return Err(error(
            StatusCode::CONFLICT,
            format!(
                "People can't be added once the event is {}",
                event.state.as_str()
            ),
        ));
    }
    if let Some(team) = &body.team {
        let teams = server.events.teams(&id).map_err(event_error)?;
        if !teams.iter().any(|t| t.id == *team) {
            return Err(error(StatusCode::NOT_FOUND, "No such table in this event"));
        }
    }

    let everyone = server.accounts.list().map_err(internal)?;
    let mut refused = Vec::new();
    let mut wanted: Vec<&User> = Vec::new();
    let named = body
        .user_ids
        .iter()
        .map(|uid| (uid.as_str(), everyone.iter().find(|u| u.id == *uid)))
        .chain(names.iter().map(|n| {
            let key = username_key(n);
            (
                *n,
                everyone.iter().find(|u| username_key(&u.username) == key),
            )
        }));
    for (given, user) in named {
        match user {
            None => refused.push(json!({"username": given, "reason": "No such user"})),
            Some(u) if !wanted.iter().any(|w| w.id == u.id) => wanted.push(u),
            Some(_) => {}
        }
    }

    let (mut added, mut already) = (Vec::new(), Vec::new());
    for u in wanted {
        let row = json!({"user_id": u.id, "username": u.username, "display_name": u.display_name});
        match server
            .events
            .add_members(&id, &[&u.id], body.team.as_deref(), &actor.id)
        {
            Ok(ids) if ids.is_empty() => already.push(row),
            Ok(_) => added.push(row),
            Err(EventError::Invalid(why)) => {
                refused.push(json!({"username": u.username, "reason": why.join("; ")}));
            }
            Err(EventError::Conflict(why) | EventError::Forbidden(why)) => {
                refused.push(json!({"username": u.username, "reason": why}));
            }
            Err(e) => return Err(event_error(e)),
        }
    }
    if !added.is_empty() {
        let names: Vec<String> = added
            .iter()
            .map(|r| format!("{:?}", r["username"].as_str().unwrap_or_default()))
            .collect();
        audit(
            &server,
            "add_members",
            &id,
            &actor,
            &format!(
                "members {} table {}",
                names.join(","),
                table_label(&server, &id, body.team.as_deref())
            ),
        );
    }
    Ok(Json(json!({"added": added, "refused": refused, "already": already})).into_response())
}

/// `PATCH /api/facilitator/events/{id}/members/{user}` with `{team}`: a
/// table's id seats or moves them, `null` unseats them (until the
/// reveal). Returns `{user_id, team_id, table}`.
async fn seat_member(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    Path((id, user)): Path<(String, String)>,
    ApiJson(body): ApiJson<Value>,
) -> ApiResult {
    let server = server_of(&state)?;
    let team = match body.as_object() {
        Some(o) if o.len() == 1 => match o.get("team") {
            Some(Value::String(t)) => Some(t.as_str()),
            Some(Value::Null) => None,
            _ => return Err(bad_request("Give {\"team\": <table id or null>}")),
        },
        _ => return Err(bad_request("Give {\"team\": <table id or null>}")),
    };
    let before = server
        .events
        .members(&id)
        .map_err(event_error)?
        .into_iter()
        .find(|m| m.user_id == user)
        .map(|m| m.team_id);
    server
        .events
        .seat(&id, &user, team, SeatBy::Facilitator(&actor.id))
        .map_err(event_error)?;
    // A seat that changes nothing writes nothing, so it isn't audited.
    if before != Some(team.map(str::to_string)) {
        let from = before.flatten();
        audit(
            &server,
            "seat",
            &id,
            &actor,
            &format!(
                "member {} table {} to {}",
                user_label(&server, &user),
                table_label(&server, &id, from.as_deref()),
                table_label(&server, &id, team)
            ),
        );
    }
    let table = match team {
        Some(t) => server
            .events
            .teams(&id)
            .map_err(event_error)?
            .into_iter()
            .find(|x| x.id == t)
            .map(|x| x.name),
        None => None,
    };
    Ok(Json(json!({"user_id": user, "team_id": team, "table": table})).into_response())
}

/// `DELETE /api/facilitator/events/{id}/members/{user}`: takes them off the
/// roster (until the reveal). What they did stays with their table.
async fn remove_member(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    Path((id, user)): Path<(String, String)>,
) -> ApiResult {
    let server = server_of(&state)?;
    server
        .events
        .remove(&id, &user, &actor.id)
        .map_err(event_error)?;
    audit(
        &server,
        "remove_member",
        &id,
        &actor,
        &format!("member {}", user_label(&server, &user)),
    );
    Ok(StatusCode::NO_CONTENT.into_response())
}
