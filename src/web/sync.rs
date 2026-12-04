//! Device pairing and sync (design §3.11), server role only.
//!
//! The account routes (`/api/account/*`) sit behind the session like any
//! learner route: a signed-in user makes pairing keys and manages their
//! devices. The `/api/sync/*` routes are for the local app: `pair` takes
//! `Authorization: Pairing <key>`, the rest `Authorization: Bearer
//! <device token>`. They never read a cookie, and the guard lets them skip
//! the Origin rule only when they carry `Authorization` and no `Cookie`.
//!
//! Keys and tokens are never logged.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use axum::extract::{DefaultBodyLimit, FromRequestParts, Path, Query, State};
use axum::http::request::Parts;
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use rusqlite::Connection;
use serde::Deserialize;
use serde_json::{json, Value};

use super::api::{internal, join_error, learner};
use super::auth::{ip_bucket, server_state, too_many};
use super::client_ip::{client_ip, Peer};
use super::{error, ApiError, ApiJson, AppState, ModuleSet};
use crate::accounts::devices::{Device, DeviceError, MAX_DEVICE_NAME_CHARS};
use crate::accounts::files::{
    check_edited_at, FileError, BAD_CLOCK, CONFLICT_SUFFIX, MAX_CLOCK_AHEAD_SECS, MAX_FILE_BYTES,
};
use crate::accounts::prefs::{self, set_if_newer_in, PrefsProblem};
use crate::accounts::{unix_seconds, User};
use crate::avatars;
use crate::courses::visibility::Viewer;
use crate::module::Module;
use crate::progress::{
    claim_link, event_owner, events_in, identity_set, insert_event, is_team_id, link_owner, Event,
    EventKind,
};
use crate::server::ServerState;
use crate::sync::bundle::{self, BuildError, MAX_WIRE_BYTES};
use crate::sync::{
    FilePush, PairRequest, PairResponse, PairedUser, PrefsOutcome, PrefsPush, PullResponse,
    PushResponse, Rejected, MAX_PULL, MAX_PUSH_EVENTS, MAX_PUSH_FILES,
};
use crate::work_store::may_store;

/// The largest push body. A push holds at most 200 files of at most
/// 256 KB, so a full one can be larger: the client splits its batch.
pub(crate) const MAX_PUSH_BYTES: usize = 16 * 1024 * 1024;
/// The longest id (device, learner or event) a device may send.
const MAX_ID_CHARS: usize = 128;

type ApiResult = Result<Response, ApiError>;

/// The account side, mounted with the learner routes behind the session.
pub(super) fn account_routes() -> Router<AppState> {
    Router::new()
        .route("/api/account/pairing-keys", post(new_pairing_key))
        .route("/api/account/devices", get(list_devices))
        .route("/api/account/devices/{id}/revoke", post(revoke_device))
}

/// The device side: no session layer, no cookies.
pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/sync/pair", post(pair))
        .route(
            "/api/sync/push",
            post(push).layer(DefaultBodyLimit::max(MAX_PUSH_BYTES)),
        )
        .route("/api/sync/pull", get(pull))
        .route("/api/sync/unpair", post(unpair))
        .route("/api/sync/modules", get(list_modules))
        .route("/api/sync/modules/{id}/{version}", get(module_bundle))
}

fn server(state: &AppState) -> Result<Arc<ServerState>, ApiError> {
    server_state(state)
        .cloned()
        .ok_or_else(|| internal("the server role has no account store"))
}

fn device_error(e: DeviceError) -> ApiError {
    match e {
        DeviceError::TooManyKeys => error(StatusCode::TOO_MANY_REQUESTS, e.to_string()),
        DeviceError::Db(e) => internal(e),
    }
}

/// A preferences store error: the person's reason as a 422 when the
/// merged preferences were refused, else a 500.
pub(super) fn prefs_error(e: anyhow::Error) -> ApiError {
    match e.downcast_ref::<PrefsProblem>() {
        Some(p) => error(StatusCode::UNPROCESSABLE_ENTITY, p.0.clone()),
        None => internal(e),
    }
}

// ---------- account side (session) ----------

/// `{key, expires_at, pair_url}`: a fresh key (10 minutes, single use)
/// and the address the local app pairs with. Sync is HTTPS only, so that
/// is the first `https://` public origin, else the first loopback
/// `http://` one (development), else `null`: a LAN `http://` address is
/// never offered, because the local app refuses it.
async fn new_pairing_key(State(state): State<AppState>, headers: HeaderMap) -> ApiResult {
    let who = learner(&state, &headers)?;
    let server = server(&state)?;
    let (key, expires_at) = server
        .devices
        .new_pairing_key(&who.id)
        .map_err(device_error)?;
    let pair_url = server.config.pairing_origin();
    Ok(Json(json!({"key": key, "expires_at": expires_at, "pair_url": pair_url})).into_response())
}

