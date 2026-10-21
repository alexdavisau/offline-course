//! The Updates screen's routes (Plan 2e Task 6): what the daily check
//! found, **Check now**, and **Update** / **Update all**. Mounted with
//! the course routes ([`super::courses::handlers`]), behind the admin or
//! facilitator role, in the server role only.
//!
//! Nothing here reads or sets the Kuma push URL: only `trainer secret
//! set` can (E11). A check started here runs in the background, as the
//! scheduler's does, and its result shows at `GET /api/manage/updates`.
//! Every request that changes something leaves one `cm_log` row and one
//! log line (§3.12); each course an update activates also leaves its own
//! `activate` row (the store's) and line.

use axum::extract::State;
use axum::http::{Method, StatusCode};
use axum::response::IntoResponse;
use axum::routing::{get, post, MethodRouter};
use axum::{Extension, Json};
use serde::Deserialize;
use serde_json::{json, Value};

use super::courses::{audit, audit_line, managed, refusal, store_failed, stores, ApiResult};
use super::{error, ApiError, ApiJson, AppState};
use crate::accounts::{unix_seconds, User};
use crate::courses::updates::{self, NotNow, Which, CHECK_TOO_SOON, LIVE_EVENT_NOTICE};
use crate::courses::vet::CHECK_RUNNING;
use crate::courses::{CourseState, VersionState};
use crate::eventmode::EventState;

pub(super) fn handlers() -> Vec<(Method, &'static str, MethodRouter<AppState>)> {
    vec![
        (Method::GET, "/api/manage/updates", get(list)),
        (Method::POST, "/api/manage/updates/check", post(check_now)),
        (Method::POST, "/api/manage/updates/apply", post(apply)),
    ]
}

/// `GET /api/manage/updates`: each imported course with a ready update
/// (its version, vetting results, the live events that hold it back and
/// the drafts that would follow), the versions the last checks found and
/// refused (with their diagnostics), the last check's result in this
/// run of the server, and whether one is running. The notice says that an
/// update never changes a course a live event uses.
async fn list(State(state): State<AppState>, Extension(actor): Extension<User>) -> ApiResult {
    let (server, store) = stores(&state)?;
    let set = state.modules.snapshot();
    let mut courses = Vec::new();
    for c in store.courses().map_err(|e| store_failed(&server, e))? {
        if c.state == CourseState::Removed {
            continue;
        }
        let Some(ready) =
            updates::ready_version(&store, &c).map_err(|e| store_failed(&server, e))?
        else {
            continue;
        };
        let version = store
            .versions(&c.id)
            .map_err(|e| store_failed(&server, e))?
            .into_iter()
            .find(|v| v.version == ready && v.state == VersionState::Ready);
        let live: Vec<Value> = server
            .events
            .live_events_for_module(&c.id)
            .map_err(|e| store_failed(&server, e))?
            .into_iter()
            .map(|(id, title, state)| json!({"id": id, "title": title, "state": state}))
            .collect();
        let drafts: Vec<Value> = server
            .events
            .events_for_module(&c.id, &[EventState::Draft])
            .map_err(|e| store_failed(&server, e))?
            .into_iter()
            .map(|e| json!({"id": e.id, "title": e.title}))
            .collect();
        courses.push(json!({
            "id": c.id,
            "title": set.modules.iter().find(|m| m.id == c.id).map(|m| &m.title),
            "active_version": c.active_version,
            "ready_version": ready,
            "vetting": version
                .as_ref()
                .and_then(|v| serde_json::from_str::<Value>(&v.vetting_json).ok()),
            "installed_at": version.as_ref().map(|v| v.installed_at),
            "origin": version.as_ref().map(|v| &v.origin),
            "live_events": live,
            "drafts_following": drafts,
            "can_manage": server.course_policy.can_manage(&actor, managed(&c)),
        }));
    }
    let refused: Vec<Value> = store
        .sources()
        .map_err(|e| store_failed(&server, e))?
        .iter()
        .flat_map(updates::refused_of)
        .map(|r| json!(r))
        .collect();
    let last = server.updates.last().map(|s| s.to_json());
    Ok(Json(json!({
        "notice": LIVE_EVENT_NOTICE,
        "running": server.updates.running(),
        "last_check": last,
        "courses": courses,
        "refused": refused,
    }))
    .into_response())
}

