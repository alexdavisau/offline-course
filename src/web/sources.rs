//! GitHub course sources (Plan 2e Task 5): add, list and remove a source,
//! set or clear its token, and import from it. Mounted with the course
//! routes ([`super::courses::handlers`]), behind the admin or facilitator
//! role, in the server role only.
//!
//! **A token is write-only.** It is set with a raw text body, kept only in
//! the server's [`SecretStore`] (`source-<id>`, one 0600 file) and read at
//! each fetch; no response, log line, `cm_log` row or error holds it.
//! Responses show `secret: {set, set_at, set_by}` and nothing more.
//!
//! Changing a source (removing it, its token, importing from it) asks
//! [`CoursePolicy::can_manage`] about the source; adding one needs only the
//! route's role. Every request that changes something leaves one `cm_log`
//! row and one log line (§3.12), as the course routes do.
//!
//! [`CoursePolicy::can_manage`]: crate::courses::policy::CoursePolicy::can_manage

use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::{Method, StatusCode};
use axum::response::IntoResponse;
use axum::routing::{delete, get, post, put, MethodRouter};
use axum::{Extension, Json};
use serde::Deserialize;
use serde_json::{json, Value};

use super::api::join_error;
use super::courses::{
    audit_line, audit_with_source, forbidden, managed, refusal, store_failed, stores, username,
    ApiResult,
};
use super::{error, ApiError, ApiJson, AppState};
use crate::accounts::User;
use crate::courses::github::{self, SourceError};
use crate::courses::package;
use crate::courses::policy::Managed;
use crate::courses::secrets::{Secret, SecretStore};
use crate::courses::sources::{is_source_id, secret_name, Source};
use crate::courses::{vet, CourseStore, Origin, Refusal};
use crate::server::ServerState;

/// The longest token the secret route takes.
pub const MAX_SECRET_BYTES: usize = 255;

pub(super) fn handlers() -> Vec<(Method, &'static str, MethodRouter<AppState>)> {
    vec![
        (Method::GET, "/api/manage/sources", get(list)),
        (Method::POST, "/api/manage/sources", post(add)),
        (Method::DELETE, "/api/manage/sources/{src}", delete(remove)),
        (
            Method::PUT,
            "/api/manage/sources/{src}/secret",
            // Far below axum's 2 MB: a token is short.
            put(set_secret).layer(DefaultBodyLimit::max(4 * MAX_SECRET_BYTES)),
        ),
        (
            Method::DELETE,
            "/api/manage/sources/{src}/secret",
            delete(clear_secret),
        ),
        (
            Method::POST,
            "/api/manage/sources/{src}/import",
            post(import),
        ),
    ]
}

/// The server's secrets folder, read now (E39), its times from the
/// server's clock.
fn secrets(server: &ServerState) -> Result<SecretStore, ApiError> {
    SecretStore::open(&server.config.data_dir)
        .map(|s| s.with_clock(server.clock.clone()))
        .map_err(|e| {
            (server.log)(format!("courses: the secret store failed: {e:#}"));
            error(StatusCode::INTERNAL_SERVER_ERROR, "The secret store failed")
        })
}

/// A store failure (500) on a mutating source route, with its `cm_log`
/// row (outcome `failed`) as well as the log line already written (Task 5
/// review M6).
fn failed(
    server: &ServerState,
    store: &CourseStore,
    actor: &User,
    action: &str,
    id: &str,
    target: &str,
    e: ApiError,
) -> ApiError {
    audit_with_source(
        server,
        store,
        actor,
        action,
        None,
        Some(id),
        target,
        "failed",
        json!({ "status": e.status().as_u16(), "reason": e.message() }),
    );
    e
}

/// `{set, set_at, set_by}` for source `id`'s token; never the value.
fn secret_json(server: &ServerState, secrets: &SecretStore, id: &str) -> Result<Value, ApiError> {
    match secrets.meta(&secret_name(id)) {
        Ok(None) => Ok(json!({ "set": false, "set_at": null, "set_by": null })),
        Ok(Some(m)) => Ok(json!({
            "set": true,
            "set_at": m.set_at,
            "set_by": username(server, m.set_by.as_deref()),
        })),
        Err(e) => {
            (server.log)(format!("courses: the secret store failed: {e:#}"));
            Err(error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "The secret store failed",
            ))
        }
    }
}