/// The signed-in user's devices, the one asking (an app sign-in's own
/// device) with `this_device: true`.
async fn list_devices(State(state): State<AppState>, headers: HeaderMap) -> ApiResult {
    let who = learner(&state, &headers)?;
    let server = server(&state)?;
    let devices = server.devices.list(&who.id).map_err(device_error)?;
    let mine = match super::auth::session_cookie(&headers) {
        Some(secret) => server.sessions.device_of(&secret).map_err(internal)?,
        None => None,
    };
    let list: Vec<Value> = devices
        .into_iter()
        .map(|d| {
            let this = mine.as_deref() == Some(d.id.as_str());
            let mut v = json!(d);
            v["this_device"] = json!(this);
            v
        })
        .collect();
    Ok(Json(list).into_response())
}

/// Revokes one of the signed-in user's own devices: 204, or 404 for a
/// device that isn't theirs.
async fn revoke_device(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> ApiResult {
    let who = learner(&state, &headers)?;
    if !server(&state)?
        .devices
        .revoke(&who.id, &id)
        .map_err(device_error)?
    {
        return Err(error(StatusCode::NOT_FOUND, "No such device"));
    }
    Ok(StatusCode::NO_CONTENT.into_response())
}

// ---------- device side (Authorization header) ----------

/// The credential in `Authorization: <scheme> <value>` when the scheme is
/// `scheme` (any case). Never reads `Cookie`.
fn credential(headers: &HeaderMap, scheme: &str) -> Option<String> {
    let value = headers.get(header::AUTHORIZATION)?.to_str().ok()?;
    let (given, rest) = value.trim().split_once(' ')?;
    let rest = rest.trim();
    (given.eq_ignore_ascii_case(scheme) && !rest.is_empty()).then(|| rest.to_string())
}

fn unpaired() -> ApiError {
    error(
        StatusCode::UNAUTHORIZED,
        "This device isn't paired with the server. Pair it again.",
    )
}

/// The paired device behind `Authorization: Bearer <token>`, and its
/// user: 401 for a missing, unknown or revoked token, and while the user
/// is disabled.
pub(crate) struct DeviceAuth {
    pub(crate) device: Device,
    pub(crate) user: User,
}

impl FromRequestParts<AppState> for DeviceAuth {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let server = server(state)?;
        let token = credential(&parts.headers, "Bearer").ok_or_else(unpaired)?;
        let device = server
            .devices
            .authenticate(&token)
            .map_err(device_error)?
            .ok_or_else(unpaired)?;
        match server.accounts.get(&device.user_id).map_err(internal)? {
            Some(user) if !user.disabled => Ok(DeviceAuth { device, user }),
            _ => Err(unpaired()),
        }
    }
}

const WRONG_KEY: &str =
    "That pairing key is wrong or has expired. Make a new one on your account page.";
const LINKED_ELSEWHERE: &str = "This learner is already linked to another account";
/// A `team:` id is an event table's, which only the server records under
/// (Plan 2d, P2): no device pairs, pushes or links one.
const TEAM_ID: &str = "team: ids belong to event tables, which only the server records";

/// Whether `s` is a plausible id: 1 to 128 characters, no control characters.
fn plausible_id(s: &str) -> bool {
    let n = s.chars().count();
    (1..=MAX_ID_CHARS).contains(&n) && !s.chars().any(char::is_control)
}

