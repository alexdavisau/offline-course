//! Sign-in for the server role (design §3.11): `POST /api/login`,
//! `POST /api/logout`, `GET /api/me`, the session cookie and the layer
//! that keeps every learner route behind a session.

use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::{Request, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;

use super::api::internal;
use super::client_ip::{client_ip, is_trusted, Peer};
use super::{error, resolve_learner, ApiError, AppState};
use crate::accounts::session::SESSION_TTL_SECS;
use crate::accounts::{User, MAX_USERNAME_CHARS};
use crate::server::{CookieSecure, Scheme, ServerConfig, ServerState};

pub const SESSION_COOKIE: &str = "trainer_session";
/// The same words whether the user exists or not.
pub const WRONG_LOGIN: &str = "Wrong username or password";

/// `/api/me` in both roles; sign-in and sign-out only on the server.
pub fn routes(server: bool) -> Router<AppState> {
    let r = Router::new().route("/api/me", get(me));
    if server {
        r.route("/api/login", post(login))
            .route("/api/logout", post(logout))
    } else {
        r
    }
}

/// The value of the `trainer_session` cookie, from any `Cookie` header.
pub fn session_cookie(headers: &HeaderMap) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .find_map(|pair| {
            let (name, value) = pair.trim().split_once('=')?;
            (name == SESSION_COOKIE && !value.is_empty()).then(|| value.to_string())
        })
}

/// The signed-in user in the server role; `None` without a live session
/// (and always in the local role, which has no accounts).
pub fn current_user(state: &AppState, headers: &HeaderMap) -> anyhow::Result<Option<User>> {
    let (Some(server), Some(secret)) = (server_state(state), session_cookie(headers)) else {
        return Ok(None);
    };
    server.sessions.resolve(&secret)
}

fn server_state(state: &AppState) -> Option<&Arc<ServerState>> {
    state.server.as_ref().filter(|_| state.is_server())
}

/// Whether this request's session cookie gets `Secure`. `Auto`: yes when
/// the request came over https, judged by its Origin (or, without one, its
/// Host) matching an https public origin, or by `X-Forwarded-Proto: https`
/// from a trusted proxy. The LAN's plain-http address never gets it, or a
/// phone there could not keep the cookie.
pub fn cookie_secure(cfg: &ServerConfig, headers: &HeaderMap, peer: IpAddr) -> bool {
    match cfg.cookie_secure {
        CookieSecure::Always => return true,
        CookieSecure::Never => return false,
        CookieSecure::Auto => {}
    }
    let https = cfg
        .public_origins
        .iter()
        .filter(|o| o.scheme == Scheme::Https);
    let text = |name| headers.get(name).and_then(|v| v.to_str().ok());
    let by_name = match (text(header::ORIGIN), text(header::HOST)) {
        (Some(origin), _) => https.clone().any(|o| o.origin() == origin),
        (None, Some(host)) => https.clone().any(|o| o.host_header() == host),
        (None, None) => false,
    };
    let forwarded = is_trusted(peer, &cfg.trusted_proxies)
        && text(header::HeaderName::from_static("x-forwarded-proto"))
            .is_some_and(|p| p.trim().eq_ignore_ascii_case("https"));
    by_name || forwarded
}

fn cookie(value: &str, max_age: i64, secure: bool) -> HeaderValue {
    let secure = if secure { "; Secure" } else { "" };
    HeaderValue::from_str(&format!(
        "{SESSION_COOKIE}={value}; HttpOnly; SameSite=Strict; Path=/; Max-Age={max_age}{secure}"
    ))
    .expect("a session secret is base64url")
}

#[derive(Deserialize)]
struct Credentials {
    username: String,
    password: String,
}

fn server_or_500(state: &AppState) -> Result<Arc<ServerState>, ApiError> {
    server_state(state)
        .cloned()
        .ok_or_else(|| internal("the server role has no account store"))
}

/// The first `MAX_USERNAME_CHARS` characters of what was typed.
fn truncated(username: &str) -> &str {
    match username.char_indices().nth(MAX_USERNAME_CHARS) {
        Some((i, _)) => &username[..i],
        None => username,
    }
}

