//! Course management (Plan 2e Task 4): the course list, uploads and their
//! vetting jobs, a course's versions and audit log, activating a kept
//! version (update or roll back) and removing a course. Mounted only from
//! `roles::course_handlers`, behind the admin or facilitator role, and
//! only in the server role.
//!
//! Importing a new course and reading need only the route's role.
//! Changing an existing one asks [`CoursePolicy::can_manage`]
//! (`--facilitator-course-scope`); a bundled course is read-only for
//! everyone (409). Every change goes through [`crate::courses::swap`],
//! under the library gate, with its live-event and final-board checks.
//!
//! **Audit** (§3.12): every mutating request leaves one `cm_log` row and
//! one log line, each with the action, the course (or the package's
//! courses), the actor and the outcome. A committed activate or removal
//! writes its row in the same transaction as the change (the store does
//! that), so only the line is written here; every other outcome (a
//! refusal, an upload started) gets its row from [`audit`].
//!
//! [`CoursePolicy::can_manage`]: crate::courses::policy::CoursePolicy::can_manage

use std::collections::HashSet;
use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, FromRequest, Path, Query, Request, State};
use axum::http::{header, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post, put, MethodRouter};
use axum::{Extension, Json};
use serde::Deserialize;
use serde_json::{json, Value};

use super::api::join_error;
use super::auth::server_state;
use super::{error, ApiError, ApiJson, AppState};
use crate::accounts::User;
use crate::courses::package::{self, MAX_PACKAGE_BYTES};
use crate::courses::policy::Managed;
use crate::courses::swap::{self, Change};
use crate::courses::visibility::Visibility;
use crate::courses::{
    vet, Course, CourseState, CourseStore, LogEntry, Origin, Refusal, VersionState,
};
use crate::eventmode::EventState;
use crate::module::parse_version;
use crate::server::ServerState;
use crate::web::LibrarySource;

pub(super) type ApiResult = Result<Response, ApiError>;

/// Why a course page can't show its log: a row this binary can't read
/// (Task 2 re-review N2).
pub const LOG_UNREADABLE: &str = "The course log has a row this version can't read";
/// How many `cm_log` rows a course page shows.
pub const LOG_ROWS: usize = 50;

/// The course routes, for `roles::course_handlers`.
pub(super) fn handlers() -> Vec<(Method, &'static str, MethodRouter<AppState>)> {
    vec![
        (Method::GET, "/api/manage/courses", get(list)),
        (
            Method::POST,
            "/api/manage/courses/upload",
            // axum's default is 2 MB; a package may be 25 MB (E24).
            post(upload).layer(DefaultBodyLimit::max(MAX_PACKAGE_BYTES)),
        ),
        (Method::GET, "/api/manage/jobs/{job}", get(job)),
        (
            Method::GET,
            "/api/manage/starter.zip",
            get(super::authoring::starter_zip),
        ),
        (
            Method::GET,
            "/api/manage/authoring",
            get(super::authoring::authoring),
        ),
        (Method::GET, "/api/manage/courses/{id}", get(detail)),
        // Saved answers for deleted courses (Phase 17).
        (
            Method::GET,
            "/api/manage/courses/offline-saved",
            get(offline_saved),
        ),
        (
            Method::POST,
            "/api/manage/courses/offline-saved/{id}/{version}/purge",
            post(purge_saved),
        ),
        (
            Method::POST,
            "/api/manage/courses/{id}/activate",
            post(activate),
        ),
        (Method::DELETE, "/api/manage/courses/{id}", delete(remove)),
        (
            Method::PUT,
            "/api/manage/courses/{id}/visibility",
            put(set_visibility),
        ),
    ]
    .into_iter()
    // GitHub sources (Task 5).
    .chain(super::sources::handlers())
    // The update check, Update and Update all (Task 6).
    .chain(super::updates::handlers())
    // Assignments (Task 8).
    .chain(super::assigned::handlers())
    // Standing groups (Task 8 Step 6).
    .chain(super::groups::handlers())
    // Insights (Plan 2g Task 7).
    .chain(super::insights::handlers())
    .collect()
}