fn source_json(
    server: &ServerState,
    store: &CourseStore,
    secrets: &SecretStore,
    actor: &User,
    s: &Source,
) -> Result<Value, ApiError> {
    let courses: Vec<Value> = store
        .source_courses(&s.id)
        .map_err(|e| store_failed(server, e))?
        .into_iter()
        .map(|(id, removed)| json!({ "id": id, "removed": removed }))
        .collect();
    let last_result = s
        .last_result_json
        .as_deref()
        .and_then(|r| serde_json::from_str::<Value>(r).ok())
        .unwrap_or(Value::Null);
    Ok(json!({
        "id": s.id,
        "repo": s.full_name(),
        "owner": s.owner,
        "name": s.repo,
        "ref": s.git_ref,
        "path": s.path,
        "added_by": username(server, s.added_by.as_deref()),
        "added_at": s.added_at,
        "last_checked_at": s.last_checked_at,
        "last_commit": s.last_commit,
        "last_result": last_result,
        "secret": secret_json(server, secrets, &s.id)?,
        "courses": courses,
        "can_manage": server.course_policy.can_manage(actor, source_managed(s)),
    }))
}

fn source_managed(s: &Source) -> Managed<'_> {
    Managed::Source {
        added_by: s.added_by.as_deref(),
    }
}

