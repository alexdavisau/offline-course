//! Sign-in for the server role (design §3.11): `POST /api/login`,
//! `POST /api/logout`, `GET /api/me`, the session cookie and the layer
//! that keeps every learner route behind a session. Also the invite and
//! reset links (public, secret in the body). The admin's user management
//! is in `users`.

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

use super::api::{internal, join_error};
use super::client_ip::{client_ip, is_trusted, Peer};
use super::{error, resolve_learner, ApiError, ApiJson, AppState};
use crate::accounts::devices::MAX_APP_DEVICE_NAME_CHARS;
use crate::accounts::invite::InviteError;
use crate::accounts::session::{APP_COOKIE_MAX_AGE_SECS, SESSION_TTL_SECS};
use crate::accounts::{User, MAX_USERNAME_CHARS};
use crate::server::{CookieSecure, PublicOrigin, Scheme, ServerConfig, ServerState, VERIFY_WAIT};

pub const SESSION_COOKIE: &str = "trainer_session";
/// The same words whether the user exists or not.
pub const WRONG_LOGIN: &str = "Wrong username or password";

/// `/api/me` in both roles; sign-in, sign-out and the invite links only
/// on the server. None of these needs a session.
pub fn routes(server: bool) -> Router<AppState> {
    let r = Router::new().route("/api/me", get(me));
    if server {
        r.route("/api/login", post(login))
            .route("/api/logout", post(logout))
            .route("/api/invite/lookup", post(invite_lookup))
            .route("/api/invite/redeem", post(invite_redeem))
    } else {
        r
    }
}

/// The value of the `trainer_session` cookie, from any `Cookie` header.
pub fn session_cookie(headers: &HeaderMap) -> Option<String> {
    cookie_value(headers, SESSION_COOKIE)
}

/// The non-empty value of the cookie `wanted`, from any `Cookie` header.
pub fn cookie_value(headers: &HeaderMap, wanted: &str) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .find_map(|pair| {
            let (name, value) = pair.trim().split_once('=')?;
            (name == wanted && !value.is_empty()).then(|| value.to_string())
        })
}

tokio::task_local! {
    /// The user `require_session` resolved for the request being served,
    /// so the handler sees the same user without a second lookup.
    static SESSION_USER: User;
}

/// The signed-in user in the server role; `None` without a live session
/// (and always in the local role, which has no accounts). Behind the
/// session layer this is the user the layer resolved; elsewhere it reads
/// the cookie.
pub fn current_user(state: &AppState, headers: &HeaderMap) -> anyhow::Result<Option<User>> {
    if !state.is_server() {
        return Ok(None);
    }
    if let Ok(user) = SESSION_USER.try_with(User::clone) {
        return Ok(Some(user));
    }
    let (Some(server), Some(secret)) = (server_state(state), session_cookie(headers)) else {
        return Ok(None);
    };
    server.sessions.resolve(&secret)
}

pub(super) fn server_state(state: &AppState) -> Option<&Arc<ServerState>> {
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
    /// The phone app names its device to get a lasting sign-in (PWA
    /// design section 3.4). Absent or `null`: a browser sign-in.
    #[serde(default)]
    device_name: Option<String>,
}

