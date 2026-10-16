use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;
use trainer::module::load_modules;
use trainer::progress::ProgressStore;
use trainer::web::{app, AppState};
use trainer::workspace::Workspace;

const PORT: u16 = 4747;
const HOST: &str = "127.0.0.1:4747";
const ORIGIN: &str = "http://127.0.0.1:4747";

struct Fixture {
    app: Router,
    state: AppState,
    _data: tempfile::TempDir,
}

fn fixture() -> Fixture {
    fixture_from(Path::new("tests/fixtures"))
}

fn fixture_from(modules_dir: &Path) -> Fixture {
    let data = tempfile::tempdir().unwrap();
    let (modules, load_errors) = load_modules(modules_dir);
    let state = AppState {
        modules: Arc::new(modules),
        load_errors: Arc::new(load_errors),
        store: Arc::new(ProgressStore::open(&data.path().join("progress.db")).unwrap()),
        workspace: Arc::new(Workspace::new(data.path())),
        device_id: "dev-test".into(),
        port: PORT,
    };
    Fixture {
        app: app(state.clone()),
        state,
        _data: data,
    }
}

fn with_learner() -> Fixture {
    let f = fixture();
    f.state.store.create_learner("Alex").unwrap();
    f
}

async fn send(app: &Router, req: Request<Body>) -> (StatusCode, Value) {
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let v = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, v)
}

fn get(path: &str) -> Request<Body> {
    Request::get(path)
        .header("host", HOST)
        .body(Body::empty())
        .unwrap()
}

/// A JSON request without an Origin header.
fn bare_json(method: &str, path: &str) -> axum::http::request::Builder {
    Request::builder()
        .method(method)
        .uri(path)
        .header("host", HOST)
        .header("content-type", "application/json")
}

/// A same-origin JSON request, as the app's own frontend sends it.
fn with_json(method: &str, path: &str, body: Value) -> Request<Body> {
    bare_json(method, path)
        .header("origin", ORIGIN)
        .body(Body::from(body.to_string()))
        .unwrap()
}

#[tokio::test]
async fn library_lists_fixture() {
    let f = with_learner();
    let (status, v) = send(&f.app, get("/api/modules")).await;
    assert_eq!(status, StatusCode::OK);
    let mini = v
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["id"] == "mini")
        .expect("mini listed");
    assert_eq!(mini["title"], "Mini");
    assert_eq!(mini["kind"], "tech");
    assert_eq!(mini["summary"], "A tiny fixture module.");
    assert_eq!(mini["requires"], json!([]));
    assert_eq!(mini["total"], 2);
    assert_eq!(mini["done"], 0);
}

#[tokio::test]
async fn lesson_html_has_no_front_matter() {
    let f = with_learner();
    let (status, v) = send(&f.app, get("/api/lessons/mini/01-hello")).await;
    assert_eq!(status, StatusCode::OK);
    let html = v["html"].as_str().unwrap();
    assert!(html.contains("<h1>Say hello</h1>"), "{html}");
    assert!(!html.contains("+++"), "{html}");
    assert!(!html.contains("work_area"), "{html}");
    assert_eq!(v["title"], "Say hello");
    assert_eq!(v["work_area"], "answer");
    assert_eq!(v["editable"], json!([]));
    assert_eq!(v["revision"], 1);
}

