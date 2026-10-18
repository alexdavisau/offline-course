//! Per-user preferences (design §3.11): `GET`/`PUT /api/prefs`, and what
//! turning the game layer off hides from the learner's API answers.

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::Value;

use super::api::{internal, learner};
use super::auth::server_state;
use super::{error, ApiError, ApiJson, AppState};
use crate::accounts::prefs::Prefs;
use crate::accounts::unix_seconds;
use crate::progress::Learner;

/// Mounted with the learner routes, so the server puts a session in front.
pub(super) fn routes() -> Router<AppState> {
    Router::new().route("/api/prefs", get(get_prefs).put(put_prefs))
}

/// Whether this learner has turned the game layer off (server role only;
/// the local app has no saved preferences yet).
pub(super) fn game_off(state: &AppState, who: &Learner) -> Result<bool, ApiError> {
    match server_state(state) {
        Some(server) => Ok(server.prefs.current(&who.id).map_err(internal)?.game_off()),
        None => Ok(false),
    }
}

/// Removes XP and levels from a progress summary.
pub(super) fn hide_game(summary: &mut Value) {
    if let Some(o) = summary.as_object_mut() {
        for key in ["xp", "level", "level_floor", "next_level_at"] {
            o.remove(key);
        }
    }
    for r in summary["recent"].as_array_mut().into_iter().flatten() {
        if let Some(o) = r.as_object_mut() {
            o.remove("xp");
        }
    }
}

/// No saved preferences in the local app yet: they come with sync.
fn no_local_prefs() -> ApiError {
    error(
        StatusCode::NOT_FOUND,
        "Preferences are saved on the server, not in the local app yet",
    )
}

/// The signed-in user's preferences; defaults before the first save.
async fn get_prefs(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let who = learner(&state, &headers)?;
    let server = server_state(&state).ok_or_else(no_local_prefs)?;
    let prefs = server.prefs.current(&who.id).map_err(internal)?;
    Ok(Json(prefs).into_response())
}

/// Replaces the user's preferences. Unknown keys and out-of-range values
/// are a 422.
async fn put_prefs(
    State(state): State<AppState>,
    headers: HeaderMap,
    ApiJson(prefs): ApiJson<Prefs>,
) -> Result<Response, ApiError> {
    let who = learner(&state, &headers)?;
    let server = server_state(&state).ok_or_else(no_local_prefs)?;
    if let Some(problem) = prefs.problem() {
        return Err(error(StatusCode::UNPROCESSABLE_ENTITY, problem));
    }
    let at = unix_seconds(server.clock.now());
    server.prefs.set(&who.id, &prefs, at).map_err(internal)?;
    Ok(Json(prefs).into_response())
}