/// Trades a pairing key for a device token. Rate-limited per client IP
/// like sign-in: each attempt is reserved before the key is checked, and
/// a success hands it back. 401 for a wrong key, 409 when the local
/// learner is already another user's, 422 for bad device fields.
async fn pair(
    State(state): State<AppState>,
    peer: Peer,
    headers: HeaderMap,
    ApiJson(body): ApiJson<PairRequest>,
) -> ApiResult {
    let server = server(&state)?;
    let name = body.device_name.trim();
    if !plausible_id(&body.device_id) || !plausible_id(&body.local_learner_id) {
        return Err(error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "device_id and local_learner_id are 1 to 128 characters",
        ));
    }
    if is_team_id(&body.local_learner_id) {
        return Err(error(StatusCode::UNPROCESSABLE_ENTITY, TEAM_ID));
    }
    let name_chars = name.chars().count();
    if !(1..=MAX_DEVICE_NAME_CHARS).contains(&name_chars) || name.chars().any(char::is_control) {
        return Err(error(
            StatusCode::UNPROCESSABLE_ENTITY,
            format!("A device name is 1 to {MAX_DEVICE_NAME_CHARS} characters"),
        ));
    }

    let client = client_ip(peer.0, &headers, &server.config.trusted_proxies);
    let ip_key = format!("pair:{}", ip_bucket(client));
    if let Err(wait) = server.limiter.reserve(&[&ip_key], server.clock.now()) {
        return Ok(too_many(wait));
    }
    let Some(key) = credential(&headers, "Pairing") else {
        return Err(error(StatusCode::UNAUTHORIZED, WRONG_KEY));
    };
    let user_id = server.devices.consume_key(&key).map_err(device_error)?;
    let user = match user_id {
        Some(id) => server.accounts.get(&id).map_err(internal)?,
        None => None,
    };
    let Some(user) = user.filter(|u| !u.disabled) else {
        (server.log)(format!("failed pairing: client {client} peer {}", peer.0));
        return Err(error(StatusCode::UNAUTHORIZED, WRONG_KEY));
    };
    // The key was good: whatever happens next, it was not a guess.
    server.limiter.refund(&ip_key);

    let local = &body.local_learner_id;
    let someone_else = |id: &str| -> Result<bool, ApiError> {
        Ok(id != user.id && server.accounts.get(id).map_err(internal)?.is_some())
    };
    if someone_else(local)? || !state.store.claim_link(local, &user.id).map_err(internal)? {
        return Err(error(StatusCode::CONFLICT, LINKED_ELSEWHERE));
    }
    let (device_token, device) = server
        .devices
        .add(&user.id, &body.device_id, name)
        .map_err(device_error)?;
    (server.log)(format!(
        "paired device {} ({:?}) for {}",
        device.id, device.name, user.username
    ));
    Ok(Json(PairResponse {
        device_token,
        user: PairedUser {
            id: user.id,
            display_name: user.display_name,
        },
    })
    .into_response())
}

/// Revokes this device's token. Nothing else changes (§3.11).
async fn unpair(State(state): State<AppState>, auth: DeviceAuth) -> ApiResult {
    server(&state)?
        .devices
        .revoke(&auth.user.id, &auth.device.id)
        .map_err(device_error)?;
    Ok(StatusCode::NO_CONTENT.into_response())
}

fn file_error(e: FileError) -> ApiError {
    match e {
        FileError::TooLarge(_) => error(StatusCode::PAYLOAD_TOO_LARGE, e.to_string()),
        FileError::BadClock => error(StatusCode::BAD_REQUEST, e.to_string()),
        FileError::ConflictName(_) => error(StatusCode::UNPROCESSABLE_ENTITY, e.to_string()),
        // A push replaces conflict copies (ConflictGuard::Replace), so this
        // isn't reached; it would be the same 409 a page gets.
        FileError::UnresolvedConflict(_) => error(StatusCode::CONFLICT, e.to_string()),
        FileError::CopyChanged(_) => error(StatusCode::CONFLICT, e.to_string()),
        FileError::Db(e) => internal(e),
    }
}

/// Refuses the whole push, before anything is written, when a file is not
/// one its lesson keeps (422: an unknown lesson, a revision the lesson
/// never had, a name it doesn't keep or a `.conflict` twin), is over the
/// file size cap (413), or a file or the preferences carry a time outside
/// the clock window (400 "device clock looks wrong"). Returns the parsed
/// preferences. The lesson size cap needs the stored files, so it is
/// checked while applying, inside the push's transaction. A course `user`
/// can't see ([`visibility`]) is an unknown one, with the same answer.
///
/// [`visibility`]: crate::courses::visibility
fn check_push(
    state: &AppState,
    user: &User,
    now: i64,
    files: &[FilePush],
    prefs: Option<&PrefsPush>,
) -> Result<Option<Value>, ApiError> {
    let set = state.modules.snapshot();
    let viewer = Viewer::load(state, Some(user));
    for f in files {
        let lesson = set
            .modules
            .iter()
            .find(|m| m.id == f.module_id && viewer.sees(&m.id))
            .and_then(|m| m.lesson(&f.lesson_key))
            .filter(|l| (0..=i64::from(l.revision)).contains(&f.revision))
            .ok_or_else(|| {
                error(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    format!(
                        "No lesson {}/{} at revision {} on the server",
                        f.module_id, f.lesson_key, f.revision
                    ),
                )
            })?;
        if f.deleted && !f.content.is_empty() {
            return Err(error(
                StatusCode::UNPROCESSABLE_ENTITY,
                format!("A deletion of {} carries no content", f.name),
            ));
        }
        // `may_store` also admits a `.conflict` twin, which only the
        // store itself writes; a device may only delete one.
        if !may_store(lesson, &f.name) || (f.name.ends_with(CONFLICT_SUFFIX) && !f.deleted) {
            return Err(error(
                StatusCode::UNPROCESSABLE_ENTITY,
                format!(
                    "{} isn't a file the lesson {}/{} keeps",
                    f.name, f.module_id, f.lesson_key
                ),
            ));
        }
        if f.content.len() > MAX_FILE_BYTES {
            return Err(file_error(FileError::TooLarge(format!(
                "{} is over {} KB, the most a working file can hold",
                f.name,
                MAX_FILE_BYTES / 1024
            ))));
        }
        check_edited_at(f.edited_at, now).map_err(file_error)?;
    }
    let Some(p) = prefs else {
        return Ok(None);
    };
    check_edited_at(p.updated_at, now).map_err(|_| error(StatusCode::BAD_REQUEST, BAD_CLOCK))?;
    // Keys this server doesn't know are kept, for the apps that do.
    prefs::check(&p.json).map_err(|e| error(StatusCode::UNPROCESSABLE_ENTITY, e.0))?;
    Ok(Some(p.json.clone()))
}

