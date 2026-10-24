//! Course assignment on the web (Plan 2e Task 8): the managers' routes
//! (the people picker, assignments and progress per assignee), mounted
//! from `roles::course_handlers` behind the admin or facilitator role,
//! and a learner's "Assigned to you", `GET /api/assigned`, behind the
//! session. Server role only.
//!
//! Reading needs only the route's role. Assigning a course, and changing
//! or removing one of its assignments, asks
//! [`CoursePolicy::can_manage`] for that course
//! (`--facilitator-course-scope`). A bundled course has no owner, so it is
//! weighed as an imported course nobody imported: admins, and facilitators
//! under `all`.
//!
//! **Audit** (§3.12): a committed change writes its `cm_log` row in the
//! same transaction (the store does that), so only the line is written
//! here; every refusal gets its row from [`audit`].
//!
//! [`CoursePolicy::can_manage`]: crate::courses::policy::CoursePolicy::can_manage

use std::collections::HashMap;

use axum::extract::{Path, Query, State};
use axum::http::{Method, StatusCode};
use axum::response::IntoResponse;
use axum::routing::{delete, get, patch, post, MethodRouter};
use axum::{Extension, Json, Router};
use serde::{Deserialize, Deserializer};
use serde_json::{json, Value};

use super::courses::{
    audit, audit_line, forbidden, managed, refusal, store_failed, stores, ApiResult,
};
use super::{error, ApiError, ApiJson, AppState};
use crate::accounts::User;
use crate::courses::assign::{self, Assignment, AssignmentChange};
use crate::courses::policy::Managed;
use crate::courses::targets::Target;
use crate::courses::CourseStore;
use crate::server::ServerState;

/// The managers' routes, for `courses::handlers`.
pub(super) fn handlers() -> Vec<(Method, &'static str, MethodRouter<AppState>)> {
    vec![
        (Method::GET, "/api/manage/people", get(people)),
        (Method::GET, "/api/manage/assignments", get(list)),
        (Method::POST, "/api/manage/assignments", post(create)),
        (Method::PATCH, "/api/manage/assignments/{a}", patch(change)),
        (
            Method::DELETE,
            "/api/manage/assignments/{a}",
            delete(remove),
        ),
        (
            Method::GET,
            "/api/manage/assignments/{a}/progress",
            get(progress),
        ),
    ]
}

/// A learner's routes, mounted behind the session on the server only.
pub(super) fn routes() -> Router<AppState> {
    Router::new().route("/api/assigned", get(assigned))
}

/// `GET /api/manage/people?q=`: up to 50 enabled learners whose username
/// or display name contains `q`, as `{id, username, display_name}` and
/// nothing else. The search is 2d's roster picker's (E38), which admins
/// without the `facilitator` role can't reach.
async fn people(
    State(state): State<AppState>,
    Query(q): Query<HashMap<String, String>>,
) -> ApiResult {
    let (server, _) = stores(&state)?;
    let wanted = q
        .get("q")
        .map(|q| q.trim().to_lowercase())
        .unwrap_or_default();
    let out: Vec<Value> = super::facilitator::pickable(&server, &wanted, false)?
        .into_iter()
        .map(|u| json!({"id": u.id, "username": u.username, "display_name": u.display_name}))
        .collect();
    Ok(Json(out).into_response())
}

/// A person as the manage screens show them; `null` fields when the
/// account is gone.
fn person_json(server: &ServerState, id: &str) -> Value {
    match server.accounts.get(id) {
        Ok(Some(u)) => json!({"id": u.id, "username": u.username, "display_name": u.display_name}),
        _ => json!({"id": id, "username": null, "display_name": null}),
    }
}

fn target_json(server: &ServerState, store: &CourseStore, t: &Target) -> Value {
    match t {
        Target::User(id) => json!({"user": person_json(server, id)}),
        Target::Group(id) => {
            let name = store.group(id).ok().flatten().map(|g| g.name);
            json!({"group": {"id": id, "name": name}})
        }
    }
}

fn assignment_json(server: &ServerState, store: &CourseStore, a: &Assignment) -> Value {
    json!({
        "id": a.id,
        "course": a.course,
        "chapters": a.chapters,
        "target": target_json(server, store, &a.target),
        "due_on": a.due_on,
        "assigned_by": super::courses::username(server, a.assigned_by.as_deref()),
        "assigned_at": a.assigned_at,
    })
}

