//! The HTTP app for both roles: router, identity seam, Host/Origin guard and
//! embedded assets.

use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use anyhow::Context;

use axum::extract::{Request, State};
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode, Uri};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use rust_embed::RustEmbed;
use serde_json::json;

use crate::diag::Diagnostic;
use crate::module::Module;
use crate::progress::{Learner, ProgressStore};
use crate::server::{ServerConfig, ServerHooks, ServerState};
use crate::sync::client::SyncClient;
use crate::work_store::WorkStore;
use crate::workspace::Workspace;

pub mod api;
mod assigned;
pub mod auth;
mod authoring;
pub mod client_ip;
mod courses;
mod downloads;
mod event;
mod facilitator;
mod groups;
mod health;
pub use health::APP_MARKER;
mod insights;
pub(crate) mod leaderboard;
mod offline;
pub use offline::{
    replay_loaded, replay_logged, replay_saved, MAX_ANSWERS_BYTES, MAX_CHANGES, MAX_GIVEN_BYTES,
};
mod prefs;
#[cfg(feature = "local")]
mod pty;
pub mod roles;
mod sources;
mod sync;
pub mod sync_client;
mod theme;
mod trust;
mod updates;
mod users;

/// One load of the modules directory: what loaded and what did not.
pub struct ModuleSet {
    pub modules: Vec<Module>,
    pub load_errors: Vec<Diagnostic>,
}

/// Where a reload reads from.
#[derive(Clone, Debug)]
pub enum LibrarySource {
    /// The local app: the modules folder and the downloads in
    /// `{data}/modules` when `data_dir` is given
    /// ([`crate::module::load_library`]).
    Local {
        modules_dir: PathBuf,
        data_dir: Option<PathBuf>,
    },
    /// The server (Plan 2e): the `--modules` folder when one is given
    /// (none on the deployed server, Plan 2e.1), then each imported
    /// course's active version from `{data}/courses`, as `courses` records
    /// it ([`crate::module::load_server_library`]).
    Server {
        modules_dir: Option<PathBuf>,
        data_dir: PathBuf,
        courses: Arc<crate::courses::CourseStore>,
    },
}

impl LibrarySource {
    /// Blocking: file and database reads.
    pub fn load(&self) -> crate::module::Library {
        match self {
            LibrarySource::Local {
                modules_dir,
                data_dir,
            } => crate::module::load_library(modules_dir, data_dir.as_deref()),
            LibrarySource::Server {
                modules_dir,
                data_dir,
                courses,
            } => {
                let courses_dir = crate::module::courses_dir(data_dir);
                match courses.active_map() {
                    Ok(active) => crate::module::load_server_library(
                        modules_dir.as_deref(),
                        &courses_dir,
                        &active,
                    ),
                    // The `--modules` folder still loads; the imports are reported.
                    Err(e) => {
                        let mut lib = crate::module::load_server_library(
                            modules_dir.as_deref(),
                            &courses_dir,
                            &Default::default(),
                        );
                        lib.errors.push(Diagnostic {
                            file: courses_dir,
                            line: None,
                            message: format!(
                                "cannot read the imported courses, so none loaded: {e}"
                            ),
                        });
                        lib
                    }
                }
            }
        }
    }
}

/// The swappable module set. A request takes one [`snapshot`](Self::snapshot)
/// and uses it throughout, so a reload never changes a request midway.
pub struct SharedModules {
    set: RwLock<Arc<ModuleSet>>,
    source: Option<LibrarySource>,
    /// Held across a reload's load and swap, so reloads run one at a time
    /// and the last to finish read the newest state: two interleaved
    /// reloads can't leave the older load swapped in.
    reloading: std::sync::Mutex<()>,
    /// `false` only between [`pending`](Self::pending) and the first swap:
    /// routes that read the courses wait on it ([`wait_loaded`](Self::wait_loaded)).
    loaded: tokio::sync::watch::Sender<bool>,
}

impl SharedModules {
    pub fn new(modules: Vec<Module>, load_errors: Vec<Diagnostic>) -> Self {
        Self {
            set: RwLock::new(Arc::new(ModuleSet {
                modules,
                load_errors,
            })),
            source: None,
            reloading: std::sync::Mutex::new(()),
            loaded: tokio::sync::watch::Sender::new(true),
        }
    }

