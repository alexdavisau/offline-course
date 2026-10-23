//! Manage → Insights on the web (Plan 2g Task 7, Analytics_Design §3.7):
//! the four tables as JSON or CSV, and Refresh. Mounted from
//! `roles::course_handlers`, behind the admin or facilitator role, server
//! role only. Facilitators see every course, whatever
//! `--facilitator-course-scope` says (§3.1): reading has only ever needed
//! the role.
//!
//! Each GET awaits the one cached computation
//! ([`InsightsCache::get`](crate::insights::cache::InsightsCache::get))
//! and slices a view of it under the request's filters: nothing is
//! recomputed per request, and every view carries the facts' own `meta`.
//! A read or compute failure is a 500 with the fixed message (the cache
//! logs the cause), never an empty table.
//!
//! **Query:** `include_disabled=true` and `include_staff=true` (anything
//! else is false); `format=csv` for the table as CSV (`format=json`, or
//! none, for JSON; any other value is 400); `course=` on People;
//! `part=figures|reasons|stuck` on a lesson's CSV (one table per file).
//!
//! **CSV export** is logged in `cm_log` (OD-10: the People CSV is personal
//! data leaving the server) **before** the body is returned.
//! A row that can't be written refuses the export with a 500 and sends
//! nothing (D3). The row names the table, the filters and the row count,
//! never a row.

use std::collections::HashMap;
use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::{header, Method, StatusCode};
use axum::response::IntoResponse;
use axum::routing::{get, post, MethodRouter};
use axum::{Extension, Json};
use serde::Serialize;
use serde_json::json;

use super::api::INTERNAL_FAILURE;
use super::courses::{audit, audit_line, stores, ApiResult};
use super::{error, ApiError, AppState};
use crate::accounts::User;
use crate::courses::LogEntry;
use crate::insights::cache::InsightsError;
use crate::insights::csv::{self, Csv, LessonPart};
use crate::insights::views::{courses_view, funnel_view, lesson_view, people_view};
use crate::insights::{Facts, Filter};

/// The Insights routes, for `courses::handlers`.
pub(super) fn handlers() -> Vec<(Method, &'static str, MethodRouter<AppState>)> {
    vec![
        (Method::GET, "/api/manage/insights/courses", get(courses)),
        (
            Method::GET,
            "/api/manage/insights/courses/{id}",
            get(funnel),
        ),
        (
            Method::GET,
            "/api/manage/insights/courses/{id}/lessons/{key}",
            get(lesson),
        ),
        (Method::GET, "/api/manage/insights/people", get(people)),
        (Method::POST, "/api/manage/insights/refresh", post(refresh)),
    ]
}

/// What a GET asks for: whom to count, and in which format.
struct Ask {
    filter: Filter,
    csv: bool,
}

/// The query's flags (`true` only when the value is exactly `true`) and
/// format. `course` is People's alone; the other routes ignore it.
fn ask(q: &HashMap<String, String>) -> Result<Ask, ApiError> {
    let flag = |k: &str| q.get(k).is_some_and(|v| v == "true");
    let csv = match q.get("format").map(String::as_str) {
        None | Some("json") => false,
        Some("csv") => true,
        Some(_) => {
            return Err(error(
                StatusCode::BAD_REQUEST,
                "format is csv, or json (the default)",
            ))
        }
    };
    Ok(Ask {
        filter: Filter {
            include_disabled: flag("include_disabled"),
            include_staff: flag("include_staff"),
            course: None,
        },
        csv,
    })
}

fn failed() -> ApiError {
    error(StatusCode::INTERNAL_SERVER_ERROR, INTERNAL_FAILURE)
}

fn no_course(id: &str) -> ApiError {
    error(StatusCode::NOT_FOUND, format!("no course {id:?}"))
}

/// The cached facts, computed if they aren't fresh. A failure is the
/// fixed 500; the cache has logged why.
async fn facts(state: &AppState) -> Result<Arc<Facts>, ApiError> {
    let server = state
        .server
        .as_ref()
        .ok_or_else(|| error(StatusCode::NOT_FOUND, "no such endpoint"))?;
    server.insights.get(state).await.map_err(|_| failed())
}

/// The view as JSON, or (`ask.csv`) its table as an export of `table`.
fn answer<V: Serialize>(
    state: &AppState,
    actor: &User,
    ask: &Ask,
    table: &str,
    course: Option<&str>,
    view: &V,
    as_csv: impl FnOnce(&V) -> Csv,
) -> ApiResult {
    if !ask.csv {
        return Ok(Json(view).into_response());
    }
    export(state, actor, table, course, &ask.filter, as_csv(view))
}