/// `GET /api/manage/assignments[?course=]`: the live assignments, of one
/// course or of all, oldest first.
async fn list(
    State(state): State<AppState>,
    Query(q): Query<HashMap<String, String>>,
) -> ApiResult {
    let (server, store) = stores(&state)?;
    let rows = store
        .assignments(q.get("course").map(String::as_str))
        .map_err(|e| store_failed(&server, e))?;
    let out: Vec<Value> = rows
        .iter()
        .map(|a| assignment_json(&server, &store, a))
        .collect();
    Ok(Json(json!({ "assignments": out })).into_response())
}

/// What the checks need of a loaded course: its chapters' folder names,
/// in order.
struct Course {
    chapters: Vec<String>,
}

/// 403 unless `actor` may assign `course` (404 for a course that isn't
/// loaded: unknown or removed). Each refusal is audited as `action`.
#[allow(clippy::too_many_arguments)]
fn may_assign(
    state: &AppState,
    server: &ServerState,
    store: &CourseStore,
    actor: &User,
    action: &str,
    course: &str,
    data: &Value,
) -> Result<Course, ApiError> {
    let refuse = |outcome: &str, e: ApiError| {
        let mut data = data.clone();
        data["reason"] = json!(e.message());
        audit(
            server,
            store,
            actor,
            action,
            Some(course),
            course,
            outcome,
            data,
        );
        e
    };
    let set = state.modules.snapshot();
    let Some(m) = set.modules.iter().find(|m| m.id == course) else {
        return Err(refuse(
            "not_found",
            error(StatusCode::NOT_FOUND, format!("No course {course}")),
        ));
    };
    let row = store.course(course).map_err(|e| store_failed(server, e))?;
    let what = match &row {
        Some(c) => managed(c),
        // Loaded with no row: a bundled course, which nobody imported.
        None => Managed::Imported { imported_by: None },
    };
    if !server.course_policy.can_manage(actor, what) {
        return Err(refuse("forbidden", forbidden(course)));
    }
    Ok(Course {
        chapters: m.chapters.iter().map(|c| c.dir.clone()).collect(),
    })
}

/// 422 unless `chapters` is absent, or names chapters of the course (at
/// least one); returned in the course's order, each once.
fn checked_chapters(
    module: &Course,
    chapters: Option<Vec<String>>,
) -> Result<Option<Vec<String>>, ApiError> {
    let Some(wanted) = chapters else {
        return Ok(None);
    };
    if wanted.is_empty() {
        return Err(error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "chapters, when given, names at least one chapter (leave it out for the whole course)",
        ));
    }
    if let Some(bad) = wanted.iter().find(|c| !module.chapters.contains(c)) {
        return Err(error(
            StatusCode::UNPROCESSABLE_ENTITY,
            format!("The course has no chapter {bad}"),
        ));
    }
    Ok(Some(
        module
            .chapters
            .iter()
            .filter(|c| wanted.contains(c))
            .cloned()
            .collect(),
    ))
}

