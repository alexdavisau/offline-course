//! Local HTTP app: router, identity seam, Host/Origin guard and embedded assets.

use std::sync::{Arc, RwLock};

use axum::extract::{Request, State};
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode, Uri};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use rust_embed::RustEmbed;
use serde_json::json;

use crate::diag::Diagnostic;
use crate::module::Module;
use crate::progress::{Learner, ProgressStore};
use crate::workspace::Workspace;

pub mod api;
mod pty;
mod theme;

/// One load of the modules directory: what loaded and what did not.
pub struct ModuleSet {
    pub modules: Vec<Module>,
    pub load_errors: Vec<Diagnostic>,
}

/// The swappable module set. A request takes one [`snapshot`](Self::snapshot)
/// and uses it throughout, so a reload never changes a request midway.
pub struct SharedModules(RwLock<Arc<ModuleSet>>);

impl SharedModules {
    pub fn new(modules: Vec<Module>, load_errors: Vec<Diagnostic>) -> Self {
        Self(RwLock::new(Arc::new(ModuleSet {
            modules,
            load_errors,
        })))
    }

    /// A cheap clone of the current set.
    pub fn snapshot(&self) -> Arc<ModuleSet> {
        // The lock guards a single pointer; a poisoned lock still holds a valid one.
        self.0.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn swap(&self, modules: Vec<Module>, load_errors: Vec<Diagnostic>) {
        let new = Arc::new(ModuleSet {
            modules,
            load_errors,
        });
        *self.0.write().unwrap_or_else(|e| e.into_inner()) = new;
    }
}

#[derive(Clone)]
pub struct AppState {
    pub modules: Arc<SharedModules>,
    /// Locks internally; no outer Mutex needed.
    pub store: Arc<ProgressStore>,
    pub workspace: Arc<Workspace>,
    pub device_id: String,
    pub port: u16,
    /// Where progress, workspaces, `config.toml` and user themes live.
    pub data_dir: std::path::PathBuf,
}

#[derive(RustEmbed)]
#[folder = "web/"]
struct Assets;

/// The identity seam (design §3.5). In the local role there is one learner;
/// a login-based role replaces only this function. `Ok(None)` means first run;
/// a store failure is an error, never mistaken for "no learner".
pub fn resolve_learner(state: &AppState, _headers: &HeaderMap) -> anyhow::Result<Option<Learner>> {
    Ok(state.store.learners()?.into_iter().next())
}

/// All routes, API and assets alike, sit behind the Host/Origin guard.
/// Every route must be added before the `.layer(guard)` call below: routes
/// added after it are not guarded.
pub fn app(state: AppState) -> Router {
    api::routes()
        .merge(theme::routes())
        .route("/api/pty/{id}/{key}", get(pty::session))
        .fallback(assets)
        .layer(middleware::from_fn_with_state(state.clone(), guard))
        .with_state(state)
}

/// An error rendered as JSON `{"error": ...}` with its status.
pub(crate) struct ApiError {
    status: StatusCode,
    message: String,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(json!({ "error": self.message }))).into_response()
    }
}

pub(crate) fn error(status: StatusCode, message: impl Into<String>) -> ApiError {
    ApiError {
        status,
        message: message.into(),
    }
}

fn allowed(value: Option<&str>, port: u16, scheme: &str) -> bool {
    value.is_some_and(|v| {
        v == format!("{scheme}127.0.0.1:{port}") || v == format!("{scheme}localhost:{port}")
    })
}

/// Runs [`check_request`] and marks every response, rejections included,
/// as never frameable (clickjacking) and never content-sniffed. Framing is
/// forbidden by header because `frame-ancestors` is ignored in a meta CSP.
async fn guard(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let mut res = match check_request(&state, &req) {
        Ok(()) => next.run(req).await,
        Err(e) => e.into_response(),
    };
    let h = res.headers_mut();
    h.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    h.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static("frame-ancestors 'none'"),
    );
    h.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    res
}

/// Blocks DNS rebinding (foreign Host) and cross-site requests (foreign Origin).
fn check_request(state: &AppState, req: &Request) -> Result<(), ApiError> {
    let headers = req.headers();
    let host = headers.get(header::HOST).and_then(|v| v.to_str().ok());
    if !allowed(host, state.port, "") {
        return Err(error(StatusCode::FORBIDDEN, "forbidden host"));
    }
    // Fail closed: state-changing methods and WebSocket upgrades must carry an
    // allowed Origin; a missing one (or `null`) is rejected, not trusted.
    let is_upgrade = headers
        .get(header::UPGRADE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.eq_ignore_ascii_case("websocket"));
    let needs_origin = !matches!(*req.method(), Method::GET | Method::HEAD) || is_upgrade;
    match headers.get(header::ORIGIN) {
        Some(origin) if !allowed(origin.to_str().ok(), state.port, "http://") => {
            return Err(error(StatusCode::FORBIDDEN, "forbidden origin"));
        }
        None if needs_origin => {
            return Err(error(StatusCode::FORBIDDEN, "missing origin"));
        }
        _ => {}
    }
    Ok(())
}

fn content_type(path: &str) -> &'static str {
    match path.rsplit_once('.').map(|(_, ext)| ext) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") | Some("mjs") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json") => "application/json",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("ico") => "image/x-icon",
        Some("woff2") => "font/woff2",
        Some("txt") => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

/// Embedded `web/` files; unknown non-API paths get `index.html` (client-side routing).
async fn assets(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    // Unmatched theme-asset paths are 404s, never the SPA shell.
    if path.starts_with("theme-assets/") {
        return theme::not_found();
    }
    if path == "module-assets" || path.starts_with("module-assets/") {
        return api::no_asset();
    }
    if path == "api" || path.starts_with("api/") {
        return error(StatusCode::NOT_FOUND, "no such endpoint").into_response();
    }
    let (name, file) = match Assets::get(path).filter(|_| !path.is_empty()) {
        Some(f) => (path, f),
        None => match Assets::get("index.html") {
            Some(f) => ("index.html", f),
            None => return error(StatusCode::NOT_FOUND, "frontend not built").into_response(),
        },
    };
    (
        [(header::CONTENT_TYPE, content_type(name))],
        file.data.into_owned(),
    )
        .into_response()
}
