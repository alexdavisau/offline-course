//! Standing groups on the web (Plan 2e Task 8 Step 6, Alex Q3), mounted
//! from `roles::course_handlers` behind the admin or facilitator role,
//! server role only. Any admin or facilitator manages every group: a group
//! is a set of people, not a course, so `--facilitator-course-scope`
//! doesn't apply to it.
//!
//! **Audit** (§3.12): a committed change writes its `cm_log` row in the
//! same transaction (the store does that), so only the line is written
//! here; every refusal gets its row from [`audit`].

use axum::extract::{Path, State};
use axum::http::{Method, StatusCode};
use axum::response::IntoResponse;
use axum::routing::{delete, get, patch, post, MethodRouter};
use axum::{Extension, Json};
use serde::Deserialize;
use serde_json::{json, Value};

use super::courses::{audit, audit_line, refusal, store_failed, stores, username, ApiResult};
use super::{error, ApiError, ApiJson, AppState};
use crate::accounts::User;
use crate::courses::groups::{Group, GroupChange};
use crate::courses::CourseStore;
use crate::server::ServerState;

/// The group routes, for `courses::handlers`.
pub(super) fn handlers() -> Vec<(Method, &'static str, MethodRouter<AppState>)> {
    vec![
        (Method::GET, "/api/manage/groups", get(list)),
        (Method::POST, "/api/manage/groups", post(create)),
        (Method::PATCH, "/api/manage/groups/{g}", patch(change)),
        (Method::DELETE, "/api/manage/groups/{g}", delete(remove)),
    ]
}

fn group_json(server: &ServerState, g: &Group) -> Value {
    let mut members: Vec<Value> = g
        .members
        .iter()
        .map(|id| match server.accounts.get(id) {
            Ok(Some(u)) => {
                json!({"id": u.id, "username": u.username, "display_name": u.display_name})
            }
            _ => json!({"id": id, "username": null, "display_name": null}),
        })
        .collect();
    // By username, so the list reads the same on every request.
    members.sort_by(|x, y| x["username"].as_str().cmp(&y["username"].as_str()));
    json!({
        "id": g.id,
        "name": g.name,
        "created_by": username(server, g.created_by.as_deref()),
        "created_at": g.created_at,
        "members": members,
    })
}

/// A refusal's row and line: `action`, about group `target`.
fn refused(
    server: &ServerState,
    store: &CourseStore,
    actor: &User,
    action: &str,
    target: &str,
    e: ApiError,
) -> ApiError {
    audit(
        server,
        store,
        actor,
        action,
        None,
        target,
        "refused",
        json!({"group": target, "status": e.status().as_u16(), "reason": e.message()}),
    );
    e
}

/// `GET /api/manage/groups`: the live groups by name, each with its
/// members as `{id, username, display_name}`, by username.
async fn list(State(state): State<AppState>) -> ApiResult {
    let (server, store) = stores(&state)?;
    let groups = store.groups().map_err(|e| store_failed(&server, e))?;
    let out: Vec<Value> = groups.iter().map(|g| group_json(&server, g)).collect();
    Ok(Json(json!({ "groups": out })).into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewGroup {
    name: String,
}

/// `POST /api/manage/groups` with `{name}`: an empty group, 201. 422 for
/// a blank name or one over 80 characters, 409 for a name a live group
/// has in any case (a removed group's name is free again).
async fn create(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    body: Result<ApiJson<NewGroup>, ApiError>,
) -> ApiResult {
    let (server, store) = stores(&state)?;
    let ApiJson(body) =
        body.map_err(|e| refused(&server, &store, &actor, "group_create", "group", e))?;
    match store.create_group(&body.name, Some(&actor.id)) {
        Ok(g) => {
            audit_line(&server, &actor, "group_create", &g.name, "ok");
            Ok((StatusCode::CREATED, Json(group_json(&server, &g))).into_response())
        }
        Err(r) => {
            let e = refusal(&server, &r);
            Err(refused(
                &server,
                &store,
                &actor,
                "group_create",
                body.name.trim(),
                e,
            ))
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Patch {
    name: Option<String>,
    #[serde(default)]
    add: Vec<String>,
    #[serde(default)]
    remove: Vec<String>,
}

/// `PATCH /api/manage/groups/{g}` with `{name?, add?: [user id], remove?:
/// [user id]}`. 404 unknown or removed; 422 for a person with no account,
/// a disabled one added, or a bad name; 409 for a name taken, and when a member change would
/// leave someone assigned a course they can't see (E10), naming them and
/// the course. Nothing changes unless all of it does.
async fn change(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    Path(id): Path<String>,
    body: Result<ApiJson<Patch>, ApiError>,
) -> ApiResult {
    let (server, store) = stores(&state)?;
    let refuse = |e: ApiError| refused(&server, &store, &actor, "group_change", &id, e);
    let ApiJson(body) = body.map_err(refuse)?;
    for user in &body.add {
        match server.accounts.get(user) {
            Ok(Some(u)) if !u.disabled => {}
            Ok(Some(u)) => {
                return Err(refuse(error(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    format!("{} is disabled, so can't join a group", u.username),
                )))
            }
            Ok(None) => {
                return Err(refuse(error(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    format!("There is no user {user}"),
                )))
            }
            Err(e) => return Err(store_failed(&server, e)),
        }
    }
    let change = GroupChange {
        name: body.name,
        add: body.add,
        remove: body.remove,
    };
    match store.change_group(&id, &change, Some(&actor.id)) {
        Ok(g) => {
            // Members change whom a group's assignments reach (Plan 2g).
            server.insights.invalidate();
            audit_line(&server, &actor, "group_change", &g.name, "ok");
            Ok(Json(group_json(&server, &g)).into_response())
        }
        Err(r) => Err(refuse(refusal(&server, &r))),
    }
}

/// `DELETE /api/manage/groups/{g}`: sets `removed_at`; its rows stay, and
/// it reaches nobody. 404 unknown or removed; 409 while a visibility rule
/// or a live assignment names it, naming the courses.
async fn remove(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    Path(id): Path<String>,
) -> ApiResult {
    let (server, store) = stores(&state)?;
    match store.remove_group(&id, Some(&actor.id)) {
        Ok(g) => {
            server.insights.invalidate();
            audit_line(&server, &actor, "group_remove", &g.name, "ok");
            Ok(Json(json!({"id": g.id, "removed": true})).into_response())
        }
        Err(r) => Err(refused(
            &server,
            &store,
            &actor,
            "group_remove",
            &id,
            refusal(&server, &r),
        )),
    }
}