fn checked_due_on(due_on: Option<&str>) -> Result<(), ApiError> {
    match due_on {
        Some(d) if !assign::valid_due_on(d) => Err(error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "due_on is a real date, written YYYY-MM-DD",
        )),
        _ => Ok(()),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewAssignment {
    course: String,
    chapters: Option<Vec<String>>,
    targets: Vec<Target>,
    due_on: Option<String>,
}

/// `POST /api/manage/assignments` with `{course, chapters?, targets:
/// [{user} or {group}], due_on?}`: one assignment per target, 201 with them. 404 for
/// a course that isn't loaded; 403 for one this person may not manage;
/// 422 for no targets, an unknown person or chapter, or a date that isn't
/// real; 409 when a target already has one, or when the course is hidden
/// from anyone it would reach (E10), naming them. Nothing is assigned
/// unless all of it is.
async fn create(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    body: Result<ApiJson<NewAssignment>, ApiError>,
) -> ApiResult {
    let (server, store) = stores(&state)?;
    let refuse = |course: Option<&str>, e: ApiError| {
        audit(
            &server,
            &store,
            &actor,
            "assign",
            course,
            course.unwrap_or("assignment"),
            "refused",
            json!({"status": e.status().as_u16(), "reason": e.message()}),
        );
        e
    };
    let ApiJson(body) = body.map_err(|e| refuse(None, e))?;
    let course = body.course.as_str();
    let data = json!({"targets": body.targets, "chapters": body.chapters, "due_on": body.due_on});
    let module = may_assign(&state, &server, &store, &actor, "assign", course, &data)?;
    let checked = (|| {
        let chapters = checked_chapters(&module, body.chapters.clone())?;
        checked_due_on(body.due_on.as_deref())?;
        if body.targets.is_empty() {
            return Err(error(
                StatusCode::UNPROCESSABLE_ENTITY,
                "Name at least one person to assign it to",
            ));
        }
        let mut targets: Vec<Target> = Vec::new();
        for t in &body.targets {
            known(&server, &store, t)?;
            enabled(&server, t)?;
            if !targets.contains(t) {
                targets.push(t.clone());
            }
        }
        Ok((chapters, targets))
    })();
    let (chapters, targets) = checked.map_err(|e| refuse(Some(course), e))?;
    match store.assign(
        course,
        chapters.as_deref(),
        &targets,
        body.due_on.as_deref(),
        Some(&actor.id),
    ) {
        Ok(made) => {
            // Insights' People show each live assignment (Plan 2g).
            server.insights.invalidate();
            audit_line(&server, &actor, "assign", course, "ok");
            let out: Vec<Value> = made
                .iter()
                .map(|a| assignment_json(&server, &store, a))
                .collect();
            Ok((StatusCode::CREATED, Json(json!({ "assignments": out }))).into_response())
        }
        Err(r) => {
            let e = refusal(&server, &r);
            Err(refuse(Some(course), e))
        }
    }
}

/// 422 unless `t` names an account, or a group that isn't removed.
pub(super) fn known(server: &ServerState, store: &CourseStore, t: &Target) -> Result<(), ApiError> {
    match t {
        Target::User(id) => match server.accounts.get(id) {
            Ok(Some(_)) => Ok(()),
            Ok(None) => Err(error(
                StatusCode::UNPROCESSABLE_ENTITY,
                format!("There is no user {id}"),
            )),
            Err(e) => Err(store_failed(server, e)),
        },
        Target::Group(id) => match store.group(id) {
            Ok(Some(_)) => Ok(()),
            Ok(None) => Err(error(
                StatusCode::UNPROCESSABLE_ENTITY,
                format!("There is no group {id}"),
            )),
            Err(e) => Err(store_failed(server, e)),
        },
    }
}

/// 422 for a disabled account as an assignment's target: it can't sign
/// in, so it would show as "not started" for ever (review M1). A group's
/// members are checked as they join it.
fn enabled(server: &ServerState, t: &Target) -> Result<(), ApiError> {
    let Target::User(id) = t else { return Ok(()) };
    match server.accounts.get(id) {
        Ok(Some(u)) if u.disabled => Err(error(
            StatusCode::UNPROCESSABLE_ENTITY,
            format!("{} is disabled, so can't be assigned a course", u.username),
        )),
        Ok(_) => Ok(()),
        Err(e) => Err(store_failed(server, e)),
    }
}

/// A field that may be absent (`None`), `null` (`Some(None)`) or set.
fn present<'de, D, T>(d: D) -> Result<Option<Option<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Ok(Some(Option::deserialize(d)?))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Patch {
    #[serde(default, deserialize_with = "present")]
    due_on: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    chapters: Option<Option<Vec<String>>>,
}

/// The live assignment `id` (404) and the right to change it (403, 404
/// for a course that isn't loaded), each refusal audited as `action`.
fn may_change(
    state: &AppState,
    server: &ServerState,
    store: &CourseStore,
    actor: &User,
    action: &str,
    id: &str,
) -> Result<(Assignment, Course), ApiError> {
    let a = store
        .assignment(id)
        .map_err(|e| store_failed(server, e))?
        .ok_or_else(|| {
            let e = error(StatusCode::NOT_FOUND, "No such assignment");
            audit(
                server,
                store,
                actor,
                action,
                None,
                id,
                "not_found",
                json!({"id": id}),
            );
            e
        })?;
    let module = may_assign(
        state,
        server,
        store,
        actor,
        action,
        &a.course,
        &json!({"id": id}),
    )?;
    Ok((a, module))
}