#[tokio::test]
async fn check_pass_records_progress() {
    let f = with_learner();
    let (status, v) = send(
        &f.app,
        with_json(
            "POST",
            "/api/lessons/mini/01-hello/check",
            json!({"answer": "hello"}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(v["passed"], true, "{v}");

    let (_, v) = send(&f.app, get("/api/modules")).await;
    let mini = v
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["id"] == "mini")
        .unwrap();
    assert_eq!(mini["done"], 1);

    let (_, v) = send(&f.app, get("/api/modules/mini")).await;
    let lessons = &v["chapters"][0]["lessons"];
    assert_eq!(lessons[0]["key"], "01-hello");
    assert_eq!(lessons[0]["done"], true);
    assert_eq!(lessons[1]["done"], false);

    let (_, v) = send(&f.app, get("/api/lessons/mini/01-hello/files/answer.txt")).await;
    assert_eq!(v["content"], "hello");
}

#[tokio::test]
async fn check_fail_records_attempt_only() {
    let f = with_learner();
    let (status, v) = send(
        &f.app,
        with_json(
            "POST",
            "/api/lessons/mini/01-hello/check",
            json!({"answer": "goodbye"}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(v["passed"], false);
    let learner = f.state.store.learners().unwrap().remove(0);
    let events = f.state.store.events_for(&learner.id).unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].lesson_id, "mini/01-hello");
    assert_eq!(events[0].device_id, "dev-test");
    assert_eq!(events[0].module_version, "0.1.0");
}

#[tokio::test]
async fn editor_lesson_put_then_check_passes() {
    let f = with_learner();
    let (status, v) = send(&f.app, get("/api/lessons/mini/02-file/files/notes.txt")).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let (status, _) = send(
        &f.app,
        with_json(
            "PUT",
            "/api/lessons/mini/02-file/files/notes.txt",
            json!({"content": "done\n"}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (_, v) = send(
        &f.app,
        with_json("POST", "/api/lessons/mini/02-file/check", json!({})),
    )
    .await;
    assert_eq!(v["passed"], true, "{v}");

    let (status, _) = send(
        &f.app,
        with_json("POST", "/api/lessons/mini/02-file/reset", json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (_, v) = send(&f.app, get("/api/lessons/mini/02-file/files/notes.txt")).await;
    assert_ne!(v["content"], "done\n");
}

#[tokio::test]
async fn put_non_editable_403() {
    let f = with_learner();
    let (status, v) = send(
        &f.app,
        with_json(
            "PUT",
            "/api/lessons/mini/02-file/files/lesson.md",
            json!({"content": "x"}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert!(v["error"].as_str().unwrap().contains("not editable"), "{v}");
}

#[tokio::test]
async fn rejects_foreign_origin() {
    let f = with_learner();
    let req = Request::get("/api/modules")
        .header("host", HOST)
        .header("origin", "https://evil.example")
        .body(Body::empty())
        .unwrap();
    let (status, _) = send(&f.app, req).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let req = Request::get("/api/modules")
        .header("host", HOST)
        .header("origin", "http://localhost:4747")
        .body(Body::empty())
        .unwrap();
    let (status, _) = send(&f.app, req).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn rejects_foreign_host() {
    let f = with_learner();
    let req = Request::get("/api/modules")
        .header("host", "evil.example:4747")
        .body(Body::empty())
        .unwrap();
    let (status, _) = send(&f.app, req).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let req = Request::get("/").body(Body::empty()).unwrap();
    let (status, _) = send(&f.app, req).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "missing Host is rejected");
}

#[tokio::test]
async fn no_learner_401() {
    let f = fixture();
    let (status, v) = send(
        &f.app,
        with_json(
            "POST",
            "/api/lessons/mini/01-hello/check",
            json!({"answer": "hello"}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(v, json!({"error": "no learner"}));

    let (status, _) = send(&f.app, get("/api/learner")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn learner_create_then_conflict() {
    let f = fixture();
    let (status, v) = send(
        &f.app,
        with_json("POST", "/api/learner", json!({"name": "Alex"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(v["name"], "Alex");
    let (status, got) = send(&f.app, get("/api/learner")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(got["id"], v["id"]);
    let (status, _) = send(
        &f.app,
        with_json("POST", "/api/learner", json!({"name": "Bo"})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
}

#[tokio::test]
async fn preview_check_passes_on_fixture() {
    let f = fixture();
    for key in ["01-hello", "02-file"] {
        let (status, v) = send(
            &f.app,
            with_json(
                "POST",
                &format!("/api/lessons/mini/{key}/preview-check"),
                json!({}),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(v["passed"], true, "{key}: {v}");
    }
}

#[tokio::test]
async fn unknown_lesson_404_and_spa_fallback() {
    let f = with_learner();
    let (status, v) = send(&f.app, get("/api/lessons/mini/nope")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(v["error"].is_string());

    let res = f
        .app
        .clone()
        .oneshot(get("/some/client/route"))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(res.headers()["content-type"], "text/html; charset=utf-8");

    let (status, _) = send(&f.app, get("/api/load-errors")).await;
    assert_eq!(status, StatusCode::OK);
}

fn check_hello(origin: Option<&str>) -> Request<Body> {
    let mut b = bare_json("POST", "/api/lessons/mini/01-hello/check");
    if let Some(o) = origin {
        b = b.header("origin", o);
    }
    b.body(Body::from(json!({"answer": "hello"}).to_string()))
        .unwrap()
}

#[tokio::test]
async fn post_requires_allowed_origin() {
    let f = with_learner();
    let (status, _) = send(&f.app, check_hello(Some("https://evil.example"))).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "foreign origin");
    let (status, _) = send(&f.app, check_hello(None)).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "missing origin");
    let (status, _) = send(&f.app, check_hello(Some("null"))).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "null origin");
    let (status, v) = send(&f.app, check_hello(Some("http://localhost:4747"))).await;
    assert_eq!(status, StatusCode::OK, "allowed origin: {v}");
    assert_eq!(v["passed"], true);
}

#[tokio::test]
async fn websocket_upgrade_requires_origin() {
    let f = with_learner();
    let req = Request::get("/api/modules")
        .header("host", HOST)
        .header("connection", "upgrade")
        .header("upgrade", "websocket")
        .body(Body::empty())
        .unwrap();
    let (status, _) = send(&f.app, req).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn store_failure_is_500_not_first_run() {
    let f = with_learner();
    let db = f._data.path().join("progress.db");
    rusqlite::Connection::open(&db)
        .unwrap()
        .execute_batch("DROP TABLE learners;")
        .unwrap();
    let (status, v) = send(&f.app, get("/api/learner")).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{v}");
    assert!(v["error"].is_string(), "{v}");
    let (status, _) = send(&f.app, get("/api/modules")).await;
    assert_eq!(
        status,
        StatusCode::INTERNAL_SERVER_ERROR,
        "library done counts"
    );
    let (status, _) = send(&f.app, check_hello(Some(ORIGIN))).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "learner-scoped");
}

#[tokio::test]
async fn lesson_raw_html_is_escaped() {
    let root = tempfile::tempdir().unwrap();
    let m = root.path().join("x");
    let l = m.join("01-ch/01-l");
    std::fs::create_dir_all(&l).unwrap();
    std::fs::write(
        m.join("module.toml"),
        "id = \"x\"\nversion = \"1\"\ntitle = \"X\"\nkind = \"tech\"\n",
    )
    .unwrap();
    std::fs::write(m.join("01-ch/_chapter.md"), "# Ch\n").unwrap();
    std::fs::write(
        l.join("lesson.md"),
        "+++\nwork_area = \"answer\"\n\n[check]\ntype = \"answer\"\nexpected = \"a\"\n+++\n\
         # T\n\n<script>alert(1)</script>\n\nInline <b onclick=\"x()\">bold</b>.\n\n\
         ## Assignment\n\nDo it.\n\n## Check\n\nChecked.\n",
    )
    .unwrap();
    let f = fixture_from(root.path());
    assert!(f.state.load_errors.is_empty(), "{:?}", f.state.load_errors);
    let (status, v) = send(&f.app, get("/api/lessons/x/01-l")).await;
    assert_eq!(status, StatusCode::OK);
    let html = v["html"].as_str().unwrap();
    assert!(
        html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"),
        "{html}"
    );
    assert!(!html.contains("<script"), "{html}");
    assert!(!html.contains("<b "), "{html}");
}