/// `GET /api/manage/sources`: every source with its last check, its
/// courses and whether its token is set (never the token).
async fn list(State(state): State<AppState>, Extension(actor): Extension<User>) -> ApiResult {
    let (server, store) = stores(&state)?;
    let secrets = secrets(&server)?;
    let mut out = Vec::new();
    for s in store.sources().map_err(|e| store_failed(&server, e))? {
        out.push(source_json(&server, &store, &secrets, &actor, &s)?);
    }
    Ok(Json(json!({ "sources": out })).into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AddBody {
    repo: String,
    #[serde(rename = "ref")]
    git_ref: Option<String>,
    path: Option<String>,
}

/// `POST /api/manage/sources` with `{repo: "owner/name", ref?, path?}`:
/// 201 with the source. 422 for a field that isn't plain
/// ([`github::parse_source`]), 409 for a repository, ref and folder that
/// is already a source. Nothing is fetched yet.
async fn add(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    body: Result<ApiJson<AddBody>, ApiError>,
) -> ApiResult {
    let (server, store) = stores(&state)?;
    let refuse = |target: &str, e: ApiError| {
        audit_with_source(
            &server,
            &store,
            &actor,
            "source_add",
            None,
            None,
            target,
            "refused",
            json!({ "status": e.status().as_u16(), "reason": e.message() }),
        );
        e
    };
    let ApiJson(body) = body.map_err(|e| refuse("source", e))?;
    let (owner, repo, git_ref, path) =
        github::parse_source(&body.repo, body.git_ref.as_deref(), body.path.as_deref())
            .map_err(|m| refuse("source", error(StatusCode::UNPROCESSABLE_ENTITY, m)))?;
    let target = format!("{owner}/{repo}");
    let secrets = secrets(&server).map_err(|e| refuse(&target, e))?;
    // A removed source coming back never brings its old token: any file a
    // failed clear left behind goes first, or nothing is restored (N1).
    let clear_old = |id: &str| {
        secrets.clear(&secret_name(id)).map_err(|e| {
            (server.log)(format!("courses: the secret store failed: {e:#}"));
            Refusal::Store(anyhow::anyhow!(
                "the old token of {target} couldn't be cleared"
            ))
        })
    };
    let s = store
        .add_source_then(
            &owner,
            &repo,
            git_ref.as_deref(),
            path.as_deref(),
            Some(&actor.id),
            clear_old,
        )
        .map_err(|r| refuse(&target, refusal(&server, &r)))?;
    // The store wrote the row with the source.
    audit_line(&server, &actor, "source_add", &target, "ok");
    let v = source_json(&server, &store, &secrets, &actor, &s)?;
    Ok((StatusCode::CREATED, Json(json!({ "source": v }))).into_response())
}

/// The checks before a change to source `id`: an unknown one is 404, one
/// this person may not manage 403. Each refusal is audited as `action`.
fn may_change(
    server: &ServerState,
    store: &CourseStore,
    actor: &User,
    action: &str,
    id: &str,
) -> Result<Source, ApiError> {
    let refuse = |outcome: &str, target: &str, e: ApiError| {
        audit_with_source(
            server,
            store,
            actor,
            action,
            None,
            Some(id).filter(|i| is_source_id(i)),
            target,
            outcome,
            json!({ "status": e.status().as_u16() }),
        );
        e
    };
    let found = if is_source_id(id) {
        store.source(id).map_err(|e| store_failed(server, e))?
    } else {
        None
    };
    let Some(s) = found else {
        return Err(refuse(
            "not_found",
            "source",
            error(StatusCode::NOT_FOUND, "No such source"),
        ));
    };
    if !server.course_policy.can_manage(actor, source_managed(&s)) {
        let e = error(
            StatusCode::FORBIDDEN,
            format!(
                "You can manage only the sources you added, and {} isn't one of them",
                s.full_name()
            ),
        );
        return Err(refuse("forbidden", &s.full_name(), e));
    }
    Ok(s)
}

/// `DELETE /api/manage/sources/{src}`: removes the source and clears its
/// token. 409 while a course imported from it isn't removed.
async fn remove(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    Path(id): Path<String>,
) -> ApiResult {
    let (server, store) = stores(&state)?;
    let s = may_change(&server, &store, &actor, "source_remove", &id)?;
    let target = s.full_name();
    let secrets = secrets(&server)
        .map_err(|e| failed(&server, &store, &actor, "source_remove", &id, &target, e))?;
    // A token that can't even be checked is cleared too.
    let had_secret = !matches!(secrets.meta(&secret_name(&id)), Ok(None));
    match store.remove_source(&id, Some(&actor.id)) {
        Ok(_) => audit_line(&server, &actor, "source_remove", &target, "ok"),
        Err(r) => {
            audit_with_source(
                &server,
                &store,
                &actor,
                "source_remove",
                None,
                Some(&id),
                &target,
                "refused",
                json!({ "reason": r.to_string() }),
            );
            return Err(refusal(&server, &r));
        }
    }
    if had_secret {
        let outcome = match secrets.clear(&secret_name(&id)) {
            Ok(()) => "ok",
            Err(e) => {
                (server.log)(format!(
                    "courses: the token of the removed source {target:?} wasn't cleared: {e:#}"
                ));
                "failed"
            }
        };
        audit_with_source(
            &server,
            &store,
            &actor,
            "secret_clear",
            None,
            Some(&id),
            &target,
            outcome,
            json!({ "with": "source_remove" }),
        );
    }
    Ok(Json(json!({ "removed": id })).into_response())
}

/// A token as the secret route takes it: 1–[`MAX_SECRET_BYTES`] bytes of
/// visible ASCII (it goes into a header), less one trailing newline. The
/// refusal never echoes it.
fn token(body: &[u8]) -> Result<Secret, ApiError> {
    if body.len() > MAX_SECRET_BYTES + 2 {
        return Err(error(
            StatusCode::PAYLOAD_TOO_LARGE,
            format!("A token is at most {MAX_SECRET_BYTES} bytes"),
        ));
    }
    let body = body
        .strip_suffix(b"\r\n")
        .or_else(|| body.strip_suffix(b"\n"))
        .unwrap_or(body);
    if body.is_empty() {
        return Err(error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "Send the token as the request body",
        ));
    }
    if body.len() > MAX_SECRET_BYTES {
        return Err(error(
            StatusCode::PAYLOAD_TOO_LARGE,
            format!("A token is at most {MAX_SECRET_BYTES} bytes"),
        ));
    }
    if !body.iter().all(|b| b.is_ascii_graphic()) {
        return Err(error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "A token is letters, digits and punctuation, with no spaces",
        ));
    }
    // Checked as ASCII above.
    Ok(Secret::new(String::from_utf8_lossy(body).into_owned()))
}

