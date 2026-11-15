//! Phase 17 Task 7: the installable app shell (PWA design section 3.1).
//! The server role serves a web manifest named after the deployment's app
//! name and coloured from the active theme, with Terry's four icons, and a
//! service worker that carries the build id and is always revalidated. The
//! local app has neither.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{header, HeaderMap, Method, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;
use trainer::accounts::SystemClock;
use trainer::courses::CourseStore;
use trainer::module::load_modules;
use trainer::server::{ServerConfig, ServerHooks};
use trainer::theme::ThemeStore;
use trainer::web::{app, AppState, LibrarySource, SharedModules};

const HOST: &str = "192.168.1.22:8747";
const ORIGIN: &str = "http://192.168.1.22:8747";
const LOCAL: &str = "127.0.0.1:4800";

fn peer() -> std::net::SocketAddr {
    "192.168.1.50:50000".parse().unwrap()
}

struct Env {
    _tmp: tempfile::TempDir,
    data: PathBuf,
    state: AppState,
    app: Router,
}

fn server() -> Env {
    let tmp = tempfile::tempdir().unwrap();
    let data = tmp.path().join("data");
    std::fs::create_dir_all(&data).unwrap();
    let bundled = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures_events");
    let courses =
        Arc::new(CourseStore::open(&data.join("progress.db"), Arc::new(SystemClock)).unwrap());
    let (modules, _) = SharedModules::library(LibrarySource::Server {
        modules_dir: Some(bundled.clone()),
        data_dir: data.clone(),
        courses,
    });
    let config = ServerConfig {
        bind: "0.0.0.0:8747".parse().unwrap(),
        public_origins: vec![ORIGIN.parse().unwrap()],
        trusted_proxies: Vec::new(),
        cookie_secure: Default::default(),
        data_dir: data.clone(),
        modules_dir: Some(bundled),
        facilitator_course_scope: Default::default(),
        update_check_hours: trainer::server::DEFAULT_UPDATE_CHECK_HOURS,
        downloads_dir: None,
    };
    let state = AppState::server_with(Arc::new(modules), config, ServerHooks::default()).unwrap();
    let app = app(state.clone()).layer(MockConnectInfo(peer()));
    Env {
        _tmp: tmp,
        data,
        state,
        app,
    }
}

fn local(data: &Path, modules: &Path) -> Router {
    let (loaded, errors) = load_modules(modules);
    let shared = Arc::new(SharedModules::new(loaded, errors));
    app(AppState::local(shared, data, 4800, None).unwrap()).layer(MockConnectInfo(peer()))
}

/// An anonymous GET, as a browser fetches the manifest and the worker.
async fn get(app: &Router, host: &str, path: &str) -> (StatusCode, HeaderMap, Vec<u8>) {
    let req = Request::builder()
        .method(Method::GET)
        .uri(path)
        .header("host", host)
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let headers = res.headers().clone();
    let bytes = res.into_body().collect().await.unwrap().to_bytes().to_vec();
    (status, headers, bytes)
}

fn header_of(h: &HeaderMap, name: header::HeaderName) -> &str {
    h.get(name).and_then(|v| v.to_str().ok()).unwrap_or("")
}

/// A PNG's width and height, from its IHDR chunk.
fn png_size(bytes: &[u8]) -> (u32, u32) {
    assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n", "a PNG");
    assert_eq!(&bytes[12..16], b"IHDR");
    let w = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
    let h = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
    (w, h)
}