/// 204 with the session cookie, 401 for any wrong username or password,
/// or 429 while the username or the client IP is locked out.
async fn login(
    State(state): State<AppState>,
    peer: Peer,
    headers: HeaderMap,
    Json(creds): Json<Credentials>,
) -> Result<Response, ApiError> {
    let server = server_or_500(&state)?;
    let cfg = &server.config;
    let client = client_ip(peer.0, &headers, &cfg.trusted_proxies);
    let typed = truncated(&creds.username).to_string();
    let user_key = format!("user:{}", typed.to_lowercase());
    let ip_key = format!("ip:{client}");
    let now = server.clock.now();
    let locked = [&user_key, &ip_key]
        .into_iter()
        .filter_map(|k| server.limiter.check(k, now).err())
        .max();
    if let Some(wait) = locked {
        return Ok(too_many(wait));
    }

    let verifier = server.clone();
    let user = tokio::task::spawn_blocking(move || {
        verifier
            .accounts
            .verify_password(&creds.username, &creds.password)
    })
    .await
    .map_err(internal)?
    .map_err(internal)?;

    let Some(user) = user else {
        server.limiter.record_failure(&user_key, now);
        server.limiter.record_failure(&ip_key, now);
        (server.log)(format!(
            "failed login: username {typed:?} client {client} peer {}",
            peer.0
        ));
        return Err(error(StatusCode::UNAUTHORIZED, WRONG_LOGIN));
    };
    server.limiter.clear(&user_key);
    let (secret, _) = server.sessions.create(&user.id).map_err(internal)?;
    let secure = cookie_secure(cfg, &headers, peer.0);
    Ok((
        StatusCode::NO_CONTENT,
        [(
            header::SET_COOKIE,
            cookie(&secret, SESSION_TTL_SECS, secure),
        )],
    )
        .into_response())
}

fn too_many(wait: Duration) -> Response {
    // Whole seconds, rounded up, never 0.
    let secs = wait.as_secs() + u64::from(wait.subsec_nanos() > 0);
    let secs = secs.max(1);
    (
        StatusCode::TOO_MANY_REQUESTS,
        [(header::RETRY_AFTER, secs.to_string())],
        Json(json!({ "error": format!("Too many attempts. Try again in {secs} seconds.") })),
    )
        .into_response()
}

/// Ends this browser's session, if any, and clears the cookie.
async fn logout(State(state): State<AppState>, peer: Peer, headers: HeaderMap) -> ApiResult {
    let server = server_or_500(&state)?;
    if let Some(secret) = session_cookie(&headers) {
        server.sessions.delete(&secret).map_err(internal)?;
    }
    let secure = cookie_secure(&server.config, &headers, peer.0);
    Ok((
        StatusCode::NO_CONTENT,
        [(header::SET_COOKIE, cookie("", 0, secure))],
    )
        .into_response())
}

type ApiResult = Result<Response, ApiError>;

/// Who this is. Server: the signed-in user, or 401. Local: the one
/// learner, who may do everything (`display_name` is `null` before the
/// first run).
async fn me(State(state): State<AppState>, headers: HeaderMap) -> ApiResult {
    if state.is_server() {
        let user = current_user(&state, &headers)
            .map_err(internal)?
            .ok_or_else(sign_in_first)?;
        return Ok(Json(json!({
            "role": "server",
            "id": user.id,
            "username": user.username,
            "display_name": user.display_name,
            "roles": user.roles,
        }))
        .into_response());
    }
    let learner = resolve_learner(&state, &headers).map_err(internal)?;
    Ok(Json(json!({
        "role": "local",
        "roles": ["learner", "admin"],
        "display_name": learner.map(|l| l.name),
    }))
    .into_response())
}

fn sign_in_first() -> ApiError {
    error(StatusCode::UNAUTHORIZED, "Sign in first")
}

/// The server role's learner routes: 401 without a live session. The
/// signed-in user rides along in the request's extensions.
pub(super) async fn require_session(
    State(state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Response {
    match current_user(&state, req.headers()) {
        Ok(Some(user)) => {
            req.extensions_mut().insert(user);
            next.run(req).await
        }
        Ok(None) => sign_in_first().into_response(),
        Err(e) => internal(e).into_response(),
    }
}