/// Logs the export, then sends it (D3: unlogged, it isn't sent).
///
/// The export is a GET (§3.7), so the log row it writes is
/// CSRF-forgeable: GETs skip the guard's Origin check, and a cross-site
/// page can make a signed-in manager's browser request one. That forges
/// only a log row; it leaks nothing, because no other site can read the
/// answer (there is no CORS), and the export changes no state.
fn export(
    state: &AppState,
    actor: &User,
    table: &str,
    course: Option<&str>,
    filter: &Filter,
    t: Csv,
) -> ApiResult {
    let (server, store) = stores(state)?;
    let entry = LogEntry {
        actor: Some(&actor.id),
        action: "insights_export",
        course_id: course,
        source_id: None,
        outcome: "ok",
        data: json!({
            "table": table,
            "filters": {
                "include_disabled": filter.include_disabled,
                "include_staff": filter.include_staff,
                "course": filter.course,
            },
            "rows": t.rows,
        }),
    };
    if let Err(e) = store.append_log(&entry) {
        (server.log)(format!(
            "insights: the {table} export wasn't logged, so it wasn't sent: {e}"
        ));
        return Err(failed());
    }
    audit_line(&server, actor, "insights_export", table, "ok");
    Ok((
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8".to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"insights-{table}.csv\""),
            ),
        ],
        t.text,
    )
        .into_response())
}

/// `GET /api/manage/insights/courses`: the Courses table.
async fn courses(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    Query(q): Query<HashMap<String, String>>,
) -> ApiResult {
    let ask = ask(&q)?;
    let f = facts(&state).await?;
    let view = courses_view(&f, &ask.filter);
    answer(
        &state,
        &actor,
        &ask,
        "courses",
        None,
        &view,
        csv::courses_table,
    )
}

/// `GET /api/manage/insights/courses/{id}`: the course's funnel; 404 when
/// it isn't loaded.
async fn funnel(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> ApiResult {
    let ask = ask(&q)?;
    let f = facts(&state).await?;
    let view = funnel_view(&f, &id, &ask.filter).ok_or_else(|| no_course(&id))?;
    answer(
        &state,
        &actor,
        &ask,
        "funnel",
        Some(&id),
        &view,
        csv::funnel_table,
    )
}

/// `GET /api/manage/insights/courses/{id}/lessons/{key}`: one lesson's
/// detail. As CSV, `?part=figures|reasons|stuck` picks one of its three
/// tables (figures by default; any other part is 400), sent as
/// `insights-lesson-<part>.csv` and logged as table `lesson-<part>`.
/// 404 for a course that isn't loaded or a lesson its active version
/// doesn't have.
async fn lesson(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    Path((id, key)): Path<(String, String)>,
    Query(q): Query<HashMap<String, String>>,
) -> ApiResult {
    let ask = ask(&q)?;
    // One table per file: `part` picks which (figures by default).
    let part = match q.get("part").map(String::as_str) {
        None => LessonPart::Figures,
        Some(p) => LessonPart::parse(p).ok_or_else(|| {
            error(
                StatusCode::BAD_REQUEST,
                "part is figures (the default), reasons or stuck",
            )
        })?,
    };
    let f = facts(&state).await?;
    if !f.courses.iter().any(|c| c.id == id) {
        return Err(no_course(&id));
    }
    let view = lesson_view(&f, &id, &key, &ask.filter).ok_or_else(|| {
        error(
            StatusCode::NOT_FOUND,
            format!("no lesson {key:?} in course {id:?}"),
        )
    })?;
    let table = format!("lesson-{}", part.as_str());
    answer(&state, &actor, &ask, &table, Some(&id), &view, |v| {
        csv::lesson_table(v, part)
    })
}

/// `GET /api/manage/insights/people[?course=]`: the People table, of one
/// loaded course's starters and assignees with `course` (404 when it
/// isn't loaded).
async fn people(
    State(state): State<AppState>,
    Extension(actor): Extension<User>,
    Query(q): Query<HashMap<String, String>>,
) -> ApiResult {
    let mut ask = ask(&q)?;
    ask.filter.course = q.get("course").filter(|c| !c.is_empty()).cloned();
    let f = facts(&state).await?;
    if let Some(id) = &ask.filter.course {
        if !f.courses.iter().any(|c| &c.id == id) {
            return Err(no_course(id));
        }
    }
    let view = people_view(&f, &ask.filter);
    let course = ask.filter.course.clone();
    answer(
        &state,
        &actor,
        &ask,
        "people",
        course.as_deref(),
        &view,
        csv::people_table,
    )
}

/// `POST /api/manage/insights/refresh`: recomputes now, 200
/// `{computed_at}`; 429 `{error}` with `Retry-After` within
/// [`REFRESH_MIN_GAP`](crate::insights::REFRESH_MIN_GAP) seconds of the
/// last refresh. Audited in `cm_log` as `insights_refresh`, whatever the
/// outcome.
async fn refresh(State(state): State<AppState>, Extension(actor): Extension<User>) -> ApiResult {
    let (server, store) = stores(&state)?;
    let result = server.insights.refresh(&state).await;
    let outcome = match &result {
        Ok(_) => "ok",
        Err(InsightsError::TooSoon { .. }) => "too_soon",
        Err(InsightsError::Failed) => "failed",
    };
    audit(
        &server,
        &store,
        &actor,
        "insights_refresh",
        None,
        "insights",
        outcome,
        json!({}),
    );
    match result {
        Ok(f) => Ok(Json(json!({ "computed_at": f.computed_at })).into_response()),
        Err(e @ InsightsError::TooSoon { retry_after }) => {
            Err(error(StatusCode::TOO_MANY_REQUESTS, e.to_string())
                .retry_after(u64::try_from(retry_after).unwrap_or(1).max(1)))
        }
        Err(InsightsError::Failed) => Err(failed()),
    }
}
