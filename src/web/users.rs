//! User management for admins (design §3.11): list, create (with an
//! invite link), invite and reset links, changes to display name,
//! roles and disabled, and a person's devices (desktop pairings and phone
//! app sign-ins, PWA design section 3.4), each of which can be revoked.
//! Mounted only from `roles::admin_handlers`, behind the admin role.

use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post, MethodRouter};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};

use super::api::internal;
use super::auth::{current_user, invite_error, invite_url, server_state, sign_in_first};
use super::{error, ApiError, ApiJson, AppState};
use crate::accounts::invite::InvitePurpose;
use crate::accounts::{AccountError, User, UserChange, UserRole, MAX_USERNAME_CHARS};
use crate::server::ServerState;

type ApiResult = Result<Response, ApiError>;

/// The admin's user routes, for `roles::admin_handlers`.
pub(super) fn admin_handlers() -> Vec<(Method, &'static str, MethodRouter<AppState>)> {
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
        (
            Method::GET,
            "/api/admin/users/{id}/devices",
            get(list_user_devices),
        ),
        (
            Method::POST,
            "/api/admin/users/{id}/devices/{device}/revoke",
            post(revoke_user_device),
        ),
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
    ApiJson(body): ApiJson<NewUser>,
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
    // A new person is a new People row (Plan 2g).
    server.insights.invalidate();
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
    ApiJson(body): ApiJson<UserPatch>,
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
    // Disabled people and staff are left out of Insights by default, so
    // the next People request must see the change (Plan 2g Review Focus
    // 1), and a new name shows at once.
    server.insights.invalidate();
    Ok(Json(user_json(&server, &user)?).into_response())
}

/// The user's devices of both kinds, as their own account page lists
/// them; 404 for no such user.
async fn list_user_devices(State(state): State<AppState>, Path(id): Path<String>) -> ApiResult {
    let server = accounts_of(&state)?;
    server
        .accounts
        .get(&id)
        .map_err(internal)?
        .ok_or_else(|| account_error(AccountError::NotFound))?;
    let devices = server.devices.list(&id).map_err(internal)?;
    Ok(Json(devices).into_response())
}

/// Revokes one of the user's devices: a desktop pairing stops syncing, a
/// phone app is signed out. 204, or 404 when the device isn't theirs. The
/// revoke is logged with the device, its owner and the admin.
async fn revoke_user_device(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, device)): Path<(String, String)>,
) -> ApiResult {
    let server = accounts_of(&state)?;
    let admin = acting_admin(&state, &headers)?;
    if !server.devices.revoke(&id, &device).map_err(internal)? {
        return Err(error(StatusCode::NOT_FOUND, "No such device"));
    }
    // The device was theirs, so the user exists; their name reads better
    // in the log than their id.
    let owner = server
        .accounts
        .get(&id)
        .map_err(internal)?
        .map_or(id, |u| u.username);
    (server.log)(format!(
        "admin {:?} revoked device {device} of {owner:?}",
        admin.username
    ));
    Ok(StatusCode::NO_CONTENT.into_response())
}