/// The push body as the server reads it: events one by one, so a kind
/// from a newer client is refused on its own rather than failing the
/// whole push. The client sends a [`crate::sync::PushRequest`].
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PushBody {
    #[serde(default)]
    events: Vec<Value>,
    #[serde(default)]
    files: Vec<FilePush>,
    #[serde(default)]
    prefs: Option<PrefsPush>,
}

/// The earliest event time accepted: 2020-01-01 (Unix seconds).
const EARLIEST_EVENT_AT: i64 = 1_577_836_800;
/// The largest event `detail`, as JSON.
const MAX_DETAIL_BYTES: usize = 16 * 1024;

/// One pushed event: parsed, or refused with its id and a reason.
enum Pushed {
    Event(Event),
    Refused(Rejected),
}

fn refused(event_id: &str, reason: &str) -> Pushed {
    Pushed::Refused(Rejected {
        event_id: event_id.to_string(),
        reason: reason.to_string(),
    })
}

/// What is wrong with an event on its own, whoever pushes it: an
/// implausible id, a time that is not Unix seconds between 2020 and five
/// minutes from now, or an oversized `detail`.
fn parse_event(v: Value, now: i64) -> Pushed {
    let id = v
        .get("event_id")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let Ok(e) = serde_json::from_value::<Event>(v) else {
        return refused(&id, "this server doesn't know the event's kind or shape");
    };
    if !plausible_id(&e.event_id) {
        return refused(&id, "an event_id is 1 to 128 characters");
    }
    if e.at < EARLIEST_EVENT_AT || e.at > now + MAX_CLOCK_AHEAD_SECS {
        return refused(&id, BAD_CLOCK);
    }
    if e.detail.to_string().len() > MAX_DETAIL_BYTES {
        return refused(&id, "the event's detail is too large");
    }
    Pushed::Event(e)
}

/// The `detail` string field `k` of an event.
fn detail_str<'a>(e: &'a Event, k: &str) -> Option<&'a str> {
    e.detail.get(k).and_then(|v| v.as_str())
}

fn is_user(conn: &Connection, id: &str) -> Result<bool, ApiError> {
    Ok(conn
        .prepare("SELECT 1 FROM users WHERE id = ?1")?
        .exists([id])?)
}

/// What the push will do with each event, decided before anything is
/// written, on the push's own transaction.
struct Sorted {
    /// New events to store, in order.
    store: Vec<Event>,
    /// Local ids whose links are stored (or were already): each is claimed.
    claims: Vec<String>,
    duplicate: usize,
    rejected: Vec<Rejected>,
}

