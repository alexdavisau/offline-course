//! The facilitator's event routes (Plan 2d Task 2, design §3.10): events,
//! their settings and tables, and the lifecycle control (Start, Pause,
//! Resume, Reveal and Close). Mounted only from
//! `roles::facilitator_handlers`, behind the facilitator role, and only in
//! the server role.
//!
//! Events are shared by every facilitator (co-facilitators in a big room);
//! `created_by` records who made one. Every write appends to `em_log` with
//! the acting user's id (the store does that) and logs one audit line
//! (§3.12): the action, the event id and the actor's username.

use std::collections::HashMap;
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::{Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post, MethodRouter};
use axum::{Extension, Json};
use serde::Deserialize;
use serde_json::{json, Value};

use super::api::{has_sandbox, internal};
use super::auth::{card_origin, server_state};
use super::{error, ApiError, ApiJson, AppState, OptionalJson};
use crate::accounts::User;
use crate::eventmode::{Event, EventError, EventSettings, EventState, Team, MAX_TABLES};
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
    ]
}

/// The server state; these routes are never mounted in the local app.
fn server_of(state: &AppState) -> Result<Arc<ServerState>, ApiError> {
    server_state(state)
        .cloned()
        .ok_or_else(|| error(StatusCode::NOT_FOUND, "no such endpoint"))
}

/// An [`EventError`] as its status, with each problem listed under
/// `errors` when there are several.
fn event_error(e: EventError) -> ApiError {
    match e {
        EventError::Db(e) => internal(e),
        EventError::Invalid(errs) => {
            error(StatusCode::BAD_REQUEST, errs.join("; ")).with("errors", json!(errs))
        }
        e => {
            let status =
                StatusCode::from_u16(e.status()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
            error(status, e.to_string())
        }
    }
}

fn bad_request(message: impl Into<String>) -> ApiError {
    error(StatusCode::BAD_REQUEST, message)
}

/// The audit line for one facilitator write (§3.12).
fn audit(server: &ServerState, action: &str, event_id: &str, actor: &User) {
    (server.log)(format!(
        "facilitator: action {action} event {event_id} actor {}",
        actor.username
    ));
}

/// The event as the facilitator console sees it: the event (with its
/// settings and state), its tables, its roster and the origin cards print.
fn detail_json(server: &ServerState, id: &str) -> Result<Value, ApiError> {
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
    Ok(detail_value(server, &event, &teams, json!(roster)))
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
                "tables": s.tables,
                "members": s.members,
                "created_by": s.event.created_by,
                "created_at": s.event.created_at,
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
    audit(&server, "create", &event.id, &actor);
    // Built from what the create's own transaction returned (no roster yet,
    // no further reads), so nothing after the commit can fail and tempt a
    // retry into a duplicate event.
    let body = detail_value(&server, &event, &teams, json!([]));
    Ok((StatusCode::CREATED, Json(body)).into_response())
}

async fn event_detail(State(state): State<AppState>, Path(id): Path<String>) -> ApiResult {
    let server = server_of(&state)?;
    Ok(Json(detail_json(&server, &id)?).into_response())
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
    let (_, changed) = server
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
        audit(&server, "update", &id, &actor);
    }
    Ok(Json(detail_json(&server, &id)?).into_response())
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
    audit(&server, "add_table", &id, &actor);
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
    let team = server
        .events
        .rename_team(&id, &team, &body.name, &actor.id)
        .map_err(event_error)?;
    audit(&server, "rename_table", &id, &actor);
    Ok(Json(team).into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Transition {
    to: String,
}

/// Start, Pause, Resume, Reveal and Close: `{to}` through the state
/// machine. An illegal move is 409 with the reason.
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
    let event = server
        .events
        .transition(&id, to, &actor.id)
        .map_err(event_error)?;
    audit(&server, &format!("transition_{}", to.as_str()), &id, &actor);
    Ok(Json(event).into_response())
}
