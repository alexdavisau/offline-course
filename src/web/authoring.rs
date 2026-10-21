//! The authoring reference and the starter module for the course
//! management screens (Plan 2e Task 9), both from the `docs/AUTHORING.md`
//! built into the binary ([`crate::courses::starter`]). Mounted with the
//! course routes (`roles::COURSE_ROUTES`): admins and facilitators, server
//! role only. Neither reads any state.

use std::sync::LazyLock;

use axum::http::header;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::{json, Value};

use super::api::render_with_toc;
use crate::courses::starter;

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
/// `http:` and `mailto:` links), with heading ids. The starter markers are
/// for the extractor, so they're left out.
pub(super) async fn authoring() -> Json<Value> {
    static DOC: LazyLock<Value> = LazyLock::new(|| {
        let md: String = starter::AUTHORING
            .lines()
            .filter(|l| starter::marker(l).is_none())
            .flat_map(|l| [l, "\n"])
            .collect();
        let (html, toc) = render_with_toc(&md, starter::FOLDER);
        json!({ "html": html, "toc": toc })
    });
    Json(DOC.clone())
}
