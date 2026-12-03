//! `GET /healthz`: is this process able to serve? It needs no session and no
//! Origin, but the Host rule applies (the container probes `127.0.0.1:<port>`).

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

use super::AppState;

/// 200 `{"ok": true, "app": "trainer", "version", "role", "sandbox", "courses"}` only when the database
/// answers `SELECT 1`, a probe file can be written to and removed from the
/// data directory, and, on a server with a sandbox, its last self-test
/// passed (`"sandbox": "ok"`; `"off"` without one). Otherwise 503
/// `{"ok": false, "app": "trainer", "reason"}`, the reason a fixed text: "database unavailable", "data
/// directory not writable", "health probe failed", or for the sandbox only
/// "sandbox: self-test failed" or "sandbox: self-test stale". The route is
/// public, so the detail (a database error, a path, the self-test's output)
/// goes to the server log, never here.
///
/// `"courses"` is `"loading"` while the local app is still loading its
/// courses after it started listening, then `"ready"` (the server loads
/// before it listens, so it is always `"ready"` there). Loading is still
/// 200: the app is serving, and a request that reads the courses waits for
/// them, so a second launch can reuse the window while it loads.
///
/// On the server role the 200 body also carries `"updates": {"last_check":
/// <unix seconds or null>, "ok": <bool or null>}`, the last course check,
/// informational only: a failed course check (GitHub down) leaves
/// `/healthz` at 200. It names no source, URL or reason, and the 503 body
/// never carries it, so a keyword monitor for `"ok":true` can't match an
/// unhealthy answer.
pub(super) async fn healthz(State(state): State<AppState>) -> Response {
    let probe = tokio::task::spawn_blocking(move || {
        probe(&state).map_err(|(reason, detail)| {
            log(&state, &format!("healthz: {reason}: {detail}"));
            reason.to_string()
        })?;
        let sandbox = sandbox_status(&state)?;
        let updates = state.server.as_ref().map(|s| s.updates.health());
        let courses = if state.modules.is_loaded() {
            "ready"
        } else {
            "loading"
        };
        Ok((state.role.as_str(), sandbox, updates, courses))
    })
    .await
    .unwrap_or_else(|e| {
        log_stderr(&format!("healthz: {HEALTH_PROBE_FAILED}: {e}"));
        Err(HEALTH_PROBE_FAILED.to_string())
    });
    match probe {
        Ok((role, sandbox, updates, courses)) => {
            let mut body = json!({
                "ok": true,
                "app": APP_MARKER,
                "version": env!("CARGO_PKG_VERSION"),
                "role": role,
                "sandbox": sandbox,
                "courses": courses,
            });
            if let Some(u) = updates {
                body["updates"] = u;
            }
            Json(body).into_response()
        }
        Err(reason) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "ok": false, "app": APP_MARKER, "reason": reason })),
        )
            .into_response(),
    }
}

/// `"app"` in the 200 and 503 bodies: how a second `trainer local` on a
/// busy port knows the program there is this app, and reuses it (or says
/// it is unhealthy).
pub const APP_MARKER: &str = "trainer";

/// The 503 reason when the database doesn't answer.
const DATABASE_UNAVAILABLE: &str = "database unavailable";
/// The 503 reason when the probe file can't be written or removed.
const DATA_DIR_NOT_WRITABLE: &str = "data directory not writable";
/// The 503 reason when the probe task itself failed.
const HEALTH_PROBE_FAILED: &str = "health probe failed";

/// A failed probe as its fixed public reason and the detail for the log
/// (the route is public: the detail can name paths).
fn probe(state: &AppState) -> Result<(), (&'static str, String)> {
    state
        .store
        .ping()
        .map_err(|e| (DATABASE_UNAVAILABLE, format!("{e:#}")))?;
    let path = state
        .data_dir
        .join(format!(".healthz-{}", uuid::Uuid::new_v4()));
    let unwritable = |e: std::io::Error| (DATA_DIR_NOT_WRITABLE, e.to_string());
    std::fs::write(&path, b"ok").map_err(unwritable)?;
    std::fs::remove_file(&path).map_err(unwritable)?;
    Ok(())
}

/// A probe failure's detail, to the server's log on the server role and to
/// stderr in the local app.
fn log(state: &AppState, line: &str) {
    match &state.server {
        Some(server) => (server.log)(line.to_string()),
        None => log_stderr(line),
    }
}

/// Never panics, as the server's own log sink.
fn log_stderr(line: &str) {
    use std::io::Write;
    let _ = writeln!(std::io::stderr(), "trainer: {line}");
}

/// `"ok"` when this process has a sandbox whose last self-test passed,
/// `"off"` when it has none; otherwise a reason that names no detail.
fn sandbox_status(state: &AppState) -> Result<&'static str, String> {
    #[cfg(feature = "sandbox")]
    if let Some(sandbox) = &state.sandbox {
        return sandbox.health().map(|()| "ok").map_err(|detail| {
            if detail.starts_with(crate::sandbox::STALE) {
                crate::sandbox::STALE.to_string()
            } else {
                "sandbox: self-test failed".to_string()
            }
        });
    }
    let _ = state;
    Ok("off")
}