/// A phone app's device name, trimmed: 1 to 60 characters, no control
/// characters, or 422.
fn app_device_name(raw: &str) -> Result<String, ApiError> {
    let name = raw.trim();
    let n = name.chars().count();
    if !(1..=MAX_APP_DEVICE_NAME_CHARS).contains(&n) || name.chars().any(char::is_control) {
        return Err(error(
            StatusCode::UNPROCESSABLE_ENTITY,
            format!("A device name is 1 to {MAX_APP_DEVICE_NAME_CHARS} characters"),
        ));
    }
    Ok(name.to_string())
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
/// 422 for a bad `device_name`, 429 while the username or the client IP is
/// locked out, or 503 when the password checks are all busy.
///
/// With `device_name` it is the phone app's sign-in: an app device and a
/// session linked to it that never expires, in a 400-day cookie that
/// `/api/me` sends again before it runs out. Without, the 30-day browser
/// session, as ever.
///
/// The attempt is reserved against both keys before the password is
/// checked, so parallel guesses can't all slip past the limit; a success
/// hands the reservation back.
async fn login(
    State(state): State<AppState>,
    peer: Peer,
    headers: HeaderMap,
    ApiJson(creds): ApiJson<Credentials>,
) -> Result<Response, ApiError> {
    let server = server_or_500(&state)?;
    let device_name = creds
        .device_name
        .as_deref()
        .map(app_device_name)
        .transpose()?;
    let cfg = &server.config;
    let client = client_ip(peer.0, &headers, &cfg.trusted_proxies);
    let typed = truncated(&creds.username).to_string();
    let user_key = format!("user:{}", typed.to_lowercase());
    let ip_key = format!("ip:{}", ip_bucket(client));
    let now = server.clock.now();
    if let Err(wait) = server.limiter.reserve(&[&user_key, &ip_key], now) {
        return Ok(too_many(wait));
    }
    let refund = || {
        server.limiter.refund(&user_key);
        server.limiter.refund(&ip_key);
    };

    let Some(slot) = server.verify_gate.enter(VERIFY_WAIT).await else {
        refund();
        return Ok(busy());
    };
    let verifier = server.clone();
    let verified = tokio::task::spawn_blocking(move || {
        let _slot = slot;
        verifier
            .accounts
            .verify_password_hash(&creds.username, &creds.password)
    })
    .await;
    let user = match verified {
        Ok(Ok(user)) => user,
        Ok(Err(e)) => {
            refund();
            return Err(internal(e));
        }
        Err(e) => {
            refund();
            return Err(join_error(e));
        }
    };

    // The session is issued only while the verified hash is still the
    // user's password: a reset that commits during the check wins.
    let session = match (&user, &device_name) {
        (Some((user, hash)), None) => server.sessions.create_if_password(&user.id, hash),
        (Some((user, hash)), Some(name)) => {
            server.sessions.create_app_if_password(&user.id, hash, name)
        }
        (None, _) => Ok(None),
    }
    .map_err(|e| {
        refund();
        internal(e)
    })?;
    let Some((secret, session)) = session else {
        // Already counted by the reservation.
        (server.log)(format!(
            "failed login: username {typed:?} client {client} peer {}",
            peer.0
        ));
        return Err(error(StatusCode::UNAUTHORIZED, WRONG_LOGIN));
    };
    server.limiter.clear(&user_key);
    server.limiter.refund(&ip_key);
    let max_age = match (&session.device_id, &device_name) {
        (Some(device), Some(name)) => {
            (server.log)(format!(
                "signed in app device {device} ({name:?}) for {typed:?}"
            ));
            APP_COOKIE_MAX_AGE_SECS
        }
        _ => SESSION_TTL_SECS,
    };
    let secure = cookie_secure(cfg, &headers, peer.0);
    Ok((
        StatusCode::NO_CONTENT,
        [(header::SET_COOKIE, cookie(&secret, max_age, secure))],
    )
        .into_response())
}

/// The rate-limit bucket for a client: an IPv4 address as is, an IPv6
/// address by its /64 (one household or host usually holds a whole /64).
pub fn ip_bucket(ip: IpAddr) -> String {
    match ip.to_canonical() {
        IpAddr::V4(v4) => v4.to_string(),
        IpAddr::V6(v6) => {
            let net = u128::from(v6) & (u128::MAX << 64);
            format!("{}/64", std::net::Ipv6Addr::from(net))
        }
    }
}

/// 503 with `Retry-After: 1`: every password check is busy.
fn busy() -> Response {
    (
        StatusCode::SERVICE_UNAVAILABLE,
        [(header::RETRY_AFTER, "1")],
        Json(json!({ "error": "The server is busy. Try again in a moment." })),
    )
        .into_response()
}

pub(super) fn too_many(wait: Duration) -> Response {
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

/// Ends this browser's session, if any, and clears the cookie. Signing
/// out the phone app also revokes its device.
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

/// Who this is. Server: the signed-in user (with `event` while they are a
/// member of a live event), or 401; the phone app's cookie is sent again
/// here once it has under 200 days left. Local: the one
/// learner, who may do everything (`display_name` is `null` before the
/// first run).
async fn me(State(state): State<AppState>, peer: Peer, headers: HeaderMap) -> ApiResult {
    if state.is_server() {
        let user = current_user(&state, &headers)
            .map_err(internal)?
            .ok_or_else(sign_in_first)?;
        let renewed = match (server_state(&state), session_cookie(&headers)) {
            (Some(server), Some(secret)) => {
                let due = server
                    .sessions
                    .renew_app_cookie(&secret)
                    .map_err(internal)?;
                let secure = cookie_secure(&server.config, &headers, peer.0);
                due.then(|| cookie(&secret, APP_COOKIE_MAX_AGE_SECS, secure))
            }
            _ => None,
        };
        let mut body = json!({
            "role": "server",
            "id": user.id,
            "username": user.username,
            "display_name": user.display_name,
            "roles": user.roles,
        });
        // A member of a live event: `{id, title, team?}` (Plan 2d).
        if let Some(event) = server_state(&state)
            .map(|server| super::event::me_event(server, &user.id))
            .transpose()?
            .flatten()
        {
            body["event"] = event;
        }
        let mut res = Json(body).into_response();
        if let Some(c) = renewed {
            res.headers_mut().insert(header::SET_COOKIE, c);
        }
        return Ok(res);
    }
    let learner = resolve_learner(&state, &headers).map_err(internal)?;
    // The OS this app runs on (design section 3.5): the "doing it on"
    // control names it. The server runs nobody's practice, so names none.
    Ok(Json(json!({
        "role": "local",
        "roles": ["learner", "admin"],
        "display_name": learner.map(|l| l.name),
        "os": crate::platform::os_family(),
    }))
    .into_response())
}

pub(super) fn sign_in_first() -> ApiError {
    error(StatusCode::UNAUTHORIZED, "Sign in first")
}

/// The server role's learner routes: 401 without a live session. The
/// signed-in user rides along in the request's extensions and, for
/// `resolve_learner`, in a task-local for the rest of the request.
pub(super) async fn require_session(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    match current_user(&state, req.headers()) {
        Ok(Some(user)) => run_as(user, req, next).await,
        Ok(None) => sign_in_first().into_response(),
        Err(e) => internal(e).into_response(),
    }
}

/// Serves `req` as `user`: in its extensions and, for `current_user`, in
/// the task-local, so the handler never looks the session up again.
pub(super) async fn run_as(user: User, mut req: Request, next: Next) -> Response {
    req.extensions_mut().insert(user.clone());
    SESSION_USER.scope(user, next.run(req)).await
}

// ---------- invite and reset links (public) ----------
//
// The secret is in the link's fragment (`#/invite/<secret>`), which never
// reaches a server, and in these request bodies, which no access log or
// edge log records. It is never in a path or a query string.

/// The one answer for an unknown, used, expired or revoked link.
pub const LINK_GONE: &str =
    "This link has expired or has already been used. Ask your admin for a new one.";

#[derive(Deserialize)]
struct SecretBody {
    secret: String,
}

#[derive(Deserialize)]
struct RedeemBody {
    secret: String,
    password: String,
}

pub(super) fn invite_error(e: InviteError) -> ApiError {
    match e {
        InviteError::Gone => error(StatusCode::GONE, LINK_GONE),
        InviteError::WeakPassword(msg) => error(StatusCode::BAD_REQUEST, msg),
        InviteError::NoSuchUser => error(StatusCode::NOT_FOUND, "No such user"),
        InviteError::Db(e) => internal(e),
    }
}

/// `{username, purpose}` for a live link, or 410.
async fn invite_lookup(
    State(state): State<AppState>,
    ApiJson(body): ApiJson<SecretBody>,
) -> ApiResult {
    let server = server_or_500(&state)?;
    let invite = server.invites.lookup(&body.secret).map_err(invite_error)?;
    Ok(Json(json!({
        "username": invite.user.username,
        "purpose": invite.purpose.as_str(),
    }))
    .into_response())
}

/// Sets the password and signs the user in: 204 with a fresh session
/// cookie, 400 with the policy's reason, 410 for a dead link, or 503 when
/// every password hash is busy. All of the user's other sessions end.
async fn invite_redeem(
    State(state): State<AppState>,
    peer: Peer,
    headers: HeaderMap,
    ApiJson(body): ApiJson<RedeemBody>,
) -> ApiResult {
    let server = server_or_500(&state)?;
    // A dead link never costs an Argon2 hash.
    server.invites.lookup(&body.secret).map_err(invite_error)?;
    let Some(slot) = server.verify_gate.enter(VERIFY_WAIT).await else {
        return Ok(busy());
    };
    let redeemer = server.clone();
    let (_, session) = tokio::task::spawn_blocking(move || {
        let _slot = slot;
        redeemer.invites.redeem(&body.secret, &body.password)
    })
    .await
    .map_err(join_error)?
    .map_err(invite_error)?;
    let secure = cookie_secure(&server.config, &headers, peer.0);
    Ok((
        StatusCode::NO_CONTENT,
        [(
            header::SET_COOKIE,
            cookie(&session, SESSION_TTL_SECS, secure),
        )],
    )
        .into_response())
}

/// The link an admin hands on: `{origin}/#/invite/<secret>`. `{origin}` is
/// the admin's own request Origin when it is a configured public origin
/// (so a link made over the tunnel uses the tunnel, and one made on the
/// LAN uses the LAN), otherwise the first https public origin, otherwise
/// the first public origin.
pub fn invite_url(cfg: &ServerConfig, origin: Option<&str>, secret: &str) -> String {
    let origins = &cfg.public_origins;
    let base = origin
        .and_then(|o| origins.iter().find(|p| p.origin() == o))
        .or_else(|| preferred_origin(origins))
        .map(|p| p.origin())
        .unwrap_or_default();
    format!("{base}/#/invite/{secret}")
}

/// The first https public origin, else the first.
fn preferred_origin(origins: &[PublicOrigin]) -> Option<&PublicOrigin> {
    origins
        .iter()
        .find(|p| p.scheme == Scheme::Https)
        .or_else(|| origins.first())
}

/// The origin an event's printed cards carry (P14): [`preferred_origin`],
/// not the browser's own, so cards printed from the LAN still open over
/// the tunnel. Empty when no public origin is set; the cards page then
/// uses its own origin and says so.
pub fn card_origin(cfg: &ServerConfig) -> String {
    preferred_origin(&cfg.public_origins)
        .map(|p| p.origin())
        .unwrap_or_default()
}