/// The server state and the library's course store; these routes are
/// never mounted in the local app.
pub(super) fn stores(state: &AppState) -> Result<(Arc<ServerState>, Arc<CourseStore>), ApiError> {
    let server = server_state(state)
        .cloned()
        .ok_or_else(|| error(StatusCode::NOT_FOUND, "no such endpoint"))?;
    let store = swap::course_store(state).ok_or_else(|| {
        error(
            StatusCode::CONFLICT,
            "This server's library can't take imported courses",
        )
    })?;
    Ok((server, store))
}

/// The ids the server's `--modules` folder claims (read-only courses);
/// none on a server started without one, as deployed (Plan 2e.1).
fn bundled_ids(state: &AppState) -> HashSet<String> {
    match state.modules.source() {
        Some(LibrarySource::Server { modules_dir, .. }) => {
            crate::module::bundled_ids(modules_dir.as_deref())
        }
        _ => HashSet::new(),
    }
}

fn bundled_refusal(id: &str) -> ApiError {
    error(
        StatusCode::CONFLICT,
        crate::module::modules_flag_refusal(id),
    )
}

/// A store refusal as a response; a store failure is logged, never shown.
pub(super) fn refusal(server: &ServerState, r: &Refusal) -> ApiError {
    if let Refusal::Store(e) = r {
        (server.log)(format!("courses: the course store failed: {e:#}"));
    }
    let status = StatusCode::from_u16(r.status()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    error(status, r.to_string())
}

pub(super) fn store_failed(server: &ServerState, e: impl std::fmt::Display) -> ApiError {
    (server.log)(format!("courses: the course store failed: {e}"));
    error(StatusCode::INTERNAL_SERVER_ERROR, "The course store failed")
}

/// One audit line (§3.12): the action, its target (quoted, so a name
/// can't add a line), the actor's user id and the outcome. The log names
/// accounts by id, as `cm_log` does, so a line never carries a username.
pub(super) fn audit_line(
    server: &ServerState,
    actor: &User,
    action: &str,
    target: &str,
    outcome: &str,
) {
    (server.log)(format!(
        "courses: action {action} target {target:?} actor {} outcome {outcome}",
        actor.id
    ));
}

/// [`audit_line`] and its `cm_log` row, for an outcome no store
/// transaction recorded. A row that can't be written is logged too.
#[allow(clippy::too_many_arguments)]
pub(super) fn audit(
    server: &ServerState,
    store: &CourseStore,
    actor: &User,
    action: &str,
    course: Option<&str>,
    target: &str,
    outcome: &str,
    data: Value,
) {
    audit_with_source(
        server, store, actor, action, course, None, target, outcome, data,
    )
}

/// [`audit`] for a row about a GitHub source as well (Task 5).
#[allow(clippy::too_many_arguments)]
pub(super) fn audit_with_source(
    server: &ServerState,
    store: &CourseStore,
    actor: &User,
    action: &str,
    course: Option<&str>,
    source: Option<&str>,
    target: &str,
    outcome: &str,
    data: Value,
) {
    if let Err(e) = store.append_log(&LogEntry {
        actor: Some(&actor.id),
        action,
        course_id: course,
        source_id: source,
        outcome,
        data,
    }) {
        (server.log)(format!(
            "courses: the audit row for {action} wasn't written: {e}"
        ));
    }
    audit_line(server, actor, action, target, outcome);
}

/// A request refused at the door (its query, type, size or body), before
/// anything of it is read: one row and one line, outcome `refused`, with
/// the status and the message the person sees, never the body.
fn door(
    server: &ServerState,
    store: &CourseStore,
    actor: &User,
    action: &str,
    course: Option<&str>,
    e: ApiError,
) -> ApiError {
    let reason = e.message().to_string();
    audit(
        server,
        store,
        actor,
        action,
        course,
        course.unwrap_or("package"),
        "refused",
        json!({ "status": e.status().as_u16(), "reason": reason }),
    );
    e
}

/// What the policy weighs for an imported course.
pub(super) fn managed(c: &Course) -> Managed<'_> {
    Managed::Imported {
        imported_by: c.imported_by.as_deref(),
    }
}

