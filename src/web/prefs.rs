//! Per-user preferences (design section 3.11): `GET`/`PUT /api/prefs`, and what
//! turning the game layer off hides from the learner's API answers.

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::Value;

use super::api::{internal, learner};
use super::auth::server_state;
use super::sync::prefs_error;
use super::{error, ApiError, ApiJson, AppState};
use crate::accounts::prefs::check;
use crate::accounts::unix_seconds;
use crate::progress::Learner;

/// Mounted with the learner routes, so the server puts a session in front.
pub(super) fn routes() -> Router<AppState> {
    Router::new().route("/api/prefs", get(get_prefs).put(put_prefs))
}

/// Whether this learner has turned the game layer off: the account's
/// preferences on the server, the profile's in the local app.
pub(super) fn game_off(state: &AppState, who: &Learner) -> Result<bool, ApiError> {
    if let Some(server) = server_state(state) {
        return Ok(server.prefs.current(&who.id).map_err(internal)?.game_off());
    }
    match &state.sync {
        Some(c) => Ok(c
            .sync_store()
            .current_prefs(&who.id)
            .map_err(internal)?
            .game_off()),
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

fn no_prefs_store() -> ApiError {
    internal("the local app has no preferences store")
}

/// The learner's preferences (the signed-in user's, or the profile's in
/// the local app, which sync carries both ways); defaults before the
/// first save.
async fn get_prefs(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let who = learner(&state, &headers)?;
    let prefs = match (server_state(&state), &state.sync) {
        (Some(server), _) => server.prefs.current(&who.id).map_err(internal)?,
        (None, Some(c)) => c.sync_store().current_prefs(&who.id).map_err(internal)?,
        (None, None) => return Err(no_prefs_store()),
    };
    Ok(Json(prefs).into_response())
}

/// Merges a save into the learner's preferences, key by key: a key left
/// out keeps its stored value (an older page's save never drops the
/// practice OS), and keys this app doesn't know are kept for one that
/// does. Answers with what they now are. A value of the wrong type, out of
/// range or unknown (a practice OS), or preferences over the size cap, are
/// a 422.
async fn put_prefs(
    State(state): State<AppState>,
    headers: HeaderMap,
    ApiJson(body): ApiJson<Value>,
) -> Result<Response, ApiError> {
    let who = learner(&state, &headers)?;
    check(&body).map_err(|e| error(StatusCode::UNPROCESSABLE_ENTITY, e.0))?;
    let prefs = match (server_state(&state), &state.sync) {
        (Some(server), _) => {
            let at = unix_seconds(server.clock.now());
            server.prefs.set(&who.id, &body, at).map_err(prefs_error)?
        }
        (None, Some(c)) => {
            let at = unix_seconds(std::time::SystemTime::now());
            c.sync_store()
                .set_prefs(&who.id, &body, at)
                .map_err(prefs_error)?
        }
        (None, None) => return Err(no_prefs_store()),
    };
    Ok(Json(prefs).into_response())
}