/// Decides every event of a batch. No event is stored under a `team:` id,
/// and no link names one on either side (P2). A `learner_linked` event
/// counts only when it would be stored: it names this device's user as `server_id`,
/// its `local_id` is neither another user's id nor linked to another user,
/// and it is carried under the local id, the user or the identity set.
/// Those links join the identity set; every other event must belong to
/// it. An `event_id` already stored is a duplicate when the stored event
/// is this learner's, and refused when it is someone else's.
fn sort_events(conn: &Connection, user: &User, pushed: Vec<Pushed>) -> Result<Sorted, ApiError> {
    let mut ids: HashSet<String> = identity_set(conn, &user.id)
        .map_err(internal)?
        .into_iter()
        .collect();
    let mut link_problems: HashMap<String, &'static str> = HashMap::new();
    let mut linked: Vec<String> = Vec::new();
    for e in pushed.iter().filter_map(|p| match p {
        Pushed::Event(e) if e.kind == EventKind::LearnerLinked => Some(e),
        _ => None,
    }) {
        let local = detail_str(e, "local_id").filter(|l| plausible_id(l));
        let problem = match local {
            _ if [detail_str(e, "local_id"), detail_str(e, "server_id")]
                .into_iter()
                .flatten()
                .any(is_team_id) =>
            {
                Some(TEAM_ID)
            }
            _ if detail_str(e, "server_id") != Some(user.id.as_str()) => {
                Some("a link must name this device's own account as server_id")
            }
            None => Some("a link needs a local_id"),
            Some(local) => {
                let owner = link_owner(conn, local).map_err(internal)?;
                if (local != user.id && is_user(conn, local)?)
                    || owner.is_some_and(|o| o != user.id)
                {
                    Some(LINKED_ELSEWHERE)
                } else if e.learner_id != local && !ids.contains(&e.learner_id) {
                    Some("a link must be carried by its own local id or account")
                } else {
                    linked.push(local.to_string());
                    None
                }
            }
        };
        if let Some(problem) = problem {
            link_problems.insert(e.event_id.clone(), problem);
        }
    }
    ids.extend(linked);

    let mut sorted = Sorted {
        store: Vec::new(),
        claims: Vec::new(),
        duplicate: 0,
        rejected: Vec::new(),
    };
    let mut seen: HashSet<String> = HashSet::new();
    for p in pushed {
        let e = match p {
            Pushed::Event(e) => e,
            Pushed::Refused(r) => {
                sorted.rejected.push(r);
                continue;
            }
        };
        let owner = event_owner(conn, &e.event_id).map_err(internal)?;
        let problem = if let Some(problem) = link_problems.get(&e.event_id) {
            Some(*problem)
        } else if is_team_id(&e.learner_id) {
            Some(TEAM_ID)
        } else if !ids.contains(&e.learner_id) {
            Some("this event belongs to another learner")
        } else if owner.as_ref().is_some_and(|o| !ids.contains(o)) {
            Some("this event_id is already another learner's")
        } else {
            None
        };
        if let Some(problem) = problem {
            sorted.rejected.push(Rejected {
                event_id: e.event_id,
                reason: problem.to_string(),
            });
            continue;
        }
        if e.kind == EventKind::LearnerLinked {
            if let Some(local) = detail_str(&e, "local_id") {
                sorted.claims.push(local.to_string());
            }
        }
        if owner.is_some() || !seen.insert(e.event_id.clone()) {
            sorted.duplicate += 1;
        } else {
            sorted.store.push(e);
        }
    }
    Ok(sorted)
}

/// Applies a checked push in one IMMEDIATE transaction: the events and
/// their link claims, then the files, then the preferences. Any failure
/// (a lesson over its size cap is the one left to find) rolls all of it
/// back.
fn apply_push(
    state: &AppState,
    server: &ServerState,
    auth: &DeviceAuth,
    body: PushBody,
    prefs: Option<Value>,
    now: i64,
) -> Result<PushResponse, ApiError> {
    let user = &auth.user;
    // The courses `user` can see, for a pushed avatar's unlock: read
    // before the transaction, and only when the push carries one.
    let set = state.modules.snapshot();
    let pushed_avatar = prefs.as_ref().is_some_and(|p| p.get("avatar").is_some());
    let viewer = pushed_avatar.then(|| Viewer::load(state, Some(user)));
    let visible: Vec<&Module> = match &viewer {
        Some(v) => set.modules.iter().filter(|m| v.sees(&m.id)).collect(),
        None => Vec::new(),
    };
    // The themes `user` may use, for a pushed theme: read before the
    // transaction, and only when the push carries one.
    let pushed_theme = prefs
        .as_ref()
        .is_some_and(|p| p.get("theme").is_some_and(Value::is_string));
    let themes: Vec<String> = if pushed_theme {
        super::theme::choice(state, Some(user)).eligible
    } else {
        Vec::new()
    };
    let pushed: Vec<Pushed> = body
        .events
        .into_iter()
        .map(|v| parse_event(v, now))
        .collect();
    state.store.write(|conn| {
        let sorted = sort_events(conn, user, pushed)?;
        for local in &sorted.claims {
            if !claim_link(conn, local, &user.id).map_err(internal)? {
                return Err(error(StatusCode::CONFLICT, LINKED_ELSEWHERE));
            }
        }
        let mut accepted = 0;
        let mut duplicate = sorted.duplicate;
        for e in &sorted.store {
            if insert_event(conn, e).map_err(internal)? {
                accepted += 1;
            } else {
                duplicate += 1;
            }
        }
        let mut files = Vec::with_capacity(body.files.len());
        for f in &body.files {
            if f.deleted {
                let outcome = server
                    .files
                    .delete_in(
                        conn,
                        &user.id,
                        &f.module_id,
                        &f.lesson_key,
                        f.revision,
                        &f.name,
                        f.edited_at,
                        f.base_seq,
                    )
                    .map_err(file_error)?;
                files.push(outcome);
                continue;
            }
            let outcome = server
                .files
                .put_in(
                    conn,
                    &user.id,
                    &f.module_id,
                    &f.lesson_key,
                    f.revision,
                    &f.name,
                    &f.content,
                    f.edited_at,
                    &auth.device.client_device_id,
                    f.base_seq,
                )
                .map_err(file_error)?;
            files.push(outcome);
        }
        let prefs = match (prefs, &body.prefs) {
            (Some(p), Some(pushed)) => {
                let p = without_locked_avatar(conn, &user.id, p, &visible)?;
                let p = without_unavailable_theme(conn, &user.id, p, &themes)?;
                let stored =
                    set_if_newer_in(conn, &user.id, &p, pushed.updated_at).map_err(prefs_error)?;
                Some(if stored {
                    PrefsOutcome::Stored
                } else {
                    PrefsOutcome::Older
                })
            }
            _ => None,
        };
        Ok(PushResponse {
            accepted,
            duplicate,
            rejected: sorted.rejected,
            files,
            prefs,
        })
    })
}