    /// Loads `source` now, and again on every [`reload`](Self::reload).
    /// Returns the set and the first load's notes (older downloads kept).
    pub fn library(source: LibrarySource) -> (Self, Vec<Diagnostic>) {
        let lib = source.load();
        let mut set = Self::new(lib.modules, lib.errors);
        set.source = Some(source);
        (set, lib.notes)
    }

    /// An empty set that will read `source`, not loaded yet: the local app
    /// listens first and loads with [`load_first`](Self::load_first), so its
    /// window can say "Loading courses…" instead of staying blank.
    pub fn pending(source: LibrarySource) -> Self {
        let set = Self::new(vec![], vec![]);
        set.loaded.send_replace(false);
        Self {
            source: Some(source),
            ..set
        }
    }

    /// The first load of a [`pending`](Self::pending) set: loads, swaps it
    /// in and returns the load's notes (older downloads kept). Blocking:
    /// file reads.
    pub fn load_first(&self) -> Vec<Diagnostic> {
        let mut notes = Vec::new();
        if let Some(src) = &self.source {
            let _one_at_a_time = self.reloading.lock().unwrap_or_else(|e| e.into_inner());
            let lib = src.load();
            notes = lib.notes;
            self.swap(lib.modules, lib.errors);
        }
        notes
    }

    /// Whether a set has been swapped in (always, except while a
    /// [`pending`](Self::pending) set waits for its first load).
    pub fn is_loaded(&self) -> bool {
        *self.loaded.borrow()
    }

    /// Returns once [`is_loaded`](Self::is_loaded) is true.
    pub async fn wait_loaded(&self) {
        let mut seen = self.loaded.subscribe();
        // The sender lives as long as `self`, so this never errors.
        let _ = seen.wait_for(|loaded| *loaded).await;
    }

    /// Where reloads read from, if anywhere.
    pub fn source(&self) -> Option<&LibrarySource> {
        self.source.as_ref()
    }

    /// Loads the source again and swaps it in (a no-op without one), one
    /// reload at a time, each reading the source as it is when it starts.
    /// Blocking: file reads. From async code use
    /// [`reload_off_workers`](Self::reload_off_workers).
    pub fn reload(&self) {
        self.reload_pausing_before_swap(|| {});
    }

    /// [`reload`](Self::reload), calling `pause` between the load and the
    /// swap. Tests only: it holds a reload open to show that a second one
    /// waits for it.
    #[doc(hidden)]
    pub fn reload_pausing_before_swap(&self, pause: impl FnOnce()) {
        if let Some(src) = &self.source {
            let _one_at_a_time = self.reloading.lock().unwrap_or_else(|e| e.into_inner());
            let lib = src.load();
            pause();
            self.swap(lib.modules, lib.errors);
        }
    }

    /// [`reload`](Self::reload) inside `spawn_blocking`, so a reload's file
    /// reads never hold an async worker.
    pub async fn reload_off_workers(self: &Arc<Self>) -> Result<(), tokio::task::JoinError> {
        let me = self.clone();
        tokio::task::spawn_blocking(move || me.reload()).await
    }

    /// A cheap clone of the current set.
    pub fn snapshot(&self) -> Arc<ModuleSet> {
        // The lock guards a single pointer; a poisoned lock still holds a valid one.
        self.set.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn swap(&self, modules: Vec<Module>, load_errors: Vec<Diagnostic>) {
        let new = Arc::new(ModuleSet {
            modules,
            load_errors,
        });
        *self.set.write().unwrap_or_else(|e| e.into_inner()) = new;
        self.loaded.send_replace(true);
    }
}

/// Which app this process is: the single-learner local app, or the shared
/// server that never runs learner code (design §3.5–3.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppRole {
    Local,
    Server,
}

impl AppRole {
    pub fn as_str(self) -> &'static str {
        match self {
            AppRole::Local => "local",
            AppRole::Server => "server",
        }
    }
}

/// The local app's built-in Python for [`AppState::local`]: `None` when it
/// has none, and always in a build without both the `local` and `sandbox`
/// features, which has none to give.
#[cfg(all(feature = "local", feature = "sandbox"))]
pub type LocalSandbox = Option<Arc<crate::check::local_exec::BuiltInPython>>;
/// The local app's built-in Python for [`AppState::local`]: `None` when it
/// has none, and always in a build without both the `local` and `sandbox`
/// features, which has none to give.
#[cfg(not(all(feature = "local", feature = "sandbox")))]
pub type LocalSandbox = Option<std::convert::Infallible>;

