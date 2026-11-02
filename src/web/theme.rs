//! Theme routes: `/theme.css`, `/theme-assets/...`, `/api/theme` and the
//! `/api/themes` configurator API (list, get, preview, save, activate,
//! logo and font uploads, export and import).

use axum::body::Bytes;
use axum::extract::rejection::JsonRejection;
use axum::extract::{DefaultBodyLimit, FromRequest, Path, Request, State};
use axum::http::{header, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put, MethodRouter};
use axum::{Json, Router};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::json;

use super::{error, ApiError, AppState};
use crate::theme::{
    builtin_families, contrast_warnings, render_css, valid_font_file, StoreError, ThemeExport,
    ThemeStore, MAX_FONT_BYTES, MAX_LOGO_BYTES,
};

/// theme.toml is capped at 64 KB; JSON escaping can grow it, so allow double.
const TOML_BODY_LIMIT: usize = 128 * 1024;
/// TOML, a 512 KB logo and six 1 MB fonts, base64-encoded (4/3), with slack.
const IMPORT_BODY_LIMIT: usize = 9 * 1024 * 1024;

/// Reading the active theme and the theme list needs no session: the
/// sign-in page is themed too.
pub fn public_routes() -> Router<AppState> {
    Router::new()
        .route("/theme.css", get(css))
        .route("/api/theme", get(active))
        .route("/theme-assets/{name}/logo", get(logo))
        .route("/theme-assets/{name}/fonts/{file}", get(font))
        .route("/api/themes", get(list))
        .route("/api/themes/{name}", get(theme))
}

