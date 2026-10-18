//! Sign-in for the server role (design §3.11): `POST /api/login`,
//! `POST /api/logout`, `GET /api/me`, the session cookie and the layer
//! that keeps every learner route behind a session. Also the invite and
//! reset links (public, secret in the body) and the admin's user
//! management, which `roles` mounts behind the admin role.

use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::{Path, Request, State};
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post, MethodRouter};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};

use super::api::internal;
use super::client_ip::{client_ip, is_trusted, Peer};
use super::{error, resolve_learner, ApiError, AppState};
use crate::accounts::invite::{InviteError, InvitePurpose};
use crate::accounts::session::SESSION_TTL_SECS;
use crate::accounts::{AccountError, User, UserChange, UserRole, MAX_USERNAME_CHARS};
use crate::server::{CookieSecure, Scheme, ServerConfig, ServerState, VERIFY_WAIT};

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
/// 429 while the username or the client IP is locked out, or 503 when the
/// password checks are all busy.
///
/// The attempt is reserved against both keys before the password is
/// checked, so parallel guesses can't all slip past the limit; a success
/// hands the reservation back.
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
            .verify_password(&creds.username, &creds.password)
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
            return Err(internal(e));
        }
    };

    let Some(user) = user else {
        // Already counted by the reservation.
        (server.log)(format!(
            "failed login: username {typed:?} client {client} peer {}",
            peer.0
        ));
        return Err(error(StatusCode::UNAUTHORIZED, WRONG_LOGIN));
    };
    server.limiter.clear(&user_key);
    server.limiter.refund(&ip_key);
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

fn invite_error(e: InviteError) -> ApiError {
    match e {
        InviteError::Gone => error(StatusCode::GONE, LINK_GONE),
        InviteError::WeakPassword(msg) => error(StatusCode::BAD_REQUEST, msg),
        InviteError::NoSuchUser => error(StatusCode::NOT_FOUND, "No such user"),
        InviteError::Db(e) => internal(e),
    }
}

/// `{username, purpose}` for a live link, or 410.
async fn invite_lookup(State(state): State<AppState>, Json(body): Json<SecretBody>) -> ApiResult {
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
    Json(body): Json<RedeemBody>,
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
    .map_err(internal)?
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
        .or_else(|| origins.iter().find(|p| p.scheme == Scheme::Https))
        .or_else(|| origins.first())
        .map(|p| p.origin())
        .unwrap_or_default();
    format!("{base}/#/invite/{secret}")
}

// ---------- user management (admin) ----------

/// The admin's user routes, for `roles::admin_handlers`.
pub(super) fn admin_user_handlers() -> Vec<(Method, &'static str, MethodRouter<AppState>)> {
    vec![
        (Method::GET, "/api/admin/users", get(list_users)),
        (Method::POST, "/api/admin/users", post(create_user)),
        (
            Method::POST,
            "/api/admin/users/{id}/invite",
            post(issue_invite),
        ),
        (
            Method::POST,
            "/api/admin/users/{id}/reset",
            post(issue_reset),
        ),
        (Method::PATCH, "/api/admin/users/{id}", patch(update_user)),
    ]
}

/// The longest display name, in characters (the local app's name field).
const MAX_DISPLAY_NAME_CHARS: usize = 80;

/// The server state, or 404 in the local app, which has no accounts.
fn accounts_of(state: &AppState) -> Result<Arc<ServerState>, ApiError> {
    server_state(state).cloned().ok_or_else(|| {
        error(
            StatusCode::NOT_FOUND,
            "There are no accounts in the local app",
        )
    })
}

/// The signed-in admin; `require_role` has already checked the role.
fn acting_admin(state: &AppState, headers: &HeaderMap) -> Result<User, ApiError> {
    current_user(state, headers)
        .map_err(internal)?
        .ok_or_else(sign_in_first)
}

fn account_error(e: AccountError) -> ApiError {
    match e {
        AccountError::UsernameTaken => {
            error(StatusCode::CONFLICT, "That username is already taken")
        }
        AccountError::InvalidUsername => error(
            StatusCode::BAD_REQUEST,
            format!(
                "A username is 1 to {MAX_USERNAME_CHARS} characters, with no spaces at either end"
            ),
        ),
        AccountError::WeakPassword(msg) => error(StatusCode::BAD_REQUEST, msg),
        AccountError::NotFound => error(StatusCode::NOT_FOUND, "No such user"),
        AccountError::LastAdmin => error(
            StatusCode::CONFLICT,
            "You are the last admin. Make someone else an admin first.",
        ),
        e @ AccountError::Db(_) => internal(e),
    }
}