#[derive(Clone)]
pub struct AppState {
    pub modules: Arc<SharedModules>,
    /// Locks internally; no outer Mutex needed.
    pub store: Arc<ProgressStore>,
    /// Run and the terminal's working copies (local role only).
    pub workspace: Arc<Workspace>,
    /// Working files and answer drafts: `workspace` in the local role, the
    /// database on the server, which never writes `{data}/work`.
    pub work: WorkStore,
    pub device_id: String,
    /// The port actually bound: the local app's, or the server's `bind` port.
    pub port: u16,
    /// Where progress, workspaces, `config.toml` and user themes live.
    pub data_dir: PathBuf,
    pub role: AppRole,
    /// The server role's configuration; `None` in the local role.
    pub server: Option<Arc<ServerState>>,
    /// The local app's sync client; `None` in the server role.
    pub sync: Option<Arc<SyncClient>>,
    /// The server's sandbox for learner Python (Plan 2c). With `None` the
    /// server runs no learner code at all.
    #[cfg(feature = "sandbox")]
    pub sandbox: Option<Arc<crate::sandbox::Sandbox>>,
    /// The local app's built-in Python for check scripts (Plan 10), which
    /// may still be starting. With `None` its `python` checks fail, saying
    /// it is missing.
    #[cfg(all(feature = "local", feature = "sandbox"))]
    pub python: LocalSandbox,
    /// Notified by the local app's `POST /api/local/quit`: `trainer local`
    /// waits on it to shut the server down gracefully.
    pub quit: Arc<tokio::sync::Notify>,
}

impl AppState {
    /// The local app on `port`, keeping its data in `data_dir`, running
    /// `python` check scripts in the built-in Python `sandbox`.
    pub fn local(
        modules: Arc<SharedModules>,
        data_dir: &Path,
        port: u16,
        sandbox: LocalSandbox,
    ) -> anyhow::Result<Self> {
        let state = Self::open(modules, data_dir, port, AppRole::Local, None)?;
        #[cfg(all(feature = "local", feature = "sandbox"))]
        return Ok(AppState {
            python: sandbox,
            ..state
        });
        #[cfg(not(all(feature = "local", feature = "sandbox")))]
        {
            let _ = sandbox;
            Ok(state)
        }
    }

    /// The server role, keeping its data in `config.data_dir`.
    pub fn server(modules: Arc<SharedModules>, config: ServerConfig) -> anyhow::Result<Self> {
        Self::server_with(modules, config, ServerHooks::default())
    }

    /// The server role with its clock and log replaced (tests).
    pub fn server_with(
        modules: Arc<SharedModules>,
        config: ServerConfig,
        hooks: ServerHooks,
    ) -> anyhow::Result<Self> {
        let data_dir = config.data_dir.clone();
        let port = config.bind.port();
        let state = Self::open(modules, &data_dir, port, AppRole::Server, None)?;
        let server = ServerState::open(config, hooks)
            .with_context(|| format!("cannot open accounts in {}", data_dir.display()))?;
        let state = AppState {
            work: WorkStore::Db(server.files.clone()),
            server: Some(server),
            ..state
        };
        // Saved offline answers for a version loaded now: a stop between a
        // course change and its replay left them (fix round 1, M2).
        replay_loaded(&state);
        Ok(state)
    }

    fn open(
        modules: Arc<SharedModules>,
        data_dir: &Path,
        port: u16,
        role: AppRole,
        server: Option<Arc<ServerState>>,
    ) -> anyhow::Result<Self> {
        let db = data_dir.join("progress.db");
        let store = match role {
            AppRole::Local => ProgressStore::open(&db),
            AppRole::Server => ProgressStore::open_server(&db),
        }
        .with_context(|| format!("cannot open progress store in {}", data_dir.display()))?;
        let device_id = crate::progress::device_id(data_dir)
            .with_context(|| format!("cannot read device id in {}", data_dir.display()))?;
        let workspace = Arc::new(Workspace::new(data_dir));
        let store = Arc::new(store);
        let sync = match role {
            AppRole::Local => Some(Arc::new(
                SyncClient::open(
                    &db,
                    store.clone(),
                    workspace.clone(),
                    modules.clone(),
                    &device_id,
                )
                .with_context(|| format!("cannot open sync state in {}", data_dir.display()))?,
            )),
            AppRole::Server => None,
        };
        Ok(AppState {
            sync,
            modules,
            store,
            work: WorkStore::Disk(workspace.clone()),
            workspace,
            device_id,
            port,
            data_dir: data_dir.to_path_buf(),
            role,
            server,
            #[cfg(feature = "sandbox")]
            sandbox: None,
            #[cfg(all(feature = "local", feature = "sandbox"))]
            python: None,
            quit: Arc::new(tokio::sync::Notify::new()),
        })
    }