pub(super) fn forbidden(id: &str) -> ApiError {
    error(
        StatusCode::FORBIDDEN,
        format!("You can manage only the courses you imported, and {id} isn't one of them"),
    )
}

/// A username for a user id, or the id when the account is gone.
pub(super) fn username(server: &ServerState, id: Option<&str>) -> Value {
    match id {
        None => Value::Null,
        Some(id) => match server.accounts.get(id) {
            Ok(Some(u)) => json!(u.username),
            _ => json!(id),
        },
    }
}

fn source_json(c: &Course) -> Value {
    match &c.source_id {
        None => json!({"kind": "upload"}),
        Some(s) => json!({"kind": "source", "id": s}),
    }
}

/// The live events on `id` and the drafts that would follow a change.
fn events_json(server: &ServerState, id: &str) -> Result<(Value, Value), ApiError> {
    let live: Vec<Value> = server
        .events
        .live_events_for_module(id)
        .map_err(|e| store_failed(server, e))?
        .into_iter()
        .map(|(id, title, state)| json!({"id": id, "title": title, "state": state}))
        .collect();
    let drafts: Vec<Value> = server
        .events
        .events_for_module(id, &[EventState::Draft])
        .map_err(|e| store_failed(server, e))?
        .into_iter()
        .map(|e| json!({"id": e.id, "title": e.title}))
        .collect();
    Ok((json!(live), json!(drafts)))
}

/// The highest `ready` version above the active one, if any.
fn ready_update(store: &CourseStore, c: &Course) -> anyhow::Result<Option<String>> {
    let active = c.active_version.as_deref().and_then(parse_version);
    Ok(store
        .versions(&c.id)?
        .into_iter()
        .find(|v| {
            v.state == VersionState::Ready
                && parse_version(&v.version).is_some_and(|p| Some(p) > active)
        })
        .map(|v| v.version))
}

/// `GET /api/manage/courses`: the bundled courses (read-only) and the
/// imported ones, each with its title, active version, source, who
/// imported it, a ready update, the live events using it, the draft
/// events that would follow an update, and whether this person may
/// manage it.
async fn list(State(state): State<AppState>, Extension(actor): Extension<User>) -> ApiResult {
    let (server, store) = stores(&state)?;
    let set = state.modules.snapshot();
    let title = |id: &str| {
        set.modules
            .iter()
            .find(|m| m.id == id)
            .map(|m| m.title.clone())
    };
    let mut bundled: Vec<String> = bundled_ids(&state).into_iter().collect();
    bundled.sort();
    let mut out = Vec::new();
    for id in &bundled {
        let m = set.modules.iter().find(|m| &m.id == id);
        let (live, drafts) = events_json(&server, id)?;
        out.push(json!({
            "id": id,
            "title": m.map(|m| &m.title),
            "kind": "bundled",
            "read_only": true,
            "active_version": m.map(|m| &m.version),
            "state": "active",
            "source": {"kind": "bundled"},
            "imported_by": null,
            "ready_update": null,
            "live_events": live,
            "drafts_following": drafts,
            "can_manage": false,
        }));
    }
    for c in store.courses().map_err(|e| store_failed(&server, e))? {
        let (live, drafts) = events_json(&server, &c.id)?;
        let ready = ready_update(&store, &c).map_err(|e| store_failed(&server, e))?;
        out.push(json!({
            "id": c.id,
            "title": title(&c.id),
            "kind": "imported",
            "read_only": false,
            "active_version": c.active_version,
            "state": state_str(c.state),
            "source": source_json(&c),
            "imported_by": username(&server, c.imported_by.as_deref()),
            "ready_update": ready,
            "live_events": live,
            "drafts_following": drafts,
            "can_manage": server.course_policy.can_manage(&actor, managed(&c)),
        }));
    }
    Ok(Json(json!({ "courses": out })).into_response())
}

fn state_str(s: CourseState) -> &'static str {
    match s {
        CourseState::Active => "active",
        CourseState::Removed => "removed",
    }
}

fn version_state(s: VersionState) -> &'static str {
    match s {
        VersionState::Ready => "ready",
        VersionState::Active => "active",
        VersionState::Superseded => "superseded",
    }
}