/// A push's preferences without their `avatar` when it is one this server
/// knows, isn't the stored choice and is locked for `user` by the server's
/// own standing: their events (this push's included) over the courses they
/// can see, `visible`. The stored choice then stays. The rest of the push
/// is kept, so a device's files still sync. An avatar this server doesn't
/// know is a later app's, kept as sent, as `PUT /api/prefs` can't check it
/// either way.
fn without_locked_avatar(
    conn: &Connection,
    user: &str,
    mut prefs: Value,
    visible: &[&Module],
) -> Result<Value, ApiError> {
    let Some(chosen) = prefs.get("avatar").and_then(Value::as_str) else {
        return Ok(prefs);
    };
    if avatars::find(chosen).is_none() {
        return Ok(prefs);
    }
    let stored = prefs::current_in(conn, user).map_err(internal)?.avatar;
    if stored.as_deref() == Some(chosen) {
        return Ok(prefs);
    }
    let events = events_in(conn, user).map_err(internal)?;
    let standing = avatars::Standing::of(&events, visible);
    if avatars::choice_problem(chosen, &standing, stored.as_deref()).is_some() {
        if let Some(o) = prefs.as_object_mut() {
            o.remove("avatar");
        }
    }
    Ok(prefs)
}

/// A push's preferences without their `theme` when it is a theme `user`
/// may not use (`themes`, [`super::theme::choice`]) and isn't the stored
/// choice: the stored choice then stays, as `PUT /api/prefs` refuses it
/// (403). The rest of the push is kept. A `null` (the default) always
/// stands.
fn without_unavailable_theme(
    conn: &Connection,
    user: &str,
    mut prefs: Value,
    themes: &[String],
) -> Result<Value, ApiError> {
    let Some(chosen) = prefs.get("theme").and_then(Value::as_str) else {
        return Ok(prefs);
    };
    if themes.iter().any(|t| t == chosen) {
        return Ok(prefs);
    }
    let stored = prefs::current_in(conn, user).map_err(internal)?.theme;
    if stored.as_deref() != Some(chosen) {
        if let Some(o) = prefs.as_object_mut() {
            o.remove("theme");
        }
    }
    Ok(prefs)
}

/// Stores a device's events, working files and preferences, all or
/// nothing. Events are idempotent on `event_id`, so a retried push is
/// harmless; each refused event comes back in `rejected` with its reason
/// and nothing of it is kept, while the rest of the batch is. Files go
/// through the same conflict rule as a page save (`base_seq`), each
/// answered in order. Preferences: the later `updated_at` wins, less a
/// locked avatar ([`without_locked_avatar`]) and a theme the person may
/// not use ([`without_unavailable_theme`]).
///
/// The whole push is refused, with nothing written, for a file the lesson
/// doesn't keep (422), a file or lesson over its size cap (413) or a time
/// outside the clock window (400).
async fn push(
    State(state): State<AppState>,
    auth: DeviceAuth,
    ApiJson(body): ApiJson<PushBody>,
) -> ApiResult {
    let server = server(&state)?;
    if body.events.len() > MAX_PUSH_EVENTS || body.files.len() > MAX_PUSH_FILES {
        return Err(error(
            StatusCode::PAYLOAD_TOO_LARGE,
            format!("A push carries at most {MAX_PUSH_EVENTS} events and {MAX_PUSH_FILES} files"),
        ));
    }
    let now = unix_seconds(server.clock.now());
    let prefs = check_push(&state, &auth.user, now, &body.files, body.prefs.as_ref())?;
    // Up to 16 MB in one transaction: off the async threads.
    let response =
        tokio::task::spawn_blocking(move || apply_push(&state, &server, &auth, body, prefs, now))
            .await
            .map_err(join_error)??;
    Ok(Json(response).into_response())
}