    pub fn is_server(&self) -> bool {
        self.role == AppRole::Server
    }
}

#[derive(RustEmbed)]
#[folder = "web/"]
struct Assets;

/// The identity seam (design §3.5). In the local role it is the profile the
/// `trainer_profile` cookie names (§3.11), else the first one, so an
/// install from before profiles carries on as it was. In the server role
/// it is the signed-in user, from the session cookie. `Ok(None)` means
/// first run (local) or no live session (server); a store failure is an
/// error, never mistaken for "no learner".
pub fn resolve_learner(state: &AppState, headers: &HeaderMap) -> anyhow::Result<Option<Learner>> {
    Ok(resolve_learner_user(state, headers)?.0)
}

/// [`resolve_learner`], with the signed-in user it came from in the
/// server role (always `None` in the local role, which has no accounts):
/// one accounts read answers both, for a route that also needs the
/// person's roles (the lesson GET's open record, Plan 2g).
pub(crate) fn resolve_learner_user(
    state: &AppState,
    headers: &HeaderMap,
) -> anyhow::Result<(Option<Learner>, Option<crate::accounts::User>)> {
    if state.is_server() {
        let user = auth::current_user(state, headers)?;
        let learner = user.as_ref().map(|u| Learner {
            id: u.id.clone(),
            name: u.display_name.clone(),
        });
        return Ok((learner, user));
    }
    let learners = state.store.learners()?;
    let chosen = auth::cookie_value(headers, sync_client::PROFILE_COOKIE)
        .and_then(|id| learners.iter().position(|l| l.id == id))
        .unwrap_or(0);
    Ok((learners.into_iter().nth(chosen), None))
}

/// All routes, API and assets alike, sit behind the Host/Origin guard.
/// Every route must be added before the `.layer(guard)` call below: routes
/// added after it are not guarded.
///
/// In the server role the learner router sits behind one session layer:
/// every `/api/*` route needs a session except sign-in, sign-out, `/api/me`
/// and reading themes. Admin and facilitator routes are mounted only from
/// the tables in [`roles`], each behind its role; facilitator routes and a
/// member's `/api/event/*` routes only in the server role. Static assets, `/theme.css`, `/theme-assets/*`,
/// `/module-assets/*` and `/healthz` stay public. `/api/sync/*` (server only) answers to a device's
/// `Authorization` header instead of a session.
pub fn app(state: AppState) -> Router {
    #[cfg(feature = "local")]
    let (pty_session, pty_ready) = (get(pty::session), post(pty::ready));
    #[cfg(not(feature = "local"))]
    let (pty_session, pty_ready) = (get(no_pty), post(no_pty));
    let mut learner = api::routes(state.role)
        .route("/api/pty/{id}/{key}", pty_session)
        .route("/api/pty/{id}/{key}/ready", pty_ready)
        // The authoring guide and starter module, for every signed-in
        // person (Phase 18 Task 2).
        .merge(authoring::help_routes());
    // Device pairing and sync exist only on the server (the local app's
    // own sync controls are `/api/sync-client/*`).
    let mut devices = Router::new();
    // Facilitator and course routes exist only on the server (404 in the
    // local app).
    let mut facilitator = Router::new();
    let mut courses = Router::new();
    if !state.is_server() {
        learner = learner
            .merge(sync_client::routes())
            .merge(trust::routes())
            // "Quit app" in the header (final review I2).
            .route("/api/local/quit", post(quit))
            // A wrong method is a JSON 405, as on the server.
            .method_not_allowed_fallback(method_not_allowed);
    }
    // The installable app (Plan 17 Task 7): the web manifest and the
    // service worker, public, server role only (the local app is not
    // installed from a browser).
    let mut pwa = Router::new();
    if state.is_server() {
        pwa = Router::new()
            .route("/manifest.webmanifest", get(manifest))
            .route("/sw.js", get(service_worker));
        devices = sync::routes();
        facilitator = roles::facilitator_router(&state);
        courses = roles::course_router(&state);
        learner = learner
            .merge(sync::account_routes())
            // A member's event status and table choice (Plan 2d).
            .merge(event::routes())
            // "Assigned to you" (Plan 2e Task 8).
            .merge(assigned::routes())
            // "Get the app" (Plan 10 Task 11).
            .merge(downloads::routes())
            // The phone's offline bundles (Plan 17 Task 4).
            .merge(offline::routes())
            .route_layer(middleware::from_fn_with_state(
                state.clone(),
                auth::require_session,
            ))
            // `route_layer` also wraps each path's "method not allowed"
            // answer; replacing that default afterwards keeps a wrong
            // method a 405, session or not.
            .method_not_allowed_fallback(method_not_allowed);
    }
    learner
        .merge(roles::admin_router(&state))
        .merge(facilitator)
        .merge(courses)
        .merge(api::public_routes())
        .merge(theme::public_routes())
        .merge(auth::routes(state.is_server()))
        .merge(devices)
        .merge(pwa)
        .route("/healthz", get(health::healthz))
        .fallback(assets)
        // Inside the guard, so a refused request never waits for the load.
        .layer(middleware::from_fn_with_state(
            state.clone(),
            wait_for_courses,
        ))
        // Inside the guard: only requests it let through prompt a sync.
        .layer(middleware::from_fn_with_state(
            state.clone(),
            sync_client::nudge_after_change,
        ))
        .layer(middleware::from_fn_with_state(state.clone(), guard))
        .with_state(state)
}