/// A user as the admin pages see it: the account plus whether a password
/// has been chosen. No hash, ever.
fn user_json(server: &ServerState, user: &User) -> Result<Value, ApiError> {
    let mut v = serde_json::to_value(user).map_err(internal)?;
    let set = server
        .accounts
        .has_password(&user.id)
        .map_err(account_error)?;
    v["password_set"] = json!(set);
    Ok(v)
}

fn display_name(raw: &str) -> Result<String, ApiError> {
    let name = raw.trim();
    let n = name.chars().count();
    if !(1..=MAX_DISPLAY_NAME_CHARS).contains(&n) || name.chars().any(char::is_control) {
        return Err(error(
            StatusCode::BAD_REQUEST,
            format!("A display name is 1 to {MAX_DISPLAY_NAME_CHARS} characters"),
        ));
    }
    Ok(name.to_string())
}

fn parse_roles(raw: &[String]) -> Result<Vec<UserRole>, ApiError> {
    if raw.is_empty() {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "Give the user at least one role",
        ));
    }
    raw.iter()
        .map(|r| {
            UserRole::parse(r)
                .ok_or_else(|| error(StatusCode::BAD_REQUEST, format!("There is no role {r:?}")))
        })
        .collect()
}

fn request_origin(headers: &HeaderMap) -> Option<&str> {
    headers.get(header::ORIGIN).and_then(|v| v.to_str().ok())
}

/// Every user, oldest first.
async fn list_users(State(state): State<AppState>) -> ApiResult {
    let server = accounts_of(&state)?;
    let users = server.accounts.list().map_err(account_error)?;
    let list = users
        .iter()
        .map(|u| user_json(&server, u))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Json(list).into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewUser {
    username: String,
    display_name: Option<String>,
    roles: Option<Vec<String>>,
}

/// Creates a user with no password, who can't sign in until they use the
/// invite link returned with them: 201 `{user, invite_url}`. There is no
/// other way to make a user on the server.
async fn create_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<NewUser>,
) -> ApiResult {
    let server = accounts_of(&state)?;
    let admin = acting_admin(&state, &headers)?;
    let name = display_name(body.display_name.as_deref().unwrap_or(&body.username))?;
    let roles = match &body.roles {
        Some(r) => parse_roles(r)?,
        None => vec![UserRole::Learner],
    };
    let user = server
        .accounts
        .create_user(&body.username, &name, None, &roles)
        .map_err(account_error)?;
    let secret = server
        .invites
        .issue(&user.id, InvitePurpose::Invite, &admin.id)
        .map_err(invite_error)?;
    Ok((
        StatusCode::CREATED,
        Json(json!({
            "user": user_json(&server, &user)?,
            "invite_url": invite_url(&server.config, request_origin(&headers), &secret),
        })),
    )
        .into_response())
}

async fn issue_invite(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> ApiResult {
    issue_link(&state, &headers, &id, InvitePurpose::Invite)
}

async fn issue_reset(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> ApiResult {
    issue_link(&state, &headers, &id, InvitePurpose::Reset)
}

/// `{url}`: a fresh link; the user's previous unused link of this kind
/// stops working.
fn issue_link(
    state: &AppState,
    headers: &HeaderMap,
    user_id: &str,
    purpose: InvitePurpose,
) -> ApiResult {
    let server = accounts_of(state)?;
    let admin = acting_admin(state, headers)?;
    let secret = server
        .invites
        .issue(user_id, purpose, &admin.id)
        .map_err(invite_error)?;
    Ok(Json(json!({
        "url": invite_url(&server.config, request_origin(headers), &secret),
    }))
    .into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct UserPatch {
    display_name: Option<String>,
    roles: Option<Vec<String>>,
    disabled: Option<bool>,
}

/// Changes a user's display name, roles or disabled flag and returns them.
/// 409 when it would leave no enabled admin (an admin can't demote or
/// disable themselves as the last one). Disabling ends their sessions.
async fn update_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<UserPatch>,
) -> ApiResult {
    let server = accounts_of(&state)?;
    let change = UserChange {
        display_name: body.display_name.as_deref().map(display_name).transpose()?,
        roles: body.roles.as_deref().map(parse_roles).transpose()?,
        disabled: body.disabled,
    };
    let user = server
        .accounts
        .update(&id, &change)
        .map_err(account_error)?;
    Ok(Json(user_json(&server, &user)?).into_response())
}