/// `PUT /api/manage/sources/{src}/secret` with the token as a raw text
/// body: stores it (write-only) and answers `{secret: {set, set_at,
/// set_by}}`.
async fn set_secret(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    Path(id): Path<String>,
    body: Result<Bytes, axum::extract::rejection::BytesRejection>,
) -> ApiResult {
    let (server, store) = stores(&state)?;
    let s = may_change(&server, &store, &actor, "secret_set", &id)?;
    let target = s.full_name();
    let refuse = |e: ApiError| {
        audit_with_source(
            &server,
            &store,
            &actor,
            "secret_set",
            None,
            Some(&id),
            &target,
            "refused",
            json!({ "status": e.status().as_u16(), "reason": e.message() }),
        );
        e
    };
    let body = body.map_err(|r| {
        let status = r.status();
        refuse(if status == StatusCode::PAYLOAD_TOO_LARGE {
            error(
                status,
                format!("A token is at most {MAX_SECRET_BYTES} bytes"),
            )
        } else {
            error(status, "The token couldn't be read")
        })
    })?;
    let value = token(&body).map_err(refuse)?;
    drop(body);
    let secrets = secrets(&server)
        .map_err(|e| failed(&server, &store, &actor, "secret_set", &id, &target, e))?;
    if let Err(e) = secrets.set(&secret_name(&id), &value, Some(&actor.id)) {
        // The error names the file, never the value.
        (server.log)(format!("courses: the secret store failed: {e:#}"));
        return Err(refuse(error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "The secret store failed",
        )));
    }
    audit_with_source(
        &server,
        &store,
        &actor,
        "secret_set",
        None,
        Some(&id),
        &target,
        "ok",
        json!({}),
    );
    let v = secret_json(&server, &secrets, &id)?;
    Ok(Json(json!({ "secret": v })).into_response())
}

