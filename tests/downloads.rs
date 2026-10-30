//! "Get the app" (Plan 10 Task 11): `/api/downloads` lists the packages in
//! `--downloads-dir/<version>/SHA256SUMS`, and `/downloads/{name}` streams
//! only a listed one. All of it needs a signed-in learner; the local app
//! has none of it.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;
use trainer::accounts::UserRole;
use trainer::server::{CookieSecure, ServerConfig};
use trainer::web::{app, AppState, SharedModules};

const HOST: &str = "192.168.1.22:8747";
const ORIGIN: &str = "http://192.168.1.22:8747";
const VERSION: &str = env!("CARGO_PKG_VERSION");
const TAR: &[u8] = b"pretend this is a tarball";
const DEB: &[u8] = b"pretend this is a deb";

struct Rig {
    app: Router,
    cookie: String,
    _data: tempfile::TempDir,
    _dl: tempfile::TempDir,
}

fn sums_line(content: &[u8], name: &str) -> String {
    use sha2::{Digest, Sha256};
    let hex: String = Sha256::digest(content)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("{hex}  {name}\n")
}

/// A server whose downloads folder holds a tarball, a deb, an odd name and
/// a SHA256SUMS that also lists a file that is not there. `progress.db`
/// sits beside the version folder, unlisted.
async fn rig(downloads: bool) -> Rig {
    let data = tempfile::tempdir().unwrap();
    let dl = tempfile::tempdir().unwrap();
    let ver = dl.path().join(VERSION);
    std::fs::create_dir_all(&ver).unwrap();
    let tar = format!("trainer-{VERSION}-linux-x86_64.tar.gz");
    let deb = format!("trainer-{VERSION}-linux-aarch64.deb");
    let odd = format!("trainer-{VERSION}-plan9-mips.blob");
    let gone = format!("trainer-{VERSION}-windows-x86_64.msi");
    std::fs::write(ver.join(&tar), TAR).unwrap();
    std::fs::write(ver.join(&deb), DEB).unwrap();
    std::fs::write(ver.join(&odd), b"x").unwrap();
    std::fs::write(ver.join("secret.txt"), b"not listed").unwrap();
    std::fs::write(dl.path().join("progress.db"), b"private").unwrap();
    // A newer version folder must not win over the server's own.
    std::fs::create_dir_all(dl.path().join("99.0.0")).unwrap();
    let sums = [
        sums_line(TAR, &tar),
        sums_line(DEB, &deb),
        sums_line(b"x", &odd),
        sums_line(b"y", &gone),
    ]
    .concat();
    std::fs::write(ver.join("SHA256SUMS"), sums).unwrap();
    let config = ServerConfig {
        bind: "0.0.0.0:8747".parse().unwrap(),
        public_origins: vec![ORIGIN.parse().unwrap()],
        trusted_proxies: vec![],
        cookie_secure: CookieSecure::Auto,
        data_dir: data.path().to_path_buf(),
        modules_dir: Some(data.path().to_path_buf()),
        facilitator_course_scope: Default::default(),
        update_check_hours: trainer::server::DEFAULT_UPDATE_CHECK_HOURS,
        downloads_dir: downloads.then(|| dl.path().to_path_buf()),
    };
    let state = AppState::server(Arc::new(SharedModules::new(vec![], vec![])), config).unwrap();
    state
        .server
        .as_deref()
        .unwrap()
        .accounts
        .create_user(
            "sam",
            "Sam Lee",
            Some("a long enough pass"),
            &[UserRole::Learner],
        )
        .unwrap();
    let app = app(state);
    let res = app
        .clone()
        .oneshot(
            Request::post("/api/login")
                .header("host", HOST)
                .header("origin", ORIGIN)
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"username": "sam", "password": "a long enough pass"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    let cookie = res
        .headers()
        .get("set-cookie")
        .unwrap()
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_string();
    Rig {
        app,
        cookie,
        _data: data,
        _dl: dl,
    }
}

impl Rig {
    async fn get(&self, path: &str, cookie: bool) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
        let mut b = Request::get(path).header("host", HOST);
        if cookie {
            b = b.header("cookie", &self.cookie);
        }
        let res = self
            .app
            .clone()
            .oneshot(b.body(Body::empty()).unwrap())
            .await
            .unwrap();
        let (status, headers) = (res.status(), res.headers().clone());
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        (status, headers, bytes.to_vec())
    }
}

fn json_of(bytes: &[u8]) -> Value {
    serde_json::from_slice(bytes).unwrap_or(Value::Null)
}