/// `GET /api/manage/courses/{id}`: an imported course's versions with
/// their vetting results, its visibility, its assignments, its live and
/// draft events and its last [`LOG_ROWS`] `cm_log` rows; a bundled one
/// as read-only. `can_assign` is whether this person may assign it, as
/// `POST /api/manage/assignments` judges it. A log row this version can't read is a clear 500
/// ([`LOG_UNREADABLE`]), never a panic.
async fn detail(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    Path(id): Path<String>,
) -> ApiResult {
    let (server, store) = stores(&state)?;
    let set = state.modules.snapshot();
    let loaded = set.modules.iter().find(|m| m.id == id);
    let (live, drafts) = events_json(&server, &id)?;
    if bundled_ids(&state).contains(&id) {
        return Ok(Json(json!({
            "id": id,
            "title": loaded.map(|m| &m.title),
            "kind": "bundled",
            "read_only": true,
            "active_version": loaded.map(|m| &m.version),
            "source": {"kind": "bundled"},
            "versions": [],
            "live_events": live,
            "drafts_following": drafts,
            "log": [],
            "can_manage": false,
            // Nobody imported it: under `own`, only admins assign it.
            "can_assign": server
                .course_policy
                .can_manage(&actor, Managed::Imported { imported_by: None }),
        }))
        .into_response());
    }
    let c = store
        .course(&id)
        .map_err(|e| store_failed(&server, e))?
        .ok_or_else(|| error(StatusCode::NOT_FOUND, format!("No course {id}")))?;
    let versions: Vec<Value> = store
        .versions(&id)
        .map_err(|e| store_failed(&server, e))?
        .into_iter()
        .map(|v| {
            json!({
                "version": v.version,
                "state": version_state(v.state),
                "digest": v.digest,
                "origin": v.origin,
                "vetting": serde_json::from_str::<Value>(&v.vetting_json).unwrap_or(Value::Null),
                "installed_by": username(&server, v.installed_by.as_deref()),
                "installed_at": v.installed_at,
            })
        })
        .collect();
    let log = match store.log(&id, LOG_ROWS) {
        Ok(rows) => rows,
        Err(e) => {
            (server.log)(format!("courses: the log of {id} doesn't read: {e:#}"));
            return Err(error(StatusCode::INTERNAL_SERVER_ERROR, LOG_UNREADABLE));
        }
    };
    let log: Vec<Value> = log
        .into_iter()
        .map(|r| {
            json!({
                "seq": r.seq,
                "at": r.at,
                "actor": username(&server, r.actor_user_id.as_deref()),
                "action": r.action,
                "source_id": r.source_id,
                "outcome": r.outcome,
                "data": r.data,
            })
        })
        .collect();
    let visibility = serde_json::from_str::<Value>(&c.visibility_json).unwrap_or(Value::Null);
    let (people, groups) = store
        .assignment_counts(&id)
        .map_err(|e| store_failed(&server, e))?;
    Ok(Json(json!({
        "id": c.id,
        "title": loaded.map(|m| &m.title),
        "kind": "imported",
        "read_only": false,
        "active_version": c.active_version,
        "state": state_str(c.state),
        "source": source_json(&c),
        "imported_by": username(&server, c.imported_by.as_deref()),
        "imported_at": c.imported_at,
        "visibility": visibility,
        // Who its live assignments reach (Task 8).
        "assignments": {"people": people, "groups": groups},
        "versions": versions,
        "live_events": live,
        "drafts_following": drafts,
        "log": log,
        "can_manage": server.course_policy.can_manage(&actor, managed(&c)),
        "can_assign": server.course_policy.can_manage(&actor, managed(&c)),
    }))
    .into_response())
}

