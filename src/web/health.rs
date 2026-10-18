//! `GET /healthz`: is this process able to serve? It needs no session and no
//! Origin, but the Host rule applies (the container probes `127.0.0.1:<port>`).

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

use super::AppState;

/// 200 `{"ok": true, "version", "role"}` only when the database answers
/// `SELECT 1` and a probe file can be written to and removed from the data
/// directory; otherwise 503 `{"ok": false, "reason"}`.
pub(super) async fn healthz(State(state): State<AppState>) -> Response {
    let probe = tokio::task::spawn_blocking(move || probe(&state).map(|()| state.role.as_str()))
        .await
        .unwrap_or_else(|e| Err(format!("health probe failed: {e}")));
    match probe {
        Ok(role) => Json(json!({
            "ok": true,
            "version": env!("CARGO_PKG_VERSION"),
            "role": role,
        }))
        .into_response(),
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
