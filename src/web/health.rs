//! `GET /healthz`: is this process able to serve? It needs no session and no
//! Origin, but the Host rule applies (the container probes `127.0.0.1:<port>`).

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

use super::AppState;

/// 200 `{"ok": true, "version", "role", "sandbox"}` only when the database
/// answers `SELECT 1`, a probe file can be written to and removed from the
/// data directory, and, on a server with a sandbox, its last self-test
/// passed (`"sandbox": "ok"`; `"off"` without one). Otherwise 503
/// `{"ok": false, "reason"}`. For the sandbox the reason is only
/// "sandbox: self-test failed" or "sandbox: self-test stale": the route is
/// public, so the self-test's own error (paths, its output) goes to the
/// server log, where the self-test watcher writes it, never here.
///
/// On the server role the 200 body also carries `"updates": {"last_check":
/// <unix seconds or null>, "ok": <bool or null>}` (Plan 2e Task 6),
/// informational only: a failed course check (GitHub down) leaves
/// `/healthz` at 200. It names no source, URL or reason, and the 503 body
/// never carries it, so a keyword monitor for `"ok":true` can't match an
/// unhealthy answer.
pub(super) async fn healthz(State(state): State<AppState>) -> Response {
    let probe = tokio::task::spawn_blocking(move || {
        probe(&state)?;
        let sandbox = sandbox_status(&state)?;
        let updates = state.server.as_ref().map(|s| s.updates.health());
        Ok((state.role.as_str(), sandbox, updates))
    })
    .await
    .unwrap_or_else(|e| Err(format!("health probe failed: {e}")));
    match probe {
        Ok((role, sandbox, updates)) => {
            let mut body = json!({
                "ok": true,
                "version": env!("CARGO_PKG_VERSION"),
                "role": role,
                "sandbox": sandbox,
            });
            if let Some(u) = updates {
                body["updates"] = u;
            }
            Json(body).into_response()
        }
        Err(reason) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "ok": false, "reason": reason })),
        )
            .into_response(),
    }
}

fn probe(state: &AppState) -> Result<(), String> {
    state.store.ping().map_err(|e| format!("database: {e:#}"))?;
    let path = state
        .data_dir
        .join(format!(".healthz-{}", uuid::Uuid::new_v4()));
    std::fs::write(&path, b"ok").map_err(|e| format!("data directory not writable: {e}"))?;
    std::fs::remove_file(&path).map_err(|e| format!("data directory not writable: {e}"))?;
    Ok(())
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