/// `POST /api/manage/updates/check`: starts a check now, in the
/// background (202, audited `update_check`); its result shows here when
/// it ends. 409 while one runs, 429 within a minute of the last one's
/// start; neither is audited, as neither changes anything.
async fn check_now(State(state): State<AppState>, Extension(actor): Extension<User>) -> ApiResult {
    let (server, store) = stores(&state)?;
    let now = unix_seconds(server.clock.now());
    // A refusal changes nothing, so it leaves no row or line: a held-down
    // button can't grow the log (Task 6 review M6).
    let hold = server.updates.try_begin(now).map_err(|n| match n {
        NotNow::Running => error(StatusCode::CONFLICT, CHECK_RUNNING),
        NotNow::TooSoon => error(StatusCode::TOO_MANY_REQUESTS, CHECK_TOO_SOON),
    })?;
    audit(
        &server,
        &store,
        &actor,
        "update_check",
        None,
        "updates",
        "started",
        json!({}),
    );
    tokio::spawn(updates::run_held(
        state.clone(),
        Some(actor.id.clone()),
        hold,
    ));
    Ok((StatusCode::ACCEPTED, Json(json!({ "check": "started" }))).into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ApplyBody {
    courses: Option<Vec<updates::Wanted>>,
    all: Option<bool>,
}

const APPLY_FORM: &str = "Send {\"courses\": [{\"course\": \"<id>\", \"version\": \"<version>\"}, …]} to update those to the versions shown, or {\"all\": true}";

/// `POST /api/manage/updates/apply` with `{courses: [{course, version},
/// ...]}` (Update, and Update all from its confirm sheet) or `{all: true}`
/// (whatever is ready now): 200 with `{applied, skipped,
/// drafts_following}`. 409 [`updates::UPDATE_CHANGED`], applying nothing,
/// when a named version is no longer that course's ready one. A course a
/// live event uses is skipped, naming the event; so is one with no ready
/// update, or (named) one this person may not manage.
async fn apply(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    body: Result<ApiJson<ApplyBody>, ApiError>,
) -> ApiResult {
    let (server, store) = stores(&state)?;
    let refuse = |e: ApiError| {
        audit(
            &server,
            &store,
            &actor,
            "update_apply",
            None,
            "updates",
            "refused",
            json!({ "status": e.status().as_u16(), "reason": e.message() }),
        );
        e
    };
    let ApiJson(body) = body.map_err(refuse)?;
    let which = match (body.courses, body.all) {
        (Some(ids), None) if !ids.is_empty() => Which::Courses(ids),
        (None, Some(true)) => Which::All,
        _ => return Err(refuse(error(StatusCode::UNPROCESSABLE_ENTITY, APPLY_FORM))),
    };
    let one = match &which {
        Which::Courses(w) if w.len() == 1 => Some(w[0].course.clone()),
        _ => None,
    };
    let target = match &which {
        Which::All => "all courses".to_string(),
        Which::Courses(w) => w
            .iter()
            .map(|w| format!("{} {}", w.course, w.version))
            .collect::<Vec<_>>()
            .join(", "),
    };
    let report = match updates::apply(&state, which.clone(), &actor).await {
        Ok(r) => r,
        Err(r) => {
            audit(
                &server,
                &store,
                &actor,
                "update_apply",
                one.as_deref(),
                &target,
                "failed",
                json!({ "reason": r.to_string() }),
            );
            return Err(refusal(&server, &r));
        }
    };
    // Each activate wrote its own row with the change.
    for a in &report.applied {
        audit_line(&server, &actor, "activate", &a.course, "ok");
    }
    audit(
        &server,
        &store,
        &actor,
        "update_apply",
        one.as_deref(),
        &target,
        "ok",
        json!({
            "all": which == Which::All,
            "applied": report.applied,
            "skipped": report.skipped,
        }),
    );
    Ok(Json(json!(report)).into_response())
}
