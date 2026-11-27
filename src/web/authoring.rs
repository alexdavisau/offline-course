//! The authoring reference and the starter module for the course
//! management screens (Plan 2e Task 9), both from the `docs/AUTHORING.md`
//! built into the binary ([`crate::courses::starter`]). Mounted twice, one
//! handler each: with the course routes (`roles::COURSE_ROUTES`, admins and
//! facilitators, server role only; kept for older clients) and as
//! [`help_routes`], for every signed-in person and the local app. Neither
//! reads any state.

use std::sync::LazyLock;

use axum::http::header;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{json, Value};

use super::api::render_with_toc;
use super::AppState;
use crate::courses::starter;

/// `GET /api/help/authoring` and `GET /api/help/starter.zip`: the same
/// content as the `/api/manage/...` pair, for anyone signed in (the guide is
/// public documentation, the starter a template with no data in it). On the
/// server the session layer covers them; the local app has no sign-in.
pub(super) fn help_routes() -> Router<AppState> {
    Router::new()
        .route("/api/help/authoring", get(authoring))
        .route("/api/help/starter.zip", get(starter_zip))
}

/// `GET /api/manage/starter.zip`: the starter module, `example-course/…`.
pub(super) async fn starter_zip() -> Response {
    static ZIP: LazyLock<Vec<u8>> = LazyLock::new(starter::zip);
    (
        [
            (header::CONTENT_TYPE, "application/zip"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"example-course.zip\"",
            ),
        ],
        ZIP.as_slice(),
    )
        .into_response()
}

/// `GET /api/manage/authoring`: `{html, toc: [{id, title, level}]}`, the
/// reference rendered as lessons are (raw HTML as text, only `https:`,
/// `http:` and `mailto:` links), with heading ids and images as alt text.
/// The starter markers are for the extractor, so they're left out (one
/// inside a code fence is text and stays).
pub(super) async fn authoring() -> Json<Value> {
    static DOC: LazyLock<Value> = LazyLock::new(|| {
        let (html, toc) = render_with_toc(&starter::without_markers(starter::AUTHORING));
        json!({ "html": html, "toc": toc })
    });
    Json(DOC.clone())
}