/// While the local app's courses are still loading, holds every request
/// that may read them until they have loaded, so none sees an empty
/// library. The page and its static files, `/healthz`, the active theme,
/// `/api/me` and "Quit app" answer at once: they are what the window needs
/// to draw itself and say "Loading courses…". Once loaded (always, on the
/// server) this is one flag read.
async fn wait_for_courses(State(state): State<AppState>, req: Request, next: Next) -> Response {
    if !state.modules.is_loaded() && reads_courses(req.uri().path()) {
        state.modules.wait_loaded().await;
    }
    next.run(req).await
}

/// Whether a request for `path` may read the courses: every API route and
/// module asset, except the few the window needs before they load. The page
/// (web/app.js `route`) shows "Loading courses…" only after `/api/theme` and
/// `/api/me` answer, so a new call made before those must be listed here too
/// or the window stays blank while the courses load.
fn reads_courses(path: &str) -> bool {
    const AT_ONCE: [&str; 3] = ["/api/theme", "/api/me", "/api/local/quit"];
    let api = path == "/api" || path.starts_with("/api/");
    let module_asset = path.starts_with("/module-assets/");
    (api || module_asset) && !AT_ONCE.contains(&path)
}

/// `POST /api/local/quit` (local role only): asks `trainer local` to stop.
/// The answer goes out first, as the shutdown is graceful: requests in
/// flight finish, then the process exits. The guard's Origin rule keeps
/// another site from stopping the app (a POST needs this app's Origin).
async fn quit(State(state): State<AppState>) -> Json<serde_json::Value> {
    // A stored permit: `trainer local` stops even if it isn't waiting yet.
    state.quit.notify_one();
    Json(serde_json::json!({ "ok": true }))
}

/// 405 for a path that exists without this method.
pub(crate) async fn method_not_allowed() -> ApiError {
    error(StatusCode::METHOD_NOT_ALLOWED, "method not allowed")
}

/// A build without the `local` feature has no terminal: the route only refuses.
#[cfg(not(feature = "local"))]
async fn no_pty() -> ApiError {
    api::local_only()
}

/// `Json<T>` whose rejection (bad syntax, wrong shape, no JSON content
/// type) is the usual `{"error": ...}` body with axum's status: 400, 422
/// or 415. The message never echoes the body, which may hold a password.
pub(crate) struct ApiJson<T>(pub T);

impl<T, S> axum::extract::FromRequest<S> for ApiJson<T>
where
    T: serde::de::DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request(req: Request, state: &S) -> Result<Self, ApiError> {
        use axum::extract::rejection::JsonRejection;
        match Json::<T>::from_request(req, state).await {
            Ok(Json(v)) => Ok(ApiJson(v)),
            Err(r) => {
                let message = match &r {
                    JsonRejection::JsonDataError(_) => {
                        "The request is missing a field, or has one it shouldn't"
                    }
                    JsonRejection::JsonSyntaxError(_) => "The request body isn't valid JSON",
                    JsonRejection::MissingJsonContentType(_) => {
                        "Send the request body as application/json"
                    }
                    _ => "The request body couldn't be read",
                };
                Err(error(r.status(), message))
            }
        }
    }
}

