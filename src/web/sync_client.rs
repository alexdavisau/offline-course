//! The local app's profiles and its sync controls (design §3.11), local
//! role only.
//!
//! Profiles: one learner each, chosen by the `trainer_profile` cookie.
//! Only a paired profile syncs. The sync controls are browser routes under
//! `/api/sync-client/*`, behind the same Host/Origin guard as every other
//! local route; `/api/sync/*` is the server's device API and is never
//! mounted here. No route returns the device token.

use std::sync::Arc;

use axum::extract::{Path, Request, State};
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};

use super::api::{internal, learner};
use super::{error, ApiError, ApiJson, AppState};
use crate::accounts::devices::MAX_DEVICE_NAME_CHARS;
use crate::sync::client::{DownloadError, SyncClient, SyncError};

/// The cookie naming the profile this browser uses.
pub const PROFILE_COOKIE: &str = "trainer_profile";

type ApiResult = Result<Response, ApiError>;

/// Mounted with the learner routes in the local role.
pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/profiles", get(list_profiles))
        .route("/api/profiles/{id}/use", post(use_profile))
        .route("/api/sync-client/status", get(status))
        .route("/api/sync-client/now", post(sync_now))
        .route("/api/sync-client/pair", post(pair))
        .route("/api/sync-client/unpair", post(unpair))
        .route("/api/sync-client/download/{id}/{version}", post(download))
}

/// `Set-Cookie` choosing profile `id` for this browser.
pub(super) fn profile_cookie(id: &str) -> Result<HeaderValue, ApiError> {
    HeaderValue::from_str(&format!(
        "{PROFILE_COOKIE}={id}; HttpOnly; SameSite=Strict; Path=/"
    ))
    .map_err(internal)
}

fn client(state: &AppState) -> Result<&Arc<SyncClient>, ApiError> {
    state
        .sync
        .as_ref()
        .ok_or_else(|| internal("the local app has no sync client"))
}

/// Every profile, which one this browser uses, and which are paired.
async fn list_profiles(State(state): State<AppState>, headers: HeaderMap) -> ApiResult {
    let current = super::resolve_learner(&state, &headers)
        .map_err(internal)?
        .map(|l| l.id);
    let sync = client(&state)?.sync_store();
    let mut out = Vec::new();
    for l in state.store.learners().map_err(internal)? {
        let paired = sync.state(&l.id).map_err(internal)?.is_some();
        out.push(json!({
            "id": l.id,
            "name": l.name,
            "current": current.as_deref() == Some(l.id.as_str()),
            "paired": paired,
        }));
    }
    Ok(Json(out).into_response())
}

/// Switches this browser to profile `id`: 404 for no such profile.
async fn use_profile(State(state): State<AppState>, Path(id): Path<String>) -> ApiResult {
    let chosen = state
        .store
        .learners()
        .map_err(internal)?
        .into_iter()
        .find(|l| l.id == id)
        .ok_or_else(|| error(StatusCode::NOT_FOUND, "No such profile"))?;
    let mut res = Json(chosen).into_response();
    res.headers_mut()
        .insert(header::SET_COOKIE, profile_cookie(&id)?);
    Ok(res)
}

/// `{state: "unpaired"|"online"|"offline"|"error", server_url, user,
/// last_ok_at, queued, error}` for this browser's profile.
async fn status(State(state): State<AppState>, headers: HeaderMap) -> ApiResult {
    let who = learner(&state, &headers)?;
    let status = client(&state)?.status(&who.id).await.map_err(sync_error)?;
    Ok(Json(status).into_response())
}

/// A browser-facing answer for a sync failure. The server's 401 never
/// reaches the page as a 401, which would read as "no learner".
fn sync_error(e: SyncError) -> ApiError {
    let status = match &e {
        SyncError::NotPaired | SyncError::AlreadyPaired => StatusCode::CONFLICT,
        SyncError::BadUrl(_) | SyncError::Clock => StatusCode::UNPROCESSABLE_ENTITY,
        SyncError::Offline(_) | SyncError::TooLarge | SyncError::Stalled(_) => {
            StatusCode::BAD_GATEWAY
        }
        SyncError::Cancelled => StatusCode::CONFLICT,
        SyncError::Refused(s, _) => match *s {
            StatusCode::TOO_MANY_REQUESTS | StatusCode::CONFLICT => *s,
            _ => StatusCode::UNPROCESSABLE_ENTITY,
        },
        SyncError::Local(_) => StatusCode::INTERNAL_SERVER_ERROR,
    };
    error(status, e.to_string())
}