#[tokio::test]
async fn manifest_uses_app_name_and_theme() {
    let env = server();
    let server = env.state.server.clone().unwrap();
    server
        .theme_access
        .set_app_name("Acme Learning", "test", 0)
        .unwrap();
    let store = ThemeStore::new(&env.data);
    store.set_active("studio").unwrap();
    let studio = store.get("studio").unwrap();

    let (status, headers, body) = get(&env.app, HOST, "/manifest.webmanifest").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        header_of(&headers, header::CONTENT_TYPE),
        "application/manifest+json"
    );
    assert_eq!(header_of(&headers, header::CACHE_CONTROL), "no-cache");
    let m: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(m["name"], "Acme Learning");
    assert_eq!(m["short_name"], "Acme Learning");
    assert_eq!(m["display"], "standalone");
    assert_eq!(m["start_url"], "/");
    assert_eq!(m["scope"], "/");
    // The header's colour for the status bar, the ground for the launch screen.
    assert_eq!(m["theme_color"], studio.colours.surface.as_str());
    assert_eq!(m["background_color"], studio.colours.ground.as_str());

    // A different active theme changes the colours with no restart.
    store.set_active("arcade").unwrap();
    let arcade = store.get("arcade").unwrap();
    let (_, _, body) = get(&env.app, HOST, "/manifest.webmanifest").await;
    let m2: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(m2["background_color"], arcade.colours.ground.as_str());
    assert_ne!(m2["background_color"], m["background_color"]);

    // The four icons, each a real PNG of the size it claims.
    let icons = m["icons"].as_array().unwrap();
    let srcs: Vec<&str> = icons.iter().map(|i| i["src"].as_str().unwrap()).collect();
    assert_eq!(
        srcs,
        [
            "/icons/icon-180.png",
            "/icons/icon-192.png",
            "/icons/icon-512.png",
            "/icons/icon-maskable-512.png"
        ]
    );
    for icon in icons {
        let src = icon["src"].as_str().unwrap();
        let (status, headers, bytes) = get(&env.app, HOST, src).await;
        assert_eq!(status, StatusCode::OK, "{src}");
        assert_eq!(header_of(&headers, header::CONTENT_TYPE), "image/png");
        assert_eq!(icon["type"], "image/png");
        let (w, h) = png_size(&bytes);
        assert_eq!(icon["sizes"], format!("{w}x{h}"), "{src}");
        let maskable = src.contains("maskable");
        assert_eq!(icon["purpose"], if maskable { "maskable" } else { "any" });
    }
}

#[tokio::test]
async fn sw_is_no_cache_and_carries_build_id() {
    let env = server();
    let (status, headers, body) = get(&env.app, HOST, "/sw.js").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        header_of(&headers, header::CONTENT_TYPE),
        "text/javascript; charset=utf-8"
    );
    assert_eq!(header_of(&headers, header::CACHE_CONTROL), "no-cache");
    assert_eq!(
        header_of(&headers, "service-worker-allowed".parse().unwrap()),
        "/"
    );
    let text = String::from_utf8(body).unwrap();
    assert!(!text.contains("__BUILD_ID__"), "the build id is filled in");
    assert!(
        !text.contains("__SHELL_FILES__"),
        "the shell list is filled in"
    );
    let at = text.find("const BUILD_ID = \"").expect("a build id line") + 18;
    let id = &text[at..at + 64];
    assert!(id.chars().all(|c| c.is_ascii_hexdigit()), "{id}");
    // The same build answers the same id.
    let (_, _, again) = get(&env.app, HOST, "/sw.js").await;
    assert!(String::from_utf8(again).unwrap().contains(id));
    // The shell list names the page and the app's own files, never the
    // worker itself.
    let start = text.find("const SHELL_FILES = ").unwrap() + 20;
    let end = start + text[start..].find(";\n").unwrap();
    let files: Vec<String> = serde_json::from_str(&text[start..end]).unwrap();
    for want in ["index.html", "app.js", "style.css", "icons/icon-192.png"] {
        assert!(files.iter().any(|f| f == want), "{want} in {files:?}");
    }
    assert!(!files.iter().any(|f| f == "sw.js"));
}

#[tokio::test]
async fn local_role_has_no_manifest() {
    let data = tempfile::tempdir().unwrap();
    let modules = tempfile::tempdir().unwrap();
    let app = local(data.path(), modules.path());
    for path in ["/manifest.webmanifest", "/sw.js"] {
        let (status, _, body) = get(&app, LOCAL, path).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
        let v: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(v["error"], "no such endpoint", "{path}");
    }
    // The page and its files still load as before.
    let (status, _, _) = get(&app, LOCAL, "/").await;
    assert_eq!(status, StatusCode::OK);
}
