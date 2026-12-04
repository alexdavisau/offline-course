//! Trust on first use for downloaded modules (design §3.12, local-app row:
//! "shared modules are treated as code").
//!
//! A module downloaded from a server can run commands on this computer, as
//! its user: `command` and `sql_rows` checks, `[run]`, the author
//! preview, and a setup lesson's direct tool run. Its `python` check scripts run in the built-in sandbox, which
//! sees only the lesson's files (Plan 10), but a lesson that has one still
//! asks, as its Run is native. Before any of that runs, the person agrees
//! once per module version and the server it came from. Modules from `--modules` (bundled,
//! or an author's folder) never ask, and lessons whose check only compares
//! answers or reads files never ask. The record lives in `progress.db`
//! (`module_sources`, `module_trust`), which a bundle can't write.
//!
//! The terminal and a clean-mode Neovim are left out: nothing from the
//! module runs in them unless the learner types it. A terminal lesson with
//! `[setup]` is not: opening its terminal the first time runs the setup,
//! so it asks too (the same preflight, below). A lesson-mode Neovim
//! (`nvim_config = "lesson"`) is not: opening the pane runs the module's
//! starter `init.lua` and every plugin it ships, before anything is typed,
//! so it asks like Run does. The page asks through
//! `POST /api/pty/{id}/{key}/ready` before it connects, and the socket
//! refuses an untrusted one again, since a browser can't read the body of a
//! refused upgrade.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use serde_json::json;

use super::api::internal;
use super::{error, ApiError, AppState};
use crate::module::{downloads_dir, Lesson, Module, WorkArea};
use crate::nvim::NvimConfig;

/// What the trust question says the module's code can do: what still runs
/// natively, and where check scripts run. `web/views/lesson.js` shows the
/// same words.
pub(super) const TRUST_TEXT: &str = "This course runs commands on your computer when you run lessons, check your setup or check terminal and Neovim work. Python checks run in the app's built-in Python, which can only see this lesson's files.";

/// What is about to run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Action {
    Check,
    Run,
    Preview,
    /// Opening a lesson's Neovim pane (a terminal pane never runs module
    /// code, so it never asks). Only the local build has a pane.
    #[cfg_attr(not(feature = "local"), allow(dead_code))]
    Neovim,
    /// A setup lesson's direct tool run (`POST …/tool`): it starts the
    /// lesson's program, so it always asks, though the `tool` check of
    /// pasted output runs nothing and never does.
    Tool,
    /// Opening the terminal of a lesson with `[setup]`, which runs the
    /// module's setup command first. Only the local build has a pane.
    #[cfg_attr(not(feature = "local"), allow(dead_code))]
    Setup,
}

impl Action {
    fn doing(self) -> &'static str {
        match self {
            Action::Check => "Checking this lesson",
            Action::Run => "Running this lesson",
            Action::Preview => "Previewing this lesson's check",
            Action::Neovim => "Opening Neovim with this lesson's config",
            Action::Tool => "Checking your computer for this lesson",
            Action::Setup => "Setting up this lesson",
        }
    }
}

/// Whether `m` was downloaded into `{data}/modules`.
fn is_download(state: &AppState, m: &Module) -> bool {
    m.root.starts_with(downloads_dir(&state.data_dir))
}

/// The module version and server the person is asked to trust.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct TrustAsk {
    pub id: String,
    pub version: String,
    pub title: String,
    pub origin: String,
}

/// `Some` when `action` on lesson `l` would run code from a downloaded
/// module that isn't trusted for its version and origin. Always `None` in
/// the server role, which runs no learner code at all.
pub(super) fn needs_trust(
    state: &AppState,
    m: &Module,
    l: &Lesson,
    action: Action,
) -> Result<Option<TrustAsk>, ApiError> {
    let runs_code = match action {
        Action::Check => l.check.runs_code(),
        Action::Run | Action::Preview | Action::Tool => true,
        // Only a lesson-mode pane loads the module's own config.
        Action::Neovim => l.work_area == WorkArea::Neovim && l.nvim_config == NvimConfig::Lesson,
        Action::Setup => l.setup.is_some(),
    };
    if state.is_server() || !runs_code || !is_download(state, m) {
        return Ok(None);
    }
    let Some(sync) = state.sync.as_ref() else {
        return Err(internal("the local app has no sync client"));
    };
    let store = sync.sync_store();
    let origin = store.module_source(&m.id, &m.version).map_err(internal)?;
    if store
        .is_trusted(&m.id, &m.version, &origin)
        .map_err(internal)?
    {
        return Ok(None);
    }
    Ok(Some(TrustAsk {
        id: m.id.clone(),
        version: m.version.clone(),
        title: m.title.clone(),
        origin,
    }))
}

/// 409 with `needs_trust` when [`needs_trust`] asks; the page shows the
/// question and, once trusted, tries again.
pub(super) fn refuse_untrusted(
    state: &AppState,
    m: &Module,
    l: &Lesson,
    action: Action,
) -> Result<(), ApiError> {
    let Some(ask) = needs_trust(state, m, l, action)? else {
        return Ok(());
    };
    let from = if ask.origin == crate::sync::local::UNKNOWN_ORIGIN {
        "a server this app has no record of".to_string()
    } else {
        ask.origin.clone()
    };
    Err(error(
        StatusCode::CONFLICT,
        format!(
            "This module came from {from}. {} needs your trust first. {TRUST_TEXT}",
            action.doing()
        ),
    )
    .with(
        "needs_trust",
        json!({
            "id": ask.id,
            "version": ask.version,
            "title": ask.title,
            "origin": ask.origin,
        }),
    ))
}

/// Local role only.
pub(super) fn routes() -> Router<AppState> {
    Router::new().route("/api/modules/{id}/{version}/trust", post(trust))
}

/// Trusts a loaded download's code, for its version and the server it came
/// from. 404 when `id@version` isn't a loaded download.
async fn trust(
    State(state): State<AppState>,
    Path((id, version)): Path<(String, String)>,
) -> Result<Response, ApiError> {
    let set = state.modules.snapshot();
    let m = set
        .modules
        .iter()
        .find(|m| m.id == id && m.version == version && is_download(&state, m))
        .ok_or_else(|| {
            error(
                StatusCode::NOT_FOUND,
                format!("{id} {version} isn't a downloaded module on this computer"),
            )
        })?;
    let Some(sync) = state.sync.as_ref() else {
        return Err(internal("the local app has no sync client"));
    };
    let store = sync.sync_store();
    let origin = store.module_source(&m.id, &m.version).map_err(internal)?;
    store
        .trust_module(
            &m.id,
            &m.version,
            &origin,
            crate::accounts::unix_seconds(std::time::SystemTime::now()),
        )
        .map_err(internal)?;
    Ok(Json(json!({"id": m.id, "version": m.version, "origin": origin})).into_response())
}