/// Changing themes: admin only in the server role, mounted from
/// `roles::admin_handlers`. Each body limit is enforced while the body
/// streams in, before it is buffered.
pub(super) fn admin_handlers() -> Vec<(Method, &'static str, MethodRouter<AppState>)> {
    let toml_limit = || DefaultBodyLimit::max(TOML_BODY_LIMIT);
    vec![
        (
            Method::PUT,
            "/api/themes/{name}",
            put(save).layer(toml_limit()),
        ),
        (
            Method::POST,
            "/api/themes/active",
            post(activate).layer(toml_limit()),
        ),
        (
            Method::POST,
            "/api/themes/import",
            post(import).layer(DefaultBodyLimit::max(IMPORT_BODY_LIMIT)),
        ),
        (
            Method::PUT,
            "/api/themes/{name}/logo",
            put(upload_logo).layer(DefaultBodyLimit::max(MAX_LOGO_BYTES)),
        ),
        (
            Method::PUT,
            "/api/themes/{name}/fonts/{file}",
            put(upload_font).layer(DefaultBodyLimit::max(MAX_FONT_BYTES)),
        ),
        (
            Method::POST,
            "/api/themes/{name}/duplicate",
            post(duplicate).layer(toml_limit()),
        ),
        (
            Method::POST,
            "/api/themes/{name}/preview",
            post(preview).layer(toml_limit()),
        ),
        (Method::GET, "/api/themes/{name}/export", get(export)),
    ]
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
    let store = ThemeStore::new(&s.data_dir);
    let t = store.active();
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
        "builtin": ThemeStore::is_builtin(&t.name),
        "app_name": store.app_name(),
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

// ---- configurator API -----------------------------------------------------

type ApiResult = Result<Response, ApiError>;

fn store_error(e: StoreError) -> ApiError {
    let status = match &e {
        StoreError::Builtin(_) | StoreError::Exists(_) => StatusCode::CONFLICT,
        StoreError::NotFound(_) => StatusCode::NOT_FOUND,
        StoreError::Invalid(_) | StoreError::Rejected(_) => StatusCode::BAD_REQUEST,
        StoreError::TooLarge(_) => StatusCode::PAYLOAD_TOO_LARGE,
        StoreError::Io(_) => StatusCode::INTERNAL_SERVER_ERROR,
    };
    error(status, e.to_string())
}

/// A save or import that failed validation: 400 with each diagnostic.
fn invalid(diagnostics: Vec<String>) -> Response {
    (
        StatusCode::BAD_REQUEST,
        Json(json!({ "error": "the theme has problems", "diagnostics": diagnostics })),
    )
        .into_response()
}

fn store_response(e: StoreError) -> Response {
    match e {
        StoreError::Invalid(d) => invalid(d),
        e => store_error(e).into_response(),
    }
}

/// A JSON body whose rejections (bad JSON, missing fields, too large) come
/// back as `{"error": ...}` like every other API error, not plain text.
struct Body<T>(T);

impl<S: Send + Sync, T: DeserializeOwned> FromRequest<S> for Body<T> {
    type Rejection = ApiError;

    async fn from_request(req: Request, state: &S) -> Result<Self, ApiError> {
        match Json::<T>::from_request(req, state).await {
            Ok(Json(v)) => Ok(Body(v)),
            Err(e) => Err(json_rejection(e)),
        }
    }
}

fn json_rejection(e: JsonRejection) -> ApiError {
    error(e.status(), e.body_text())
}

fn logo_url(store: &ThemeStore, name: &str) -> Option<String> {
    store
        .get(name)
        .ok()
        .and_then(|t| t.logo)
        .map(|_| format!("/theme-assets/{name}/logo"))
}

async fn list(State(s): State<AppState>) -> Response {
    let store = ThemeStore::new(&s.data_dir);
    let active = store.active().name;
    let items: Vec<_> = store
        .list()
        .into_iter()
        .map(|t| {
            json!({
                "name": t.name,
                "display_name": t.display_name,
                "builtin": t.builtin,
                "active": t.name == active,
                "error": t.error,
            })
        })
        .collect();
    Json(items).into_response()
}

async fn theme(State(s): State<AppState>, Path(name): Path<String>) -> ApiResult {
    let store = ThemeStore::new(&s.data_dir);
    let toml = store
        .source(&name)
        .map_err(|_| error(StatusCode::NOT_FOUND, format!("no theme called {name}")))?;
    let t = match store.get(&name) {
        Ok(t) => t,
        // A broken theme still answers with its diagnostics, one per line,
        // so the configurator can show them beside the picker.
        Err(e) => {
            let diagnostics = store
                .check(&name, &toml)
                .err()
                .unwrap_or_else(|| vec![e.to_string()]);
            let body = json!({ "error": e.to_string(), "diagnostics": diagnostics });
            return Ok((StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response());
        }
    };
    Ok(Json(json!({
        "toml": toml,
        "theme": t,
        "builtin": ThemeStore::is_builtin(&name),
        "active": store.active().name == name,
        "logo_url": logo_url(&store, &name),
        "families": builtin_families(),
    }))
    .into_response())
}

#[derive(Deserialize)]
struct TomlBody {
    toml: String,
}

async fn preview(
    State(s): State<AppState>,
    Path(name): Path<String>,
    Body(b): Body<TomlBody>,
) -> Response {
    let body = match ThemeStore::new(&s.data_dir).check(&name, &b.toml) {
        Ok(t) => json!({
            "ok": true,
            "diagnostics": [],
            "warnings": contrast_warnings(&t),
            "css": render_css(&t),
        }),
        Err(d) => json!({ "ok": false, "diagnostics": d, "warnings": [], "css": "" }),
    };
    Json(body).into_response()
}

async fn save(
    State(s): State<AppState>,
    Path(name): Path<String>,
    Body(b): Body<TomlBody>,
) -> ApiResult {
    Ok(match ThemeStore::new(&s.data_dir).save(&name, &b.toml) {
        Ok(t) => Json(json!({ "name": t.name, "warnings": contrast_warnings(&t) })).into_response(),
        Err(e) => store_response(e),
    })
}

#[derive(Deserialize)]
struct NameBody {
    name: String,
}

async fn activate(State(s): State<AppState>, Body(b): Body<NameBody>) -> ApiResult {
    let store = ThemeStore::new(&s.data_dir);
    if !store.list().iter().any(|t| t.name == b.name) {
        return Err(error(
            StatusCode::NOT_FOUND,
            format!("no theme called {}", b.name),
        ));
    }
    store
        .set_active(&b.name)
        .map_err(|e| error(StatusCode::BAD_REQUEST, format!("{e:#}")))?;
    Ok(Json(json!({ "name": b.name })).into_response())
}

async fn upload_logo(
    State(s): State<AppState>,
    Path(name): Path<String>,
    body: Bytes,
) -> ApiResult {
    let store = ThemeStore::new(&s.data_dir);
    store.upload_logo(&name, &body).map_err(store_error)?;
    Ok(Json(json!({ "logo_url": logo_url(&store, &name) })).into_response())
}

async fn upload_font(
    State(s): State<AppState>,
    Path((name, file)): Path<(String, String)>,
    body: Bytes,
) -> ApiResult {
    ThemeStore::new(&s.data_dir)
        .upload_font(&name, &file, &body)
        .map_err(store_error)?;
    Ok(Json(json!({ "font": format!("fonts/{file}") })).into_response())
}

async fn export(State(s): State<AppState>, Path(name): Path<String>) -> ApiResult {
    let doc = ThemeStore::new(&s.data_dir)
        .export(&name)
        .map_err(store_error)?;
    let disposition = format!("attachment; filename=\"{name}.theme.json\"");
    Ok(([(header::CONTENT_DISPOSITION, disposition)], Json(doc)).into_response())
}

async fn import(State(s): State<AppState>, Body(doc): Body<ThemeExport>) -> ApiResult {
    Ok(match ThemeStore::new(&s.data_dir).import(&doc) {
        Ok(t) => Json(json!({ "name": t.name })).into_response(),
        Err(e) => store_response(e),
    })
}

#[derive(Deserialize)]
struct DuplicateBody {
    new_name: String,
}

async fn duplicate(
    State(s): State<AppState>,
    Path(name): Path<String>,
    Body(b): Body<DuplicateBody>,
) -> ApiResult {
    Ok(
        match ThemeStore::new(&s.data_dir).duplicate(&name, &b.new_name) {
            Ok(t) => Json(json!({ "name": t.name })).into_response(),
            Err(e) => store_response(e),
        },
    )
}