/// A non-negative whole number query parameter, or `default`.
fn number(q: &HashMap<String, String>, name: &str, default: i64) -> Result<i64, ApiError> {
    match q.get(name) {
        None => Ok(default),
        Some(v) => v.parse::<i64>().ok().filter(|n| *n >= 0).ok_or_else(|| {
            error(
                StatusCode::BAD_REQUEST,
                format!("{name} must be a whole number, 0 or more"),
            )
        }),
    }
}

/// What changed for the device's user since its cursors: events of the
/// user's identity set after `events_after`, working-file changes
/// (tombstones included) after `files_after`, at most `limit` (1 or more,
/// capped at and defaulting to 1000) of each, and the current preferences. `more` says a page
/// filled up; pull again from `events_next` and `files_next`.
async fn pull(
    State(state): State<AppState>,
    auth: DeviceAuth,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> ApiResult {
    let server = server(&state)?;
    let events_after = number(&q, "events_after", 0)?;
    let files_after = number(&q, "files_after", 0)?;
    let max = i64::try_from(MAX_PULL).unwrap_or(i64::MAX);
    let limit = match number(&q, "limit", max)? {
        0 => {
            return Err(error(
                StatusCode::BAD_REQUEST,
                format!("limit must be 1 or more (at most {MAX_PULL} are returned)"),
            ))
        }
        n => n.min(max) as usize,
    };
    let user = &auth.user;

    let ids = state.store.identity_set(&user.id).map_err(internal)?;
    let page = state
        .store
        .events_after(&ids, events_after, limit)
        .map_err(internal)?;
    let files = server
        .files
        .since(&user.id, files_after, limit)
        .map_err(file_error)?;
    // The sync client names its version in `User-Agent` (`sync::http`):
    // an app older than 0.10.0 refuses keys it doesn't know, so it gets
    // only its own. No header counts as older.
    let agent = headers
        .get(header::USER_AGENT)
        .and_then(|v| v.to_str().ok());
    let reads_new_keys = prefs::reads_new_keys(agent);
    let prefs = server
        .prefs
        .get_json(&user.id)
        .map_err(internal)?
        .map(|(json, updated_at)| PrefsPush {
            json: Value::Object(prefs::for_client(json, reads_new_keys)),
            updated_at,
        });
    Ok(Json(PullResponse {
        more: page.read == limit || files.len() == limit,
        events_next: page.last_seq.unwrap_or(events_after),
        files_next: files.last().map_or(files_after, |f| f.seq),
        events: page.events,
        files,
        prefs,
    })
    .into_response())
}

// ---------- module download ----------

/// The 500 body when a module's files can't be read for a bundle.
const BUNDLE_READ_FAILED: &str = "The server couldn't read the module's files";

/// A bundle that couldn't be built. A refusal (a cap, a path that can't
/// travel) keeps its own message; a read error answers a fixed 500 and is
/// logged here, since its text can name the server's paths.
fn build_failed(log: Option<&crate::server::LogSink>, e: BuildError) -> ApiError {
    match e {
        BuildError::Refused(m) => internal(m),
        BuildError::Io(e) => {
            let line = format!("sync: a module bundle couldn't be read: {e}");
            match log {
                Some(log) => log(line),
                None => {
                    use std::io::Write;
                    let _ = writeln!(std::io::stderr(), "trainer: {line}");
                }
            }
            internal(BUNDLE_READ_FAILED)
        }
    }
}

/// The server's modules, for a device to download:
/// `[{id, version, title, summary, requires, size, glyph, accent}]`, `size`
/// being the bundle's content in bytes. Local-only modules are listed too:
/// the local app is where they run. Only the courses the device's user
/// can see ([`visibility`]), filtered after the shared cache.
///
/// [`visibility`]: crate::courses::visibility
async fn list_modules(State(state): State<AppState>, auth: DeviceAuth) -> ApiResult {
    let set = state.modules.snapshot();
    let viewer = offered(&state, &auth.user);
    if let Some(list) = cached_list(&set) {
        return Ok(Json(offered_list(&viewer, list)).into_response());
    }
    let snapshot = set.clone();
    let log = state.server.as_ref().map(|s| s.log.clone());
    let list = tokio::task::spawn_blocking(move || -> Result<Vec<Value>, BuildError> {
        snapshot
            .modules
            .iter()
            .map(|m| {
                Ok(json!({
                    "id": m.id,
                    "version": m.version,
                    "title": m.title,
                    "summary": m.summary,
                    "requires": m.requires,
                    "size": bundle::size(m)?,
                    "glyph": m.glyph,
                    "accent": m.accent,
                }))
            })
            .collect()
    })
    .await
    .map_err(join_error)?
    .map_err(|e| build_failed(log.as_ref(), e))?;
    *MODULE_LIST.lock().unwrap_or_else(|e| e.into_inner()) =
        Some((std::sync::Arc::downgrade(&set), list.clone()));
    Ok(Json(offered_list(&viewer, list)).into_response())
}

/// What a device paired to `user` is offered: the courses `user` can see
/// ([`visibility`]; bundled server modules always), **without** the
/// live-event exemption ([`Viewer::without_event`]), which covers playing
/// in the web app only. The one seam for the module list and the bundle: a
/// course not offered answers exactly as a missing one on each, so a
/// course hidden from someone is neither listed nor downloadable on their
/// devices, even during an event on it. A push ([`check_push`]) uses the
/// web app's visibility, exemption included.
///
/// [`visibility`]: crate::courses::visibility
fn offered(state: &AppState, user: &User) -> Viewer {
    Viewer::load(state, Some(user)).without_event()
}

/// [`offered`] for one module: what [`module_bundle`] asks.
fn offered_to(state: &AppState, user: &User, module_id: &str) -> bool {
    offered(state, user).sees(module_id)
}

/// `list` (shared by every device, cached) without what `viewer` isn't
/// offered: one rule load per request, one check per row.
fn offered_list(viewer: &Viewer, list: Vec<Value>) -> Vec<Value> {
    list.into_iter()
        .filter(|m| m["id"].as_str().is_some_and(|id| viewer.sees(id)))
        .collect()
}

/// The last module list built, for the module set it was built from:
/// sizing walks every file of every module, so it is done once per load,
/// not once per sync. The `Weak` keeps the set's allocation, so a later
/// set can never share its address.
#[allow(clippy::type_complexity)]
static MODULE_LIST: std::sync::Mutex<Option<(std::sync::Weak<ModuleSet>, Vec<Value>)>> =
    std::sync::Mutex::new(None);

fn cached_list(set: &std::sync::Arc<ModuleSet>) -> Option<Vec<Value>> {
    let cache = MODULE_LIST.lock().unwrap_or_else(|e| e.into_inner());
    match &*cache {
        Some((built_from, list))
            if std::ptr::eq(built_from.as_ptr(), std::sync::Arc::as_ptr(set)) =>
        {
            Some(list.clone())
        }
        _ => None,
    }
}

/// One loaded module as a bundle, `{id, version, files: [{path,
/// data_b64}]}`: 404 unless that exact version is loaded here, 413 for one
/// over the download caps (20 MB of content). A course the device's
/// user can't see is 404, as an unknown one.
async fn module_bundle(
    State(state): State<AppState>,
    auth: DeviceAuth,
    Path((id, version)): Path<(String, String)>,
) -> ApiResult {
    let set = state.modules.snapshot();
    if !offered_to(&state, &auth.user, &id)
        || !set
            .modules
            .iter()
            .any(|m| m.id == id && m.version == version)
    {
        return Err(error(
            StatusCode::NOT_FOUND,
            format!("The server has no module {id} {version}"),
        ));
    }
    let log = state.server.as_ref().map(|s| s.log.clone());
    let body = tokio::task::spawn_blocking(move || -> Result<Vec<u8>, ApiError> {
        let m = set
            .modules
            .iter()
            .find(|m| m.id == id && m.version == version)
            .ok_or_else(|| internal("the module vanished"))?;
        let b = bundle::build(m).map_err(|e| match e {
            BuildError::Refused(m) => error(StatusCode::PAYLOAD_TOO_LARGE, m),
            e @ BuildError::Io(_) => build_failed(log.as_ref(), e),
        })?;
        let bytes = serde_json::to_vec(&b).map_err(internal)?;
        if bytes.len() > MAX_WIRE_BYTES {
            return Err(error(
                StatusCode::PAYLOAD_TOO_LARGE,
                "The module is too large to download",
            ));
        }
        Ok(bytes)
    })
    .await
    .map_err(join_error)??;
    Ok(([(header::CONTENT_TYPE, "application/json")], body).into_response())
}
