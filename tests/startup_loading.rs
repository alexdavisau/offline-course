//! The local app listens before its courses have loaded. While they load,
//! the page, its scripts, `/healthz`, `/api/theme` and `/api/me` answer at
//! once (so the window can say "Loading courses…"), and every route that
//! reads the courses waits for the load instead of seeing an empty library.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;
use trainer::web::{app, AppState, LibrarySource, SharedModules};

const PORT: u16 = 4747;
const HOST: &str = "127.0.0.1:4747";

struct Fixture {
    app: Router,
    modules: Arc<SharedModules>,
    _data: tempfile::TempDir,
}

/// A local app whose courses (`tests/fixtures`) have not loaded yet.
fn loading() -> Fixture {
    let data = tempfile::tempdir().unwrap();
    let modules = Arc::new(SharedModules::pending(LibrarySource::Local {
        modules_dir: Path::new("tests/fixtures").to_path_buf(),
        data_dir: Some(data.path().to_path_buf()),
    }));
    let state = AppState::local(modules.clone(), data.path(), PORT, None).unwrap();
    state.store.create_learner("Alex").unwrap();
    Fixture {
        app: app(state),
        modules,
        _data: data,
    }
}

async fn send(app: &Router, path: &str) -> (StatusCode, Value) {
    let req = Request::get(path)
        .header("host", HOST)
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// Within a second, or the test fails: these must not wait for the load.
async fn promptly(app: &Router, path: &str) -> (StatusCode, Value) {
    tokio::time::timeout(Duration::from_secs(1), send(app, path))
        .await
        .unwrap_or_else(|_| panic!("{path} waited for the courses to load"))
}

#[tokio::test]
async fn a_pending_library_is_empty_and_not_loaded() {
    let f = loading();
    assert!(!f.modules.is_loaded());
    assert!(f.modules.snapshot().modules.is_empty());
    let modules = f.modules.clone();
    let notes = tokio::task::spawn_blocking(move || modules.load_first())
        .await
        .unwrap();
    assert!(notes.is_empty(), "{notes:?}");
    assert!(f.modules.is_loaded());
    assert!(!f.modules.snapshot().modules.is_empty());
}

#[tokio::test]
async fn a_loaded_library_is_loaded() {
    assert!(SharedModules::new(vec![], vec![]).is_loaded());
}

#[tokio::test]
async fn module_routes_wait_for_the_load_then_list_the_courses() {
    let f = loading();
    let app = f.app.clone();
    let pending = tokio::spawn(async move { send(&app, "/api/modules").await });
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(
        !pending.is_finished(),
        "/api/modules answered before the load"
    );

    let modules = f.modules.clone();
    tokio::task::spawn_blocking(move || modules.load_first())
        .await
        .unwrap();
    let (status, v) = tokio::time::timeout(Duration::from_secs(5), pending)
        .await
        .expect("/api/modules still waiting after the load")
        .unwrap();
    assert_eq!(status, StatusCode::OK, "{v}");
    assert!(
        v.as_array().is_some_and(|a| !a.is_empty()),
        "an empty library after the load: {v}"
    );
}

#[tokio::test]
async fn the_page_health_theme_and_me_answer_while_courses_load() {
    let f = loading();
    let (status, v) = promptly(&f.app, "/healthz").await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["courses"], "loading", "{v}");
    let (status, v) = promptly(&f.app, "/api/theme").await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let (status, v) = promptly(&f.app, "/api/me").await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let (status, _) = promptly(&f.app, "/").await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = promptly(&f.app, "/app.js").await;
    assert_eq!(status, StatusCode::OK);

    let modules = f.modules.clone();
    tokio::task::spawn_blocking(move || modules.load_first())
        .await
        .unwrap();
    let (_, v) = promptly(&f.app, "/healthz").await;
    assert_eq!(v["courses"], "ready", "{v}");
}

/// A swap (a failed load reports its problem this way) ends the wait too,
/// so a load that dies never leaves requests hanging.
#[tokio::test]
async fn a_swap_ends_the_wait() {
    let f = loading();
    let app = f.app.clone();
    let pending = tokio::spawn(async move { send(&app, "/api/modules").await });
    tokio::time::sleep(Duration::from_millis(100)).await;
    f.modules.swap(vec![], vec![]);
    let (status, _) = tokio::time::timeout(Duration::from_secs(5), pending)
        .await
        .expect("still waiting after a swap")
        .unwrap();
    assert_eq!(status, StatusCode::OK);
}

/// `trainer local` says it is running before it says what loaded.
#[test]
fn trainer_local_listens_before_it_loads() {
    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};

    let data = tempfile::tempdir().unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_trainer"))
        .args([
            "local",
            "--port",
            "0",
            "--modules",
            "tests/fixtures",
            "--data-dir",
        ])
        .arg(data.path())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    // Stopped even when an assertion below panics.
    struct KillOnDrop(std::process::Child);
    impl Drop for KillOnDrop {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    let stdout = child.stdout.take().unwrap();
    let _child = KillOnDrop(child);
    let lines = BufReader::new(stdout).lines();
    let mut seen = Vec::new();
    for line in lines {
        let line = line.unwrap();
        let done = line.starts_with("loaded ");
        seen.push(line);
        if done {
            break;
        }
    }
    let running = seen
        .iter()
        .position(|l| l.starts_with("Training is running at"));
    let loaded = seen.iter().position(|l| l.starts_with("loaded "));
    assert!(
        matches!((running, loaded), (Some(r), Some(l)) if r < l),
        "{seen:#?}"
    );
}

/// `--watch` leaves a library on its first load alone: a change made while
/// it loads is not swapped in under it (the first load reads it anyway).
#[tokio::test]
async fn the_watcher_waits_for_the_first_load() {
    let modules_dir = tempfile::tempdir().unwrap();
    let data = tempfile::tempdir().unwrap();
    let modules = Arc::new(SharedModules::pending(LibrarySource::Local {
        modules_dir: modules_dir.path().to_path_buf(),
        data_dir: Some(data.path().to_path_buf()),
    }));
    trainer::watch::spawn(
        modules.clone(),
        modules_dir.path().to_path_buf(),
        trainer::watch::WatchConfig {
            poll: Duration::from_millis(10),
            settle: Duration::from_millis(10),
        },
    );
    std::fs::write(modules_dir.path().join("changed.txt"), "x").unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(
        !modules.is_loaded(),
        "the watcher swapped in a set before the first load"
    );
    let loading = modules.clone();
    tokio::task::spawn_blocking(move || loading.load_first())
        .await
        .unwrap();
    assert!(modules.is_loaded());
}

/// Not back within `ms`: the request is waiting for the courses.
async fn waits(app: &Router, path: &str, ms: u64) -> bool {
    tokio::time::timeout(Duration::from_millis(ms), send(app, path))
        .await
        .is_err()
}

/// Which requests wait while the courses load: every API route but the
/// window's own (theme, me) and every lesson image; the page's static
/// files and `/healthz` do not.
#[tokio::test]
async fn api_routes_and_lesson_images_wait_static_files_do_not() {
    let f = loading();
    for path in ["/api/modules", "/api/prefs", "/module-assets/m/img.png"] {
        assert!(
            waits(&f.app, path, 200).await,
            "{path} answered before the load"
        );
    }
    for path in [
        "/theme.css",
        "/manifest.webmanifest",
        "/healthz",
        "/api/me",
        "/api/theme",
    ] {
        promptly(&f.app, path).await;
    }
}