#[tokio::test]
async fn downloads_lists_files_from_sums() {
    let r = rig(true).await;
    let (status, _, body) = r.get("/api/downloads", true).await;
    assert_eq!(status, StatusCode::OK);
    let v = json_of(&body);
    // The server's own version, not the newest folder.
    assert_eq!(v["version"], VERSION);
    let files = v["files"].as_array().unwrap();
    // The windows .msi is listed in SHA256SUMS but missing on disk: left out.
    assert_eq!(files.len(), 3, "{v}");
    let tar = files
        .iter()
        .find(|f| f["name"] == format!("trainer-{VERSION}-linux-x86_64.tar.gz"))
        .unwrap();
    assert_eq!(tar["os"], "linux");
    assert_eq!(tar["arch"], "x86_64");
    assert_eq!(tar["kind"], "tar.gz");
    assert_eq!(tar["bytes"], TAR.len());
    assert_eq!(tar["sha256"], sums_line(TAR, "x")[..64].to_string());
    let deb = files
        .iter()
        .find(|f| f["name"] == format!("trainer-{VERSION}-linux-aarch64.deb"))
        .unwrap();
    assert_eq!(
        (
            deb["os"].as_str(),
            deb["arch"].as_str(),
            deb["kind"].as_str()
        ),
        (Some("linux"), Some("aarch64"), Some("deb"))
    );
    // An unrecognised name still appears, as "other".
    let odd = files
        .iter()
        .find(|f| f["name"] == format!("trainer-{VERSION}-plan9-mips.blob"))
        .unwrap();
    assert_eq!(odd["os"], "other");
    // The address to paste into pairing: the configured public origin.
    assert_eq!(v["origin"], ORIGIN);
}

#[tokio::test]
async fn downloads_serves_a_listed_file_whole() {
    let r = rig(true).await;
    let name = format!("trainer-{VERSION}-linux-x86_64.tar.gz");
    let (status, h, body) = r.get(&format!("/downloads/{name}"), true).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, TAR);
    assert_eq!(h[header::CONTENT_TYPE], "application/octet-stream");
    assert_eq!(h[header::CONTENT_LENGTH], TAR.len().to_string());
    assert_eq!(
        h[header::CONTENT_DISPOSITION],
        format!("attachment; filename=\"{name}\"")
    );
}

#[tokio::test]
async fn downloads_refuses_unlisted_and_traversal() {
    let r = rig(true).await;
    for path in [
        "/downloads/..%2Fprogress.db".to_string(),
        "/downloads/%2e%2e%2Fprogress.db".to_string(),
        "/downloads/%2e%2e/progress.db".to_string(),
        "/downloads/../progress.db".to_string(),
        "/downloads/..".to_string(),
        "/downloads/%2e%2e".to_string(),
        "/downloads/..%5Cprogress.db".to_string(),
        // On disk beside the packages, but not in SHA256SUMS.
        "/downloads/secret.txt".to_string(),
        "/downloads/SHA256SUMS".to_string(),
        // Listed, but not on disk.
        format!("/downloads/trainer-{VERSION}-windows-x86_64.msi"),
        format!("/downloads/{VERSION}/trainer-{VERSION}-linux-x86_64.tar.gz"),
        "/downloads/nothing-here".to_string(),
    ] {
        let (status, _, _) = r.get(&path, true).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
    }
}

#[tokio::test]
async fn downloads_empty_without_dir() {
    let r = rig(false).await;
    let (status, _, body) = r.get("/api/downloads", true).await;
    assert_eq!(status, StatusCode::OK);
    let v = json_of(&body);
    assert_eq!(v["version"], VERSION);
    assert_eq!(v["files"], json!([]));
    let (status, _, _) = r
        .get(
            &format!("/downloads/trainer-{VERSION}-linux-x86_64.tar.gz"),
            true,
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn downloads_empty_when_version_folder_or_sums_missing() {
    let r = rig(true).await;
    let ver = r._dl.path().join(VERSION);
    std::fs::remove_file(ver.join("SHA256SUMS")).unwrap();
    let (_, _, body) = r.get("/api/downloads", true).await;
    assert_eq!(json_of(&body)["files"], json!([]));
    std::fs::remove_dir_all(&ver).unwrap();
    let (status, _, body) = r.get("/api/downloads", true).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json_of(&body)["files"], json!([]));
}

#[tokio::test]
async fn downloads_need_a_signed_in_learner() {
    let r = rig(true).await;
    let (status, _, _) = r.get("/api/downloads", false).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _, body) = r
        .get(
            &format!("/downloads/trainer-{VERSION}-linux-x86_64.tar.gz"),
            false,
        )
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_ne!(body, TAR);
}

#[tokio::test]
async fn local_app_has_no_downloads() {
    let data = tempfile::tempdir().unwrap();
    let state = AppState::local(
        Arc::new(SharedModules::new(vec![], vec![])),
        data.path(),
        4747,
        None,
    )
    .unwrap();
    let app = app(state);
    for path in ["/api/downloads", "/downloads/x"] {
        let res = app
            .clone()
            .oneshot(
                Request::get(path)
                    .header("host", "127.0.0.1:4747")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND, "{path}");
    }
}
