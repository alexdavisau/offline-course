//! Theme routes: `/theme.css`, `/theme-assets/...` and `/api/theme`.

use axum::extract::{Path, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::json;

use super::{error, AppState};
use crate::theme::{render_css, valid_font_file, ThemeStore};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/theme.css", get(css))
        .route("/api/theme", get(active))
        .route("/theme-assets/{name}/logo", get(logo))
        .route("/theme-assets/{name}/fonts/{file}", get(font))
}

async fn css(State(s): State<AppState>) -> Response {
    let t = ThemeStore::new(&s.data_dir).active();
    (
        [
            (header::CONTENT_TYPE, "text/css; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        render_css(&t),
    )
        .into_response()
}

async fn active(State(s): State<AppState>) -> Response {
    let t = ThemeStore::new(&s.data_dir).active();
    let logo_url = t
        .logo
        .as_ref()
        .map(|_| format!("/theme-assets/{}/logo", t.name));
    Json(json!({
        "name": t.name,
        "display_name": t.display_name,
        "game": t.game,
        "mode": t.mode,
        "logo_url": logo_url,
    }))
    .into_response()
}

fn served(bytes: std::io::Result<Vec<u8>>, content_type: &'static str) -> Response {
    match bytes {
        Ok(b) => (
            [
                (header::CONTENT_TYPE, content_type),
                (header::CACHE_CONTROL, "no-cache"),
            ],
            b,
        )
            .into_response(),
        Err(_) => not_found(),
    }
}

pub(super) fn not_found() -> Response {
    error(StatusCode::NOT_FOUND, "no such theme asset").into_response()
}

async fn logo(State(s): State<AppState>, Path(name): Path<String>) -> Response {
    let store = ThemeStore::new(&s.data_dir);
    for (file, ct) in [("logo.png", "image/png"), ("logo.webp", "image/webp")] {
        if let Some(p) = store.asset_path(&name, file) {
            return served(std::fs::read(p), ct);
        }
    }
    not_found()
}

async fn font(State(s): State<AppState>, Path((name, file)): Path<(String, String)>) -> Response {
    if !valid_font_file(&file) {
        return not_found();
    }
    match ThemeStore::new(&s.data_dir).asset_path(&name, &format!("fonts/{file}")) {
        Some(p) => served(std::fs::read(p), "font/woff2"),
        None => not_found(),
    }
}
