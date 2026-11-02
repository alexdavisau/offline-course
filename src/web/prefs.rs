//! Per-user preferences (design section 3.11): `GET`/`PUT /api/prefs`, and what
//! turning the game layer off hides from the learner's API answers.

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::Value;

use super::api::{blocking, internal, learner, with_visible_modules};
use super::auth::server_state;
use super::sync::prefs_error;
use super::{error, ApiError, ApiJson, AppState};
use crate::accounts::prefs::{check, Prefs};
use crate::accounts::unix_seconds;
use crate::avatars;
use crate::progress::Learner;
use crate::theme::ThemeStore;

/// Mounted with the learner routes, so the server puts a session in front.
pub(super) fn routes() -> Router<AppState> {
    Router::new().route("/api/prefs", get(get_prefs).put(put_prefs))
}

/// This learner's preferences: the account's on the server, the
/// profile's in the local app; the defaults when there is no store.
pub(super) fn learner_prefs(state: &AppState, who: &Learner) -> Result<Prefs, ApiError> {
    if let Some(server) = server_state(state) {
        return server.prefs.current(&who.id).map_err(internal);
    }
    match &state.sync {
        Some(c) => c.sync_store().current_prefs(&who.id).map_err(internal),
        None => Ok(Prefs::default()),
    }
}

/// Whether this learner has turned the game layer off: the account's
/// preferences on the server, the profile's in the local app.
pub(super) fn game_off(state: &AppState, who: &Learner) -> Result<bool, ApiError> {
    Ok(learner_prefs(state, who)?.game_off())
}

/// Whether the active theme has the game layer (`game` in its
/// `theme.toml`). The page turns the game layer off when either the theme
/// or the learner does; the avatars' unlocks follow both ([`avatars_game`]).
pub(super) fn theme_game(state: &AppState) -> bool {
    ThemeStore::new(&state.data_dir).active().game
}

/// Whether the avatars' unlocks show for this learner (the locked ones,
/// their rules and `new_avatars`): the active theme has the game layer and
/// `prefs` don't turn it off, as the page works it out. XP and levels still
/// follow only the learner's own switch ([`game_off`]).
pub(super) fn avatars_game(state: &AppState, prefs: &Prefs) -> bool {
    !prefs.game_off() && theme_game(state)
}

/// Removes XP and levels from a progress summary, and the locked avatars
/// and every unlock rule ([`avatars::hide_locked`]).
pub(super) fn hide_game(summary: &mut Value) {
    avatars::hide_locked(&mut summary["avatars"]);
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

/// Refuses `chosen` as the learner's avatar (a 422 saying how to unlock
/// it) when it isn't one or is locked for them: their progress over the
/// courses they can see, as `/api/progress` shows it. Their current choice
/// may always be saved again.
fn avatar_check(
    state: &AppState,
    headers: &HeaderMap,
    who: &Learner,
    chosen: &str,
) -> Result<(), ApiError> {
    let stored = learner_prefs(state, who)?.avatar;
    if stored.as_deref() == Some(chosen) {
        return Ok(());
    }
    let events = state.store.events_for(&who.id).map_err(internal)?;
    let standing = with_visible_modules(state, headers, |modules| {
        avatars::Standing::of(&events, modules)
    })?;
    match avatars::choice_problem(chosen, &standing, stored.as_deref()) {
        Some(why) => Err(error(StatusCode::UNPROCESSABLE_ENTITY, why)),
        None => Ok(()),
    }
}

/// Merges a save into the learner's preferences, key by key: a key left
/// out keeps its stored value (an older page's save never drops the
/// practice OS), and keys this app doesn't know are kept for one that
/// does. Answers with what they now are. A value of the wrong type, out of
/// range or unknown (a practice OS), an avatar that isn't one or is still
/// locked ([`avatar_check`]), or preferences over the size cap, are a 422.
async fn put_prefs(
    State(state): State<AppState>,
    headers: HeaderMap,
    ApiJson(body): ApiJson<Value>,
) -> Result<Response, ApiError> {
    let who = learner(&state, &headers)?;
    check(&body).map_err(|e| error(StatusCode::UNPROCESSABLE_ENTITY, e.0))?;
    if let Some(chosen) = body.get("avatar").and_then(Value::as_str) {
        // The history read and the course copy, off the async workers.
        let (state, headers, who, chosen) = (
            state.clone(),
            headers.clone(),
            who.clone(),
            chosen.to_string(),
        );
        blocking(move || avatar_check(&state, &headers, &who, &chosen)).await?;
    }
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