/// `DELETE /api/manage/sources/{src}/secret`: clears the token (not set
/// is fine) and answers `{secret: {set: false, …}}`.
async fn clear_secret(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    Path(id): Path<String>,
) -> ApiResult {
    let (server, store) = stores(&state)?;
    let s = may_change(&server, &store, &actor, "secret_clear", &id)?;
    let target = s.full_name();
    let secrets = secrets(&server)
        .map_err(|e| failed(&server, &store, &actor, "secret_clear", &id, &target, e))?;
    let outcome = match secrets.clear(&secret_name(&id)) {
        Ok(()) => "ok",
        Err(e) => {
            (server.log)(format!("courses: the secret store failed: {e:#}"));
            "failed"
        }
    };
    audit_with_source(
        &server,
        &store,
        &actor,
        "secret_clear",
        None,
        Some(&id),
        &target,
        outcome,
        json!({}),
    );
    if outcome != "ok" {
        return Err(error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "The secret store failed",
        ));
    }
    let v = secret_json(&server, &secrets, &id)?;
    Ok(Json(json!({ "secret": v })).into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ImportQuery {
    dry_run: Option<String>,
}

/// A fetch from GitHub that failed: its fixed message, with the rate
/// limit's reset (Unix seconds) when there is one.
fn source_error(e: SourceError) -> ApiError {
    let status = StatusCode::from_u16(e.status()).unwrap_or(StatusCode::BAD_GATEWAY);
    match e {
        SourceError::RateLimited { reset } => {
            error(status, e.message()).with("reset", json!(reset))
        }
        _ => error(status, e.message()),
    }
}

/// `POST /api/manage/sources/{src}/import[?dry_run=true]`: resolves the
/// source's ref to a commit, downloads that commit's zipball (from
/// `api.github.com`, then `codeload.github.com` only, the token sent to
/// the first alone), reads it under the source's folder and starts a
/// vetting job as an upload does: 202 with `{job, commit}`. A new course
/// installs and activates; an update waits as `ready` for **Update**.
/// A GitHub failure is its fixed message: 422 (token or repository, ref,
/// size), 429 with `reset` (rate limit), 502 (unreachable).
async fn import(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    Path(id): Path<String>,
    q: Result<Query<ImportQuery>, axum::extract::rejection::QueryRejection>,
) -> ApiResult {
    let (server, store) = stores(&state)?;
    let s = may_change(&server, &store, &actor, "source_import", &id)?;
    let target = s.full_name();
    let refuse = |outcome: &str, course: Option<&str>, data: Value, e: ApiError| {
        audit_with_source(
            &server,
            &store,
            &actor,
            "source_import",
            course,
            Some(&id),
            &target,
            outcome,
            data,
        );
        e
    };
    let Query(q) = q.map_err(|_| {
        refuse(
            "refused",
            None,
            json!({ "status": 400 }),
            error(StatusCode::BAD_REQUEST, "The import takes dry_run only"),
        )
    })?;
    let dry_run = match q.dry_run.as_deref() {
        None | Some("") | Some("false") | Some("0") => false,
        Some("true") | Some("1") => true,
        Some(_) => {
            return Err(refuse(
                "refused",
                None,
                json!({ "status": 400 }),
                error(StatusCode::BAD_REQUEST, "dry_run is true or false"),
            ))
        }
    };
    // The import slot before anything is fetched (Task 5 review I1): one
    // import's bytes in memory at a time, and a second person refused at
    // once, before GitHub is asked.
    let reservation = server.jobs.reserve().map_err(|r| {
        refuse(
            "refused",
            None,
            json!({ "dry_run": dry_run, "reason": r.to_string() }),
            refusal(&server, &r),
        )
    })?;
    let token = secrets(&server)
        .and_then(|secrets| {
            secrets.get(&secret_name(&id)).map_err(|e| {
                (server.log)(format!("courses: the secret store failed: {e:#}"));
                error(StatusCode::INTERNAL_SERVER_ERROR, "The secret store failed")
            })
        })
        .map_err(|e| {
            refuse(
                "failed",
                None,
                json!({ "status": e.status().as_u16(), "reason": e.message() }),
                e,
            )
        })?;
    let fetched = async {
        let sha = github::resolve(&server.github, s.repo_ref(), token.as_ref()).await?;
        let zip = github::zipball(&server.github, s.repo_ref(), &sha, token.as_ref()).await?;
        Ok::<_, SourceError>((sha, zip))
    }
    .await;
    drop(token);
    let (sha, zip) = match fetched {
        Ok(f) => f,
        Err(e) => {
            let mut result = e.to_json();
            result["ok"] = json!(false);
            if let Err(r) = store.record_check(&id, None, &result) {
                (server.log)(format!("courses: the source check wasn't recorded: {r}"));
            }
            return Err(refuse(
                "failed",
                None,
                json!({ "dry_run": dry_run, "reason": e.message() }),
                source_error(e),
            ));
        }
    };
    if let Err(r) = store.record_check(&id, Some(&sha), &json!({ "ok": true, "commit": sha })) {
        (server.log)(format!("courses: the source check wasn't recorded: {r}"));
    }
    let under = s.path.clone().unwrap_or_default();
    let read = tokio::task::spawn_blocking(move || package::read_under(&zip, &under))
        .await
        .map_err(|e| {
            let e = join_error(e);
            refuse(
                "failed",
                None,
                json!({ "status": e.status().as_u16(), "reason": e.message() }),
                e,
            )
        })?;
    let pkg = match read {
        Ok(p) => p,
        Err(diags) => {
            let problems: Vec<String> = diags.iter().map(ToString::to_string).collect();
            return Err(refuse(
                "refused",
                None,
                json!({ "dry_run": dry_run, "commit": sha, "problems": problems.len() }),
                error(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "The repository's courses can't be imported",
                )
                .with("diagnostics", json!(problems)),
            ));
        }
    };
    let names: Vec<String> = pkg
        .bundles
        .iter()
        .map(|b| format!("{}@{}", b.id, b.version))
        .collect();
    let one = (pkg.bundles.len() == 1).then(|| pkg.bundles[0].id.clone());
    // An update changes an existing course: the policy decides.
    for b in &pkg.bundles {
        if let Some(c) = store.course(&b.id).map_err(|e| store_failed(&server, e))? {
            if !server.course_policy.can_manage(&actor, managed(&c)) {
                return Err(refuse(
                    "forbidden",
                    one.as_deref(),
                    json!({ "dry_run": dry_run, "commit": sha, "courses": names, "course": b.id }),
                    forbidden(&b.id),
                ));
            }
        }
    }
    let origin = Origin::Source {
        source: id.clone(),
        commit: sha.clone(),
    };
    match vet::run_reserved(&state, reservation, pkg, origin, &actor.id, dry_run, None) {
        Ok(job) => {
            audit_with_source(
                &server,
                &store,
                &actor,
                "source_import",
                one.as_deref(),
                Some(&id),
                &target,
                "started",
                json!({ "job": job, "dry_run": dry_run, "commit": sha, "courses": names }),
            );
            Ok((
                StatusCode::ACCEPTED,
                Json(json!({ "job": job, "commit": sha })),
            )
                .into_response())
        }
        Err(r) => Err(refuse(
            "refused",
            one.as_deref(),
            json!({ "dry_run": dry_run, "commit": sha, "courses": names, "reason": r.to_string() }),
            refusal(&server, &r),
        )),
    }
}