/// `PATCH /api/manage/assignments/{a}` with `{due_on?, chapters?}` (each
/// `null` to clear: no date, the whole course). 404 unknown or removed;
/// 403 and 422 as for creating one.
async fn change(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    Path(id): Path<String>,
    body: Result<ApiJson<Patch>, ApiError>,
) -> ApiResult {
    let (server, store) = stores(&state)?;
    let refuse = |course: Option<&str>, e: ApiError| {
        audit(
            &server,
            &store,
            &actor,
            "assign_change",
            course,
            &id,
            "refused",
            json!({"id": id, "status": e.status().as_u16(), "reason": e.message()}),
        );
        e
    };
    let ApiJson(body) = body.map_err(|e| refuse(None, e))?;
    let (a, module) = may_change(&state, &server, &store, &actor, "assign_change", &id)?;
    let checked = (|| {
        let chapters = match body.chapters {
            None => None,
            Some(c) => Some(checked_chapters(&module, c)?),
        };
        if let Some(d) = &body.due_on {
            checked_due_on(d.as_deref())?;
        }
        Ok(AssignmentChange {
            due_on: body.due_on.clone(),
            chapters,
        })
    })();
    let change = checked.map_err(|e| refuse(Some(&a.course), e))?;
    match store.change_assignment(&id, &change, Some(&actor.id)) {
        Ok(now) => {
            server.insights.invalidate();
            audit_line(&server, &actor, "assign_change", &a.course, "ok");
            Ok(Json(assignment_json(&server, &store, &now)).into_response())
        }
        Err(r) => Err(refuse(Some(&a.course), refusal(&server, &r))),
    }
}

/// `DELETE /api/manage/assignments/{a}`: removes it (the row stays, with
/// `removed_at`). 404 unknown or already removed; 403 as for creating.
async fn remove(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    Path(id): Path<String>,
) -> ApiResult {
    let (server, store) = stores(&state)?;
    let (a, _) = may_change(&state, &server, &store, &actor, "unassign", &id)?;
    match store.unassign(&id, Some(&actor.id)) {
        Ok(gone) => {
            server.insights.invalidate();
            audit_line(&server, &actor, "unassign", &a.course, "ok");
            Ok(Json(json!({"id": gone.id, "removed": true})).into_response())
        }
        Err(r) => {
            let e = refusal(&server, &r);
            audit(
                &server,
                &store,
                &actor,
                "unassign",
                Some(&a.course),
                &id,
                "refused",
                json!({"id": id, "reason": e.message()}),
            );
            Err(e)
        }
    }
}

/// `GET /api/manage/assignments/{a}/progress`: each person it reaches, by
/// username,
/// with `{user, done, total, last_activity_at, status}` counted from
/// their own identity set. 404 unknown or removed; 409 while its course
/// isn't loaded.
async fn progress(State(state): State<AppState>, Path(id): Path<String>) -> ApiResult {
    let (server, store) = stores(&state)?;
    let a = store
        .assignment(&id)
        .map_err(|e| store_failed(&server, e))?
        .ok_or_else(|| error(StatusCode::NOT_FOUND, "No such assignment"))?;
    let people = assign::progress(&state, &a)
        .map_err(|e| store_failed(&server, e))?
        .ok_or_else(|| {
            error(
                StatusCode::CONFLICT,
                format!(
                    "{} isn't loaded, so its progress can't be counted",
                    a.course
                ),
            )
        })?;
    let mut out: Vec<Value> = people
        .into_iter()
        .map(|p| {
            json!({
                "user": person_json(&server, &p.user),
                "done": p.done,
                "total": p.total,
                "last_activity_at": p.last_activity_at,
                "status": p.status,
                "missing_chapters": p.missing_chapters,
            })
        })
        .collect();
    // By username, so the list reads the same on every request.
    out.sort_by(|x, y| {
        x["user"]["username"]
            .as_str()
            .cmp(&y["user"]["username"].as_str())
    });
    Ok(
        Json(json!({"assignment": assignment_json(&server, &store, &a), "people": out}))
            .into_response(),
    )
}

/// `GET /api/assigned`: "Assigned to you", each `{id, course, title,
/// chapters, due_on, assigned_by, done, total}`, by due date then title,
/// and `due`, the dated unfinished ones (the reminder seam, Alex Q2): the
/// sign-in banner works out "due soon" and "overdue" from them.
async fn assigned(State(state): State<AppState>, Extension(user): Extension<User>) -> ApiResult {
    let items = assign::assigned_to(&state, &user).map_err(super::api::internal)?;
    let due: Vec<&assign::Assigned> = items.iter().filter(|a| assign::is_due(a)).collect();
    Ok(Json(json!({"assigned": items, "due": due})).into_response())
}
