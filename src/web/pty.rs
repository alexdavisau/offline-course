//! `GET /api/pty/{id}/{key}`: a lesson's terminal or Neovim session over WebSocket.
//!
//! Client → server: binary frames are input bytes; text frames are
//! `{"resize":{"cols":c,"rows":r}}`. Server → client: binary frames are output;
//! when the child exits, a text frame `{"exited":code}` and then a close.
//! The child is killed (and reaped) when the socket closes first.

use std::io::{Read, Write};
use std::sync::Arc;
use std::time::Duration;

use axum::body::Bytes;
use axum::extract::ws::rejection::WebSocketUpgradeRejection;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::json;
use tokio::sync::mpsc;

use super::api::{internal, io_error, learner, Target};
use super::{error, ApiError, AppState};
use crate::module::{Lesson, WorkArea};
use crate::pty::{default_shell, PtySession};

/// How long, in total, to keep forwarding output after the child exits. A
/// background job may never stop writing; the exit frame must still go out.
const DRAIN: Duration = Duration::from_millis(500);

/// The command behind a lesson's work area; 400 for lessons without a PTY.
fn command(l: &Lesson) -> Result<Vec<String>, ApiError> {
    match l.work_area {
        WorkArea::Terminal => Ok(vec![default_shell(), "-l".to_string()]),
        WorkArea::Neovim => match l.editable.first() {
            // `--clean`: the learner's own config can't remap what a lesson
            // teaches. `-n`: no swap file, so Reset or Reopen never meets E325.
            Some(file) => Ok(vec![
                "nvim".to_string(),
                "--clean".to_string(),
                "-n".to_string(),
                "--".to_string(),
                file.clone(),
            ]),
            None => Err(error(
                StatusCode::BAD_REQUEST,
                "this Neovim lesson has no editable file",
            )),
        },
        _ => Err(error(
            StatusCode::BAD_REQUEST,
            "this lesson has no terminal session",
        )),
    }
}

pub(super) async fn session(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, key)): Path<(String, String)>,
    ws: Result<WebSocketUpgrade, WebSocketUpgradeRejection>,
) -> Result<Response, ApiError> {
    let who = learner(&state, &headers)?;
    let t = Target::find(&state, &id, &key)?;
    let cmd = command(t.lesson())?;
    let ws = match ws {
        Ok(ws) => ws,
        Err(rejection) => return Ok(rejection.into_response()),
    };
    let cwd = state
        .workspace
        .ensure(&who.id, t.module(), t.lesson())
        .map_err(io_error)?;
    // Spawn before upgrading so a missing program is a plain HTTP error.
    let pty = PtySession::spawn(&cmd, &cwd, 80, 24).map_err(internal)?;
    Ok(ws.on_upgrade(move |socket| bridge(socket, pty)))
}

#[derive(Deserialize)]
struct Resize {
    resize: Size,
}

#[derive(Deserialize)]
struct Size {
    cols: u16,
    rows: u16,
}

enum End {
    Exited(Option<u32>),
    SocketClosed,
}

async fn bridge(mut socket: WebSocket, pty: PtySession) {
    let pty = Arc::new(pty);

    // Output: blocking reads on a thread, bounded so a slow socket throttles the child.
    let (out_tx, mut out_rx) = mpsc::channel::<Vec<u8>>(64);
    let mut reader = pty.reader();
    std::thread::spawn(move || {
        let mut buf = [0u8; 8192];
        // Ends at EOF/EIO once the terminal closes, or when the bridge stops listening.
        while let Ok(n) = reader.read(&mut buf) {
            if n == 0 || out_tx.blocking_send(buf[..n].to_vec()).is_err() {
                break;
            }
        }
    });

    // Input: unbounded so a child that stops reading cannot stall output forwarding.
    let (in_tx, mut in_rx) = mpsc::unbounded_channel::<Bytes>();
    let mut writer = pty.writer();
    let writer_thread = std::thread::spawn(move || {
        while let Some(bytes) = in_rx.blocking_recv() {
            if writer
                .write_all(&bytes)
                .and_then(|_| writer.flush())
                .is_err()
            {
                break;
            }
        }
    });

    let mut waiter = tokio::task::spawn_blocking({
        let pty = pty.clone();
        move || pty.wait()
    });

    let end = loop {
        tokio::select! {
            msg = socket.recv() => match msg {
                Some(Ok(Message::Binary(bytes))) => {
                    let _ = in_tx.send(bytes);
                }
                Some(Ok(Message::Text(text))) => {
                    if let Ok(Resize { resize }) = serde_json::from_str(text.as_str()) {
                        let _ = pty.resize(resize.cols, resize.rows);
                    }
                }
                Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break End::SocketClosed,
                Some(Ok(_)) => {} // ping/pong are answered by axum
            },
            Some(chunk) = out_rx.recv() => {
                if socket.send(Message::Binary(chunk.into())).await.is_err() {
                    break End::SocketClosed;
                }
            }
            code = &mut waiter => break End::Exited(code.ok().flatten()),
        }
    };

    if let End::Exited(code) = end {
        // Forward output still in flight (bounded overall), then report the exit.
        let deadline = tokio::time::Instant::now() + DRAIN;
        while let Ok(Some(chunk)) = tokio::time::timeout_at(deadline, out_rx.recv()).await {
            if socket.send(Message::Binary(chunk.into())).await.is_err() {
                break;
            }
        }
        let exited = json!({ "exited": code }).to_string();
        let _ = socket.send(Message::Text(exited.into())).await;
        let _ = socket.send(Message::Close(None)).await;
    }

    // Kill the child (if still running) and any background jobs left on the
    // terminal, then reap: no zombie, and the reader thread reaches EOF.
    let killer = pty.clone();
    let _ = tokio::task::spawn_blocking(move || killer.kill()).await;
    if !waiter.is_finished() {
        let _ = waiter.await;
    }

    // Stop the writer and wait for it.
    drop(in_tx);
    drop(out_rx);
    let _ = tokio::task::spawn_blocking(move || writer_thread.join()).await;
}