/// An optional [`ApiJson`] body: an empty body with no content type is
/// `None`; anything else must be JSON of the right shape, with the same
/// `{"error": ...}` rejections.
pub(crate) struct OptionalJson<T>(pub Option<T>);

impl<T, S> axum::extract::FromRequest<S> for OptionalJson<T>
where
    T: serde::de::DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request(req: Request, state: &S) -> Result<Self, ApiError> {
        let no_type = !req.headers().contains_key(header::CONTENT_TYPE);
        let (parts, body) = req.into_parts();
        // Read through `Bytes`, which keeps axum's default body limit.
        let req = Request::from_parts(parts.clone(), body);
        let bytes = axum::body::Bytes::from_request(req, state)
            .await
            .map_err(|r| error(r.status(), "The request body couldn't be read"))?;
        if no_type && bytes.is_empty() {
            return Ok(OptionalJson(None));
        }
        let req = Request::from_parts(parts, axum::body::Body::from(bytes));
        let ApiJson(v) = ApiJson::from_request(req, state).await?;
        Ok(OptionalJson(Some(v)))
    }
}

/// An error rendered as JSON `{"error": ...}` with its status.
pub(crate) struct ApiError {
    status: StatusCode,
    message: String,
    /// More fields beside `error`, for a page that acts on them.
    extra: Option<(&'static str, serde_json::Value)>,
    /// `Retry-After`, in whole seconds, for a 429 or 503.
    retry_after: Option<u64>,
}

impl ApiError {
    /// The same error with one more field in its body.
    pub(crate) fn with(mut self, key: &'static str, value: serde_json::Value) -> Self {
        self.extra = Some((key, value));
        self
    }

    /// Its status (for an audit row).
    pub(crate) fn status(&self) -> StatusCode {
        self.status
    }

    /// The message the person sees (for an audit row).
    pub(crate) fn message(&self) -> &str {
        &self.message
    }