/// "Sync now": syncs this browser's profile and answers its status (an
/// unreachable server or a refusal shows there). 409 when not paired.
async fn sync_now(State(state): State<AppState>, headers: HeaderMap) -> ApiResult {
    let who = learner(&state, &headers)?;
    let client = client(&state)?;
    match client.sync_once(&who.id).await {
        Err(e @ SyncError::NotPaired) => return Err(sync_error(e)),
        Err(SyncError::Local(e)) => return Err(internal(format!("{e:#}"))),
        // Unpaired meanwhile: answer the status once the unpairing is done.
        Err(SyncError::Cancelled) => client.settled().await,
        _ => {}
    }
    Ok(Json(client.status(&who.id).await.map_err(sync_error)?).into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PairBody {
    server_url: String,
    key: String,
    /// What the account's device list shows; defaults from the profile name.
    #[serde(default)]
    device_name: Option<String>,
}

/// Pairs this browser's profile with the account the key belongs to, then
/// syncs once and answers the status. A plain `http://` address off this
/// computer is refused with its reason (sync is HTTPS only).
async fn pair(
    State(state): State<AppState>,
    headers: HeaderMap,
    ApiJson(body): ApiJson<PairBody>,
) -> ApiResult {
    let who = learner(&state, &headers)?;
    let client = client(&state)?;
    let name = body
        .device_name
        .map(|n| n.trim().to_string())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| format!("{}'s computer", who.name));
    let name: String = name.chars().take(MAX_DEVICE_NAME_CHARS).collect();
    let info = client
        .pair(&body.server_url, &body.key, &who, &name)
        .await
        .map_err(sync_error)?;
    // The first sync's outcome shows in the status; pairing stands either way.
    let _ = client.sync_once(&who.id).await;
    let mut status = client.status(&who.id).await.map_err(sync_error)?;
    status["paired_user"] = json!(info.user.display_name);
    Ok(Json(status).into_response())
}

/// Unpairs this browser's profile, keeping its progress and files.
async fn unpair(State(state): State<AppState>, headers: HeaderMap) -> ApiResult {
    let who = learner(&state, &headers)?;
    let client = client(&state)?;
    let told = client.unpair(&who.id).await.map_err(sync_error)?;
    let mut status: Value = client.status(&who.id).await.map_err(sync_error)?;
    status["server_told"] = json!(told);
    Ok(Json(status).into_response())
}

/// Downloads a module version from this profile's server and installs it
/// (design §3.4): `{id, version}`. 409 when not paired or not offered here
/// (already installed, or the modules folder has it), 422 with
/// `diagnostics` for a module that fails its checks (nothing is
/// installed), 502 while the server can't be reached.
async fn download(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, version)): Path<(String, String)>,
) -> ApiResult {
    let who = learner(&state, &headers)?;
    match client(&state)?.download(&who.id, &id, &version).await {
        Ok(_) => Ok(Json(json!({"id": id, "version": version})).into_response()),
        Err(DownloadError::Sync(e)) => Err(sync_error(e)),
        Err(e @ DownloadError::NotOffered(_)) => Err(error(StatusCode::CONFLICT, e.to_string())),
        Err(DownloadError::Invalid(diags)) => {
            let message = DownloadError::Invalid(diags.clone()).to_string();
            let diagnostics: Vec<String> = diags.iter().map(|d| d.to_string()).collect();
            Ok((
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(json!({"error": message, "diagnostics": diagnostics})),
            )
                .into_response())
        }
    }
}

/// After a lesson change or a preferences save succeeds, asks the sync
/// loop for a sync ([`SyncClient::nudge`]; it waits 2 s for more).
pub(super) async fn nudge_after_change(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    let path = req.uri().path();
    // `/api/lessons/…` (checks, hints, reveals, saves, resets, dismissals)
    // and `/api/prefs`.
    let mut parts = path.split('/').skip(1);
    let area = (parts.next(), parts.next());
    let changes = !matches!(*req.method(), Method::GET | Method::HEAD)
        && matches!(area, (Some("api"), Some("lessons" | "prefs")));
    let res = next.run(req).await;
    if changes && res.status().is_success() {
        if let Some(c) = &state.sync {
            c.nudge();
        }
    }
    res
}