/// `GET /api/manage/jobs/{job}`: a vetting job's state, its progress
/// ("checked 40 of 96 lessons") and its report.
async fn job(State(state): State<AppState>, Path(job): Path<String>) -> ApiResult {
    let (server, _) = stores(&state)?;
    let j = server
        .jobs
        .get(&job)
        .ok_or_else(|| error(StatusCode::NOT_FOUND, "No such import job"))?;
    let mut v = json!(j);
    v["progress"] = json!(format!(
        "checked {} of {} lessons",
        j.lessons_checked, j.lessons_total
    ));
    Ok(Json(v).into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct UploadQuery {
    dry_run: Option<String>,
    visibility: Option<String>,
}

/// `POST /api/manage/courses/upload[?dry_run=true][&visibility=…]`: a raw
/// `application/zip` body (25 MB at most: 413 over it, 415 for another
/// type). The package is read and checked in memory, then a vetting job
/// starts: 202 with `{job}`, followed at `GET /api/manage/jobs/{job}`. A
/// new course installs and activates; an update of one activates at once
/// through the library gate, unless a live event uses the course (then it
/// waits as `waiting_for_event`, naming the event). Updating a course
/// this person may not manage is 403 before anything is vetted.
async fn upload(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    q: Result<Query<UploadQuery>, axum::extract::rejection::QueryRejection>,
    req: Request,
) -> ApiResult {
    let (server, store) = stores(&state)?;
    let refuse = |e: ApiError| door(&server, &store, &actor, "upload", None, e);
    let Query(q) = q.map_err(|_| {
        refuse(error(
            StatusCode::BAD_REQUEST,
            "The upload takes dry_run and visibility only",
        ))
    })?;
    let is_zip = req
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(';').next())
        .is_some_and(|t| t.trim().eq_ignore_ascii_case("application/zip"));
    if !is_zip {
        return Err(refuse(error(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "Send the course package as application/zip",
        )));
    }
    let dry_run = match q.dry_run.as_deref() {
        None | Some("") | Some("false") | Some("0") => false,
        Some("true") | Some("1") => true,
        Some(_) => {
            return Err(refuse(error(
                StatusCode::BAD_REQUEST,
                "dry_run is true or false",
            )))
        }
    };
    // The rule a new course gets: absent for the default (visible to all).
    let visibility = match q.visibility.as_deref() {
        None | Some("") => None,
        Some("all") => Some(Visibility::ALL),
        Some(text) => Some(
            Visibility::parse(text)
                .ok_or_else(|| refuse(error(StatusCode::UNPROCESSABLE_ENTITY, VISIBILITY_FORM)))?,
        ),
    };
    if let Some(rule) = &visibility {
        known_targets(&server, &store, rule).map_err(refuse)?;
    }
    // The import slot before the body is read (Task 5 review I1): one
    // import's bytes in memory at a time, and a second person refused at
    // once.
    let reservation = server
        .jobs
        .reserve()
        .map_err(|r| refuse(refusal(&server, &r)))?;
    // A body that is slow to arrive gives the slot back (re-review N4):
    // the error returns, and the reservation drops with it.
    let deadline = server.jobs.body_deadline();
    let body = match tokio::time::timeout(deadline, Bytes::from_request(req, &())).await {
        Ok(b) => b,
        Err(_) => {
            return Err(refuse(error(
                StatusCode::REQUEST_TIMEOUT,
                format!(
                    "The course package took longer than {} seconds to arrive",
                    deadline.as_secs()
                ),
            )))
        }
    };
    let body = body.map_err(|r| {
        let status = r.status();
        refuse(if status == StatusCode::PAYLOAD_TOO_LARGE {
            error(
                status,
                format!(
                    "A course package is at most {} MB",
                    MAX_PACKAGE_BYTES / (1024 * 1024)
                ),
            )
        } else {
            error(status, "The course package couldn't be read")
        })
    })?;
    // Inflating and checking a package is CPU work: off the async workers.
    let read = tokio::task::spawn_blocking(move || package::read(&body))
        .await
        .map_err(join_error)?;
    let pkg = match read {
        Ok(p) => p,
        Err(diags) => {
            let problems: Vec<String> = diags.iter().map(ToString::to_string).collect();
            audit(
                &server,
                &store,
                &actor,
                "upload",
                None,
                "package",
                "refused",
                json!({ "dry_run": dry_run, "problems": problems.len() }),
            );
            return Err(error(
                StatusCode::UNPROCESSABLE_ENTITY,
                "The course package can't be imported",
            )
            .with("diagnostics", json!(problems)));
        }
    };
    let names: Vec<String> = pkg
        .bundles
        .iter()
        .map(|b| format!("{}@{}", b.id, b.version))
        .collect();
    let target = names.join(", ");
    let one = (pkg.bundles.len() == 1).then(|| pkg.bundles[0].id.clone());
    // An update changes an existing course: the policy decides.
    for b in &pkg.bundles {
        let existing = store.course(&b.id).map_err(|e| store_failed(&server, e))?;
        if let Some(c) = existing {
            if !server.course_policy.can_manage(&actor, managed(&c)) {
                audit(
                    &server,
                    &store,
                    &actor,
                    "upload",
                    one.as_deref(),
                    &target,
                    "forbidden",
                    json!({ "dry_run": dry_run, "courses": names, "course": b.id }),
                );
                return Err(forbidden(&b.id));
            }
            // An upload's rule is for a new course; an imported one's
            // changes only on its course page, so it is never ignored.
            if let Some(rule) = &visibility {
                if Visibility::parse(&c.visibility_json).as_ref() != Some(rule) {
                    audit(
                        &server,
                        &store,
                        &actor,
                        "upload",
                        one.as_deref(),
                        &target,
                        "refused",
                        json!({ "dry_run": dry_run, "courses": names, "course": b.id,
                                "reason": "visibility" }),
                    );
                    return Err(error(
                        StatusCode::CONFLICT,
                        crate::courses::visibility::upload_rule_conflict(&b.id),
                    ));
                }
            }
        }
    }
    let rule = visibility.clone();
    match vet::run_reserved(
        &state,
        reservation,
        pkg,
        Origin::Upload,
        &actor.id,
        dry_run,
        visibility,
    ) {
        Ok(job) => {
            let mut data = json!({ "job": job, "dry_run": dry_run, "courses": names });
            if let Some(rule) = rule {
                data["visibility"] = json!(rule);
            }
            audit(
                &server,
                &store,
                &actor,
                "upload",
                one.as_deref(),
                &target,
                "started",
                data,
            );
            Ok((StatusCode::ACCEPTED, Json(json!({ "job": job }))).into_response())
        }
        Err(r) => {
            audit(
                &server,
                &store,
                &actor,
                "upload",
                one.as_deref(),
                &target,
                "refused",
                json!({ "dry_run": dry_run, "courses": names, "reason": r.to_string() }),
            );
            Err(refusal(&server, &r))
        }
    }
}

/// The checks before a change to course `id`: a bundled course is
/// read-only (409), except that an imported course whose id an image now
/// bundles may be removed; an unknown one is 404, and one this person may
/// not manage 403. Each refusal is audited as `action`.
fn may_change(
    state: &AppState,
    server: &ServerState,
    store: &CourseStore,
    actor: &User,
    action: &str,
    id: &str,
    data: &Value,
) -> Result<(), ApiError> {
    let refuse = |outcome: &str, e: ApiError| {
        audit(
            server,
            store,
            actor,
            action,
            Some(id),
            id,
            outcome,
            data.clone(),
        );
        Err(e)
    };
    let row = match store.course(id) {
        Err(e) => return Err(store_failed(server, e)),
        Ok(row) => row,
    };
    // A bundled course is read-only. An imported one an image upgrade
    // shadows (bundled ids win, so it isn't loaded) can still be removed:
    // otherwise only another image would ever let it go.
    if bundled_ids(state).contains(id) && !(action == "remove" && row.is_some()) {
        return refuse("refused", bundled_refusal(id));
    }
    match row {
        None => refuse(
            "not_found",
            error(StatusCode::NOT_FOUND, format!("No course {id}")),
        ),
        Some(c) if !server.course_policy.can_manage(actor, managed(&c)) => {
            refuse("forbidden", forbidden(id))
        }
        Some(_) => Ok(()),
    }
}

/// Runs `change` through the swap and audits it: a committed change's
/// row is the store's, so only the line is written then.
async fn change(
    state: &AppState,
    server: &ServerState,
    store: &CourseStore,
    actor: &User,
    action: &str,
    change: Change,
    data: Value,
) -> Result<swap::SwapReport, ApiError> {
    let id = change.course().to_string();
    match swap::swap(state, change, Some(&actor.id)).await {
        Ok(report) => {
            let outcome = if report.from == report.to {
                "unchanged"
            } else {
                "ok"
            };
            audit_line(server, actor, action, &id, outcome);
            Ok(report)
        }
        Err(r) => {
            let mut data = data;
            data["reason"] = json!(r.to_string());
            audit(
                server,
                store,
                actor,
                action,
                Some(&id),
                &id,
                "refused",
                data,
            );
            Err(refusal(server, &r))
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ActivateBody {
    version: String,
}

/// `POST /api/manage/courses/{id}/activate` with `{version}`: loads that
/// kept version (an update, or a roll back). 409 while a live event uses
/// the course, naming it, or when a closed event's final board can't be
/// kept first. 200 names the draft events that follow.
async fn activate(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    Path(id): Path<String>,
    body: Result<ApiJson<ActivateBody>, ApiError>,
) -> ApiResult {
    let (server, store) = stores(&state)?;
    let ApiJson(body) =
        body.map_err(|e| door(&server, &store, &actor, "activate", Some(&id), e))?;
    let data = json!({ "to": body.version });
    may_change(&state, &server, &store, &actor, "activate", &id, &data)?;
    let report = change(
        &state,
        &server,
        &store,
        &actor,
        "activate",
        Change::Activate {
            course: id,
            version: body.version,
        },
        data,
    )
    .await?;
    Ok(Json(json!(report)).into_response())
}

/// `DELETE /api/manage/courses/{id}`: unloads the course and marks it
/// removed; its versions, files and progress stay, and a re-import from
/// the same source restores it. 409 while a live event uses it, as for
/// activate.
async fn remove(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    Path(id): Path<String>,
) -> ApiResult {
    let (server, store) = stores(&state)?;
    let data = json!({});
    may_change(&state, &server, &store, &actor, "remove", &id, &data)?;
    let report = change(
        &state,
        &server,
        &store,
        &actor,
        "remove",
        Change::Remove { course: id },
        data,
    )
    .await?;
    Ok(Json(json!(report)).into_response())
}

/// How a visibility rule is written, for a refusal.
const VISIBILITY_FORM: &str = "visibility is all, or a rule: {\"mode\": \"only\" or \"except\", \"targets\": [{\"user\": \"<user id>\"} or {\"group\": \"<group id>\"}]}";

/// 422 unless every person `rule` names has an account and every group
/// it names exists (Task 8 Step 6).
fn known_targets(
    server: &ServerState,
    store: &CourseStore,
    rule: &Visibility,
) -> Result<(), ApiError> {
    for t in rule.targets() {
        super::assigned::known(server, store, t)?;
    }
    Ok(())
}

/// `PUT /api/manage/courses/{id}/visibility` with a rule (`{"mode":
/// "all"}`, or `"only"` / `"except"` with `targets: [{"user": id}]`):
/// who sees an imported course. A bundled course is always visible to
/// all (409); 422 for a person with no account; 409 when the rule would
/// hide the course from someone with an assignment of it, naming them.
/// Admins and facilitators always see every course, and a live event's
/// members its course, whatever the rule.
async fn set_visibility(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    Path(id): Path<String>,
    body: Result<ApiJson<Visibility>, ApiError>,
) -> ApiResult {
    let (server, store) = stores(&state)?;
    let ApiJson(rule) =
        body.map_err(|e| door(&server, &store, &actor, "visibility", Some(&id), e))?;
    let data = json!({ "to": rule });
    may_change(&state, &server, &store, &actor, "visibility", &id, &data)?;
    known_targets(&server, &store, &rule)
        .map_err(|e| door(&server, &store, &actor, "visibility", Some(&id), e))?;
    match store.set_visibility(&id, &rule, Some(&actor.id)) {
        Ok(changed) => {
            // Insights shows the rule as a tag (Plan 2g).
            server.insights.invalidate();
            let outcome = if changed { "ok" } else { "unchanged" };
            audit_line(&server, &actor, "visibility", &id, outcome);
            Ok(Json(json!({ "id": id, "visibility": rule })).into_response())
        }
        Err(r) => {
            let mut data = data;
            data["reason"] = json!(r.to_string());
            audit(
                &server,
                &store,
                &actor,
                "visibility",
                Some(&id),
                &id,
                "refused",
                data,
            );
            Err(refusal(&server, &r))
        }
    }
}

/// `GET /api/manage/courses/offline-saved`: the answers phones sent for
/// courses this server no longer loads (PWA design section 3.6), per
/// course version: `[{module_id, module_version, answers, people, first,
/// last}]`, `first` and `last` when the earliest and latest were made.
/// Manage, Courses shows each as a notice. Only courses this person may
/// manage (M5), and never a version loaded now: its answers are being
/// recorded, not waiting (M2).
async fn offline_saved(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
) -> ApiResult {
    let (server, store) = stores(&state)?;
    let rows = server
        .offline_saved
        .summary()
        .map_err(|e| store_failed(&server, e))?;
    let mut shown = Vec::with_capacity(rows.len());
    for r in rows {
        if super::offline::is_loaded(&state, &r.module_id, &r.module_version) {
            continue;
        }
        let row = store
            .course(&r.module_id)
            .map_err(|e| store_failed(&server, e))?;
        let what = row
            .as_ref()
            .map_or(Managed::Imported { imported_by: None }, managed);
        if server.course_policy.can_manage(&actor, what) {
            shown.push(r);
        }
    }
    Ok(Json(json!(shown)).into_response())
}

/// `POST /api/manage/courses/offline-saved/{id}/{version}/purge`: **I've
/// permanently deleted it**. Deletes the saved answers for `id` at
/// `version` and marks that version, so later answers for it are
/// discarded until it is imported again; audited with the actor. 403 for
/// a course this person may not manage, 409 while that version is loaded
/// (its answers are recorded, never deleted), 404 when none are saved.
async fn purge_saved(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    Path((id, version)): Path<(String, String)>,
) -> ApiResult {
    let (server, store) = stores(&state)?;
    let target = format!("{id} {version}");
    let data = json!({ "version": version });
    let refuse = |outcome: &str, e: ApiError| {
        let mut data = data.clone();
        data["reason"] = json!(e.message());
        audit(
            &server,
            &store,
            &actor,
            "offline_purge",
            Some(&id),
            &target,
            outcome,
            data,
        );
        Err(e)
    };
    let row = store.course(&id).map_err(|e| store_failed(&server, e))?;
    // A course with no row here (an id a `--modules` folder once had) is
    // weighed as an imported course nobody owns.
    let what = row
        .as_ref()
        .map_or(Managed::Imported { imported_by: None }, managed);
    if !server.course_policy.can_manage(&actor, what) {
        return refuse("forbidden", forbidden(&id));
    }
    // Under the mark hold (I1): an import's clear and replay of this
    // version runs wholly before or after the check and the purge.
    let now = crate::accounts::unix_seconds(server.clock.now());
    let purged = {
        let (state, id, version, by) =
            (state.clone(), id.clone(), version.clone(), actor.id.clone());
        tokio::task::spawn_blocking(move || {
            let saved = &state.server.as_deref().expect("server state").offline_saved;
            let hold = saved.hold_marks();
            if super::offline::is_loaded(&state, &id, &version) {
                return Ok(None);
            }
            saved.purge(&hold, &id, &version, &by, now).map(Some)
        })
        .await
        .map_err(|e| store_failed(&server, anyhow::anyhow!("the purge stopped: {e}")))?
        .map_err(|e| store_failed(&server, e))?
    };
    let Some(n) = purged else {
        return refuse(
            "refused",
            error(
                StatusCode::CONFLICT,
                format!("{target} is loaded, so its saved answers are recorded, not deleted"),
            ),
        );
    };
    if n == 0 {
        return refuse(
            "not_found",
            error(
                StatusCode::NOT_FOUND,
                format!("No saved answers for {target}"),
            ),
        );
    }
    let mut data = data;
    data["answers"] = json!(n);
    audit(
        &server,
        &store,
        &actor,
        "offline_purge",
        Some(&id),
        &target,
        "ok",
        data,
    );
    Ok(Json(json!({ "module_id": id, "module_version": version, "deleted": n })).into_response())
}