    /// The same error with a `Retry-After` of `secs` (a refused sandbox
    /// run's 429 or 503, an Insights refresh too soon after the last).
    pub(crate) fn retry_after(mut self, secs: u64) -> Self {
        self.retry_after = Some(secs);
        self
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let mut body = json!({ "error": self.message });
        if let Some((k, v)) = self.extra {
            body[k] = v;
        }
        let mut res = (self.status, Json(body)).into_response();
        if let Some(secs) = self.retry_after {
            res.headers_mut()
                .insert(header::RETRY_AFTER, header::HeaderValue::from(secs));
        }
        res
    }
}

/// A database error inside a handler's transaction is a 500.
impl From<rusqlite::Error> for ApiError {
    fn from(e: rusqlite::Error) -> Self {
        api::internal(e)
    }
}

pub(crate) fn error(status: StatusCode, message: impl Into<String>) -> ApiError {
    ApiError {
        status,
        message: message.into(),
        extra: None,
        retry_after: None,
    }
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

/// The Host values and Origins a request may carry, by role. Local: the
/// loopback names on the bound port, over http. Server: each public origin
/// exactly (scheme, host and port), plus Host `127.0.0.1:<bind port>` for the
/// in-container healthcheck, which sends no Origin.
fn allowed_hosts_and_origins(state: &AppState) -> (Vec<String>, Vec<String>) {
    let port = state.port;
    match &state.server {
        Some(server) if state.is_server() => {
            let origins = &server.config.public_origins;
            let mut hosts: Vec<String> = origins.iter().map(|o| o.host_header()).collect();
            hosts.push(format!("127.0.0.1:{port}"));
            (hosts, origins.iter().map(|o| o.origin()).collect())
        }
        _ => {
            let hosts = vec![format!("127.0.0.1:{port}"), format!("localhost:{port}")];
            let origins = hosts.iter().map(|h| format!("http://{h}")).collect();
            (hosts, origins)
        }
    }
}

/// Blocks DNS rebinding (foreign Host) and cross-site requests (foreign Origin).
fn check_request(state: &AppState, req: &Request) -> Result<(), ApiError> {
    let (hosts, origins) = allowed_hosts_and_origins(state);
    let headers = req.headers();
    let host = headers.get(header::HOST).and_then(|v| v.to_str().ok());
    // Host names are case-insensitive (RFC 9110 §4.2.3).
    if !host.is_some_and(|h| hosts.iter().any(|a| a.eq_ignore_ascii_case(h))) {
        return Err(error(StatusCode::FORBIDDEN, "forbidden host"));
    }
    // Fail closed: state-changing methods and WebSocket upgrades must carry an
    // allowed Origin; a missing one (or `null`) is rejected, not trusted.
    let is_upgrade = headers
        .get(header::UPGRADE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.eq_ignore_ascii_case("websocket"));
    let needs_origin = !matches!(*req.method(), Method::GET | Method::HEAD) || is_upgrade;
    // A device request may leave Origin out; one it does send must still
    // be allowed.
    let needs_origin = needs_origin && !is_device_request(state, req);
    match headers.get(header::ORIGIN) {
        Some(origin)
            if !origin
                .to_str()
                .is_ok_and(|o| origins.iter().any(|a| a == o)) =>
        {
            return Err(error(StatusCode::FORBIDDEN, "forbidden origin"));
        }
        None if needs_origin => {
            return Err(error(StatusCode::FORBIDDEN, "missing origin"));
        }
        _ => {}
    }
    Ok(())
}

/// A server-role `/api/sync/*` request from a device: it carries an
/// `Authorization` header (any scheme) and no `Cookie`, so a browser's
/// ambient credentials can't be riding on it, and it may leave Origin out.
/// A foreign Origin is still refused, and a request with a cookie always
/// needs an allowed Origin.
fn is_device_request(state: &AppState, req: &Request) -> bool {
    let headers = req.headers();
    state.is_server()
        && req.uri().path().starts_with("/api/sync/")
        && headers.contains_key(header::AUTHORIZATION)
        && !headers.contains_key(header::COOKIE)
}

fn content_type(path: &str) -> &'static str {
    match path.rsplit_once('.').map(|(_, ext)| ext) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") | Some("mjs") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json") => "application/json",
        Some("webmanifest") => "application/manifest+json",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("ico") => "image/x-icon",
        Some("woff2") => "font/woff2",
        Some("txt") => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

/// A strong `ETag` for an embedded file: its SHA-256, which rust-embed
/// works out from the bytes (at build time in a release build).
fn asset_etag(file: &rust_embed::EmbeddedFile) -> String {
    let hex: String = file
        .metadata
        .sha256_hash()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("\"{hex}\"")
}

/// Whether `If-None-Match` names `etag` (or is `*`). The comparison is the
/// weak one RFC 9110 §13.1.2 asks for, so a `W/` prefix is ignored.
fn none_match(headers: &HeaderMap, etag: &str) -> bool {
    headers
        .get_all(header::IF_NONE_MATCH)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(','))
        .map(|t| t.trim())
        .any(|t| t == "*" || t.strip_prefix("W/").unwrap_or(t) == etag)
}

/// Embedded `web/` files; unknown non-API paths get `index.html` (client-side
/// routing). Only `GET` and `HEAD`: any other method is a JSON 405.
///
/// Every one is sent `Cache-Control: no-cache` with a strong `ETag` of its
/// bytes, so a browser or a proxy in front (Cloudflare) asks again each
/// time and a deploy is seen at once; a matching `If-None-Match` gets 304
/// with no body.
async fn assets(method: Method, uri: Uri, headers: HeaderMap) -> Response {
    let path = uri.path().trim_start_matches('/');
    // Unmatched theme-asset paths are 404s, never the SPA shell.
    if path.starts_with("theme-assets/") {
        return theme::not_found();
    }
    if path == "module-assets" || path.starts_with("module-assets/") {
        return api::no_asset();
    }
    // Nor is a download path that matched no route (a longer path, or the
    // local app, which offers none).
    if path == "downloads" || path.starts_with("downloads/") {
        return error(StatusCode::NOT_FOUND, "no such endpoint").into_response();
    }
    if path == "api" || path.starts_with("api/") {
        return error(StatusCode::NOT_FOUND, "no such endpoint").into_response();
    }
    // The manifest and the worker exist only as the server's routes; the
    // local app has neither (the worker's file is a template).
    if path == "manifest.webmanifest" || path == SW_FILE {
        return error(StatusCode::NOT_FOUND, "no such endpoint").into_response();
    }
    // The shell and the static files are only ever read.
    if !matches!(method, Method::GET | Method::HEAD) {
        return method_not_allowed().await.into_response();
    }
    let (name, file) = match Assets::get(path).filter(|_| !path.is_empty()) {
        Some(f) => (path, f),
        None => match Assets::get("index.html") {
            Some(f) => ("index.html", f),
            None => return error(StatusCode::NOT_FOUND, "frontend not built").into_response(),
        },
    };
    let etag = asset_etag(&file);
    let revalidate = [
        (header::CACHE_CONTROL, "no-cache".to_string()),
        (header::ETAG, etag.clone()),
    ];
    if none_match(&headers, &etag) {
        return (StatusCode::NOT_MODIFIED, revalidate).into_response();
    }
    (
        revalidate,
        [(header::CONTENT_TYPE, content_type(name))],
        file.data.into_owned(),
    )
        .into_response()
}

