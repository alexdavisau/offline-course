//! "Get the app" (Plan 10 Task 11, server role): the packaged apps
//! `scripts/package` builds, offered to signed-in learners.
//!
//! `--downloads-dir` holds `<version>/SHA256SUMS` and the files it names.
//! The version is the running server's own, so the app offered is the one
//! that matches this server, whatever newer folders sit beside it. What is
//! offered is exactly the lines of that `SHA256SUMS` whose file is there;
//! `/downloads/{name}` serves a name only if it is one of them, so no path
//! the client sends ever reaches the disk.

use std::path::Path as FsPath;
use std::pin::Pin;
use std::task::{Context, Poll};

use axum::body::{Body, Bytes};
use axum::extract::{Path, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use hyper::body::{Body as HttpBody, Frame};
use serde_json::{json, Value};
use tokio::io::{AsyncRead, ReadBuf};

use super::api::internal;
use super::auth::server_state;
use super::{error, ApiError, AppState};

const VERSION: &str = env!("CARGO_PKG_VERSION");
/// How much of a file each body frame carries.
const CHUNK: usize = 64 * 1024;

/// Mounted with the learner routes, so the server puts a session in front.
pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/downloads", get(list))
        .route("/downloads/{name}", get(fetch))
}

struct Listed {
    name: String,
    os: &'static str,
    arch: String,
    kind: &'static str,
    bytes: u64,
    sha256: String,
}

/// The os, arch and kind of a package file name
/// (`trainer-<version>-<os>-<arch>.<kind>`); a name that is not one is
/// `("other", "", "other")`.
fn classify(name: &str) -> (&'static str, String, &'static str) {
    let other = ("other", String::new(), "other");
    let Some(rest) = name.strip_prefix(&format!("trainer-{VERSION}-")) else {
        return other;
    };
    let Some((os, tail)) = rest.split_once('-') else {
        return other;
    };
    let Some((arch, ext)) = tail.split_once('.') else {
        return other;
    };
    let os = match os {
        "linux" => "linux",
        "macos" => "macos",
        "windows" => "windows",
        _ => return other,
    };
    let kind = match ext {
        "tar.gz" => "tar.gz",
        "deb" => "deb",
        "rpm" => "rpm",
        "dmg" => "dmg",
        "zip" => "zip",
        "msi" => "msi",
        _ => return other,
    };
    (os, arch.to_string(), kind)
}

/// A name that could only mean a file directly inside the version folder.
fn plain_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && !name.contains(['/', '\\', '"'])
        && !name.chars().any(char::is_control)
        && !name.contains("..")
}

/// The listed files: `SHA256SUMS` lines (`<hex>  <name>`, a `*` before the
/// name marks binary mode) whose file exists. Empty when the folder, its
/// `SHA256SUMS` or the version's folder is missing.
fn listed(dir: &FsPath) -> Vec<Listed> {
    let folder = dir.join(VERSION);
    let Ok(sums) = std::fs::read_to_string(folder.join("SHA256SUMS")) else {
        return Vec::new();
    };
    let mut out: Vec<Listed> = Vec::new();
    for line in sums.lines() {
        let Some((hash, name)) = line.split_once(char::is_whitespace) else {
            continue;
        };
        let name = name.trim_start().trim_start_matches('*');
        let hash_ok = hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit());
        if !hash_ok || !plain_name(name) || out.iter().any(|l| l.name == name) {
            continue;
        }
        // Not through a symlink: only a regular file is offered.
        let Ok(meta) = std::fs::symlink_metadata(folder.join(name)) else {
            continue;
        };
        if !meta.is_file() {
            continue;
        }
        let (os, arch, kind) = classify(name);
        out.push(Listed {
            name: name.to_string(),
            os,
            arch,
            kind,
            bytes: meta.len(),
            sha256: hash.to_ascii_lowercase(),
        });
    }
    out
}

/// `{version, origin, files}`. `origin` is the address a local app pairs
/// with ([`ServerConfig::pairing_origin`]), `null` when there is none.
async fn list(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let server = server_state(&state).ok_or_else(|| error(StatusCode::NOT_FOUND, "Not found"))?;
    let origin = server.config.pairing_origin();
    let dir = server.config.downloads_dir.clone();
    let files = tokio::task::spawn_blocking(move || dir.map(|d| listed(&d)).unwrap_or_default())
        .await
        .map_err(internal)?;
    let files: Vec<Value> = files
        .iter()
        .map(|f| {
            json!({
                "name": f.name, "os": f.os, "arch": f.arch, "kind": f.kind,
                "bytes": f.bytes, "sha256": f.sha256,
            })
        })
        .collect();
    Ok(Json(
        json!({ "version": VERSION, "origin": origin, "files": files }),
    ))
}

/// A file read in frames as the client takes them, so a ~30 MB package
/// never sits in memory whole.
struct FileBody {
    file: tokio::fs::File,
    left: u64,
    buf: Vec<u8>,
}

impl HttpBody for FileBody {
    type Data = Bytes;
    type Error = std::io::Error;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, std::io::Error>>> {
        if self.left == 0 {
            return Poll::Ready(None);
        }
        let want = self.left.min(CHUNK as u64) as usize;
        let this = &mut *self;
        this.buf.resize(want, 0);
        let mut read = ReadBuf::new(&mut this.buf);
        match Pin::new(&mut this.file).poll_read(cx, &mut read) {
            Poll::Pending => Poll::Pending,
            Poll::Ready(Err(e)) => Poll::Ready(Some(Err(e))),
            Poll::Ready(Ok(())) => {
                let n = read.filled().len();
                if n == 0 {
                    // The file shrank under us: end the body short, which
                    // the client sees as a failed download, not bad bytes.
                    return Poll::Ready(Some(Err(std::io::ErrorKind::UnexpectedEof.into())));
                }
                this.left -= n as u64;
                Poll::Ready(Some(Ok(Frame::data(Bytes::copy_from_slice(
                    &this.buf[..n],
                )))))
            }
        }
    }
}

/// 404 for every refusal, so a probe learns nothing about the disk.
fn not_found() -> Response {
    error(StatusCode::NOT_FOUND, "Not found").into_response()
}

async fn fetch(State(state): State<AppState>, Path(name): Path<String>) -> Response {
    let Some(server) = server_state(&state) else {
        return not_found();
    };
    let Some(dir) = server.config.downloads_dir.clone() else {
        return not_found();
    };
    if !plain_name(&name) {
        return not_found();
    }
    let wanted = name.clone();
    let found = tokio::task::spawn_blocking(move || {
        listed(&dir)
            .into_iter()
            .find(|l| l.name == wanted)
            .map(|l| dir.join(VERSION).join(l.name))
    })
    .await;
    let Ok(Some(path)) = found else {
        return not_found();
    };
    let Ok(file) = tokio::fs::File::open(&path).await else {
        return not_found();
    };
    let Ok(meta) = file.metadata().await else {
        return not_found();
    };
    let len = meta.len();
    Response::builder()
        .header(header::CONTENT_TYPE, "application/octet-stream")
        .header(header::CONTENT_LENGTH, len)
        .header(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{name}\""),
        )
        .body(Body::new(FileBody {
            file,
            left: len,
            buf: Vec::new(),
        }))
        .unwrap_or_else(|_| not_found())
}