/// The service worker's template in `web/`, served by [`service_worker`].
const SW_FILE: &str = "sw.js";

/// This build of the front end: a SHA-256 over every embedded file's name
/// and digest ([`asset_etag`]'s hash), so any changed file changes it.
fn build_id() -> String {
    use sha2::{Digest, Sha256};
    let mut names: Vec<_> = Assets::iter().collect();
    names.sort();
    let mut h = Sha256::new();
    for name in &names {
        if let Some(file) = Assets::get(name) {
            h.update(name.as_bytes());
            h.update([0]);
            h.update(file.metadata.sha256_hash());
        }
    }
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// The web manifest (PWA design section 3.1): the app's name, standalone,
/// the whole site in scope, the header and ground colours of the active
/// theme, and Terry's icons. Asked again each time, so a new name or theme
/// reaches an installed app.
async fn manifest(State(state): State<AppState>) -> Result<Response, ApiError> {
    api::blocking(move || {
        let name = theme::app_name(&state);
        let colours = crate::theme::ThemeStore::new(&state.data_dir)
            .active()
            .colours;
        let icon = |src: &str, sizes: &str, purpose: &str| {
            json!({"src": src, "sizes": sizes, "type": "image/png", "purpose": purpose})
        };
        let body = json!({
            "name": name,
            "short_name": name,
            "display": "standalone",
            "start_url": "/",
            "scope": "/",
            "theme_color": colours.surface,
            "background_color": colours.ground,
            "icons": [
                icon("/icons/icon-180.png", "180x180", "any"),
                icon("/icons/icon-192.png", "192x192", "any"),
                icon("/icons/icon-512.png", "512x512", "any"),
                icon("/icons/icon-maskable-512.png", "512x512", "maskable"),
            ],
        });
        Ok((
            [
                (header::CONTENT_TYPE, content_type("manifest.webmanifest")),
                (header::CACHE_CONTROL, "no-cache"),
            ],
            body.to_string(),
        )
            .into_response())
    })
    .await
}

/// The service worker: `web/sw.js` with this build's id and its shell
/// files (every embedded file but itself) filled in. `no-cache`, so a
/// browser checks it on every launch and a deploy installs the new shell;
/// `Service-Worker-Allowed: /` lets it control the whole site.
async fn service_worker() -> Response {
    let Some(file) = Assets::get(SW_FILE) else {
        return error(StatusCode::NOT_FOUND, "frontend not built").into_response();
    };
    let mut shell: Vec<String> = Assets::iter()
        .filter(|n| n != SW_FILE)
        .map(|n| n.into_owned())
        .collect();
    shell.sort();
    let text = String::from_utf8_lossy(&file.data)
        .replace("__BUILD_ID__", &build_id())
        .replace("[\"__SHELL_FILES__\"]", &json!(shell).to_string());
    (
        [
            (header::CONTENT_TYPE, content_type(SW_FILE)),
            (header::CACHE_CONTROL, "no-cache"),
            (
                header::HeaderName::from_static("service-worker-allowed"),
                "/",
            ),
        ],
        text,
    )
        .into_response()
}

#[cfg(test)]
mod reads_courses_tests {
    use super::reads_courses;

    #[test]
    fn the_window_s_own_routes_answer_at_once_and_the_rest_wait() {
        for path in [
            "/",
            "/app.js",
            "/theme.css",
            "/healthz",
            "/api/theme",
            "/api/me",
            "/api/local/quit",
        ] {
            assert!(!reads_courses(path), "{path} should answer at once");
        }
        for path in [
            "/api",
            "/api/modules",
            "/api/prefs",
            "/module-assets/m/img.png",
        ] {
            assert!(reads_courses(path), "{path} should wait for the courses");
        }
    }
}
