use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;
use trainer::module::load_modules;
use trainer::web::{app, AppState, SharedModules};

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
    let modules = Arc::new(SharedModules::new(modules, load_errors));
    let mut state = AppState::local(modules, data.path(), PORT, None).unwrap();
    state.device_id = "dev-test".into();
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
    assert_eq!(mini["glyph"], Value::Null);
    assert_eq!(mini["accent"], Value::Null);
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

/// Plan 2f R3: the local app's page reads the single answer back on open,
/// so a Check's answer (right or wrong) is what the route returns, with no
/// seq (the local role has none).
#[tokio::test]
async fn local_answer_lesson_reads_its_checked_answer() {
    let f = with_learner();
    let (status, v) = send(
        &f.app,
        with_json(
            "POST",
            "/api/lessons/mini/01-hello/check",
            json!({"answer": "goodbye for now", "base_seq": null}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["passed"], false);
    let (status, v) = send(&f.app, get("/api/lessons/mini/01-hello/files/answer.txt")).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["content"], "goodbye for now");
    assert_eq!(v["seq"], Value::Null, "{v}");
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

/// Plan 2g Task 5: every new attempt records the lesson's current
/// revision, and a reload at a higher revision changes the next one.
#[tokio::test]
async fn attempt_records_the_lesson_revision() {
    let root = fixture_copy();
    let f = fixture_from(root.path());
    f.state.store.create_learner("Alex").unwrap();
    let wrong = || {
        with_json(
            "POST",
            "/api/lessons/mini/01-hello/check",
            json!({"answer": "goodbye"}),
        )
    };
    let (status, _) = send(&f.app, wrong()).await;
    assert_eq!(status, StatusCode::OK);
    let learner = f.state.store.learners().unwrap().remove(0);
    let attempts = |f: &Fixture| {
        f.state
            .store
            .events_for(&learner.id)
            .unwrap()
            .into_iter()
            .filter(|e| e.kind == trainer::progress::EventKind::Attempt)
            .collect::<Vec<_>>()
    };
    let first = attempts(&f);
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].detail["revision"], 1, "{}", first[0].detail);

    let p = hello(root.path());
    let text = std::fs::read_to_string(&p).unwrap();
    std::fs::write(&p, text.replacen("work_area", "revision = 3\nwork_area", 1)).unwrap();
    let (modules, errors) = load_modules(root.path());
    assert!(errors.is_empty(), "{errors:?}");
    f.state.modules.swap(modules, errors);
    let (status, _) = send(&f.app, wrong()).await;
    assert_eq!(status, StatusCode::OK);
    let all = attempts(&f);
    assert_eq!(all.len(), 2);
    let revisions: Vec<_> = all.iter().map(|e| e.detail["revision"].clone()).collect();
    assert!(
        revisions.contains(&json!(1)) && revisions.contains(&json!(3)),
        "{revisions:?}"
    );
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
async fn learner_create_then_second_profile() {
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
    // Local profiles (design §3.11): a second learner is a second
    // profile, the one intended change to the local app's behaviour.
    let (status, bo) = send(
        &f.app,
        with_json("POST", "/api/learner", json!({"name": "Bo"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(bo["name"], "Bo");
    assert_ne!(bo["id"], v["id"]);
    assert_eq!(f.state.store.learners().unwrap().len(), 2);
    // Without the profile cookie an existing install keeps its first learner.
    let (_, got) = send(&f.app, get("/api/learner")).await;
    assert_eq!(got["id"], v["id"]);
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
         ## Concept\n\nC.\n\n## Example\n\nE.\n\n## Try it\n\nDo it.\n\n## Check\n\nChecked.\n",
    )
    .unwrap();
    let f = fixture_from(root.path());
    assert!(
        f.state.modules.snapshot().load_errors.is_empty(),
        "{:?}",
        f.state.modules.snapshot().load_errors
    );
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

#[tokio::test]
async fn responses_forbid_framing() {
    let f = with_learner();
    let foreign_host = Request::get("/api/modules")
        .header("host", "evil.example")
        .body(Body::empty())
        .unwrap();
    let cases = [
        ("api route", get("/api/modules")),
        ("index", get("/")),
        ("asset", get("/app.js")),
        ("guard rejection", foreign_host),
    ];
    for (what, req) in cases {
        let res = f.app.clone().oneshot(req).await.unwrap();
        let h = res.headers();
        assert_eq!(h["x-frame-options"], "DENY", "{what}");
        assert_eq!(
            h["content-security-policy"], "frame-ancestors 'none'",
            "{what}"
        );
        assert_eq!(h["x-content-type-options"], "nosniff", "{what}");
    }
}

/// The fixture modules copied to a temp dir, for tests that alter them.
fn fixture_copy() -> tempfile::TempDir {
    fixture_copy_of("tests/fixtures")
}

/// A modules folder copied to a temp dir.
fn fixture_copy_of(from: &str) -> tempfile::TempDir {
    fn copy_dir(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).unwrap();
        for e in std::fs::read_dir(from).unwrap() {
            let e = e.unwrap();
            let dest = to.join(e.file_name());
            if e.file_type().unwrap().is_dir() {
                copy_dir(&e.path(), &dest);
            } else {
                std::fs::copy(e.path(), dest).unwrap();
            }
        }
    }
    let t = tempfile::tempdir().unwrap();
    copy_dir(Path::new(from), t.path());
    t
}

#[tokio::test]
async fn missing_editable_file_reads_empty() {
    let modules = fixture_copy();
    std::fs::remove_file(modules.path().join("mini/01-basics/02-file/notes.txt")).unwrap();
    let f = fixture_from(modules.path());
    f.state.store.create_learner("Alex").unwrap();
    let (status, v) = send(&f.app, get("/api/lessons/mini/02-file/files/notes.txt")).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["content"], "", "{v}");
}

#[tokio::test]
async fn unreadable_editable_file_still_errors() {
    let f = with_learner();
    let (status, _) = send(&f.app, get("/api/lessons/mini/02-file/files/notes.txt")).await;
    assert_eq!(status, StatusCode::OK);
    let who = f.state.store.learners().unwrap().remove(0);
    let path = f
        ._data
        .path()
        .join("work")
        .join(&who.id)
        .join("mini/02-file/notes.txt");
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    let (status, v) = send(&f.app, get("/api/lessons/mini/02-file/files/notes.txt")).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{v}");
}

/// `--port 0` asks the OS for a free port; the guard must compare against
/// the port actually bound, not 0.
#[test]
fn port_zero_serves_on_the_bound_port() {
    use std::io::{BufRead, BufReader, Read, Write};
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
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let url = loop {
        let line = lines.next().expect("server printed its url").unwrap();
        if let Some(rest) = line.strip_prefix("Training is running at ") {
            break rest.to_string();
        }
    };
    let addr = url
        .trim_start_matches("http://")
        .trim_end_matches('/')
        .to_string();
    let result = std::net::TcpStream::connect(&addr).map(|mut s| {
        write!(
            s,
            "GET / HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"
        )
        .unwrap();
        let mut resp = String::new();
        let _ = s.read_to_string(&mut resp);
        resp
    });
    let _ = child.kill();
    let _ = child.wait();
    let resp = result.unwrap_or_else(|e| panic!("connect to {addr}: {e}"));
    assert!(addr != "127.0.0.1:0", "printed port 0");
    assert!(resp.starts_with("HTTP/1.1 200"), "{resp}");
}

#[tokio::test]
async fn lesson_json_says_whether_it_runs() {
    let f = with_learner();
    let (_, v) = send(&f.app, get("/api/lessons/mini/02-file")).await;
    assert_eq!(v["run"], true, "{v}");
    let (_, v) = send(&f.app, get("/api/lessons/mini/01-hello")).await;
    assert_eq!(v["run"], false, "{v}");
}

#[tokio::test]
async fn lesson_json_says_whether_it_is_a_project() {
    let f = with_learner();
    let (_, v) = send(&f.app, get("/api/lessons/mini/02-file")).await;
    assert_eq!(v["project"], true, "{v}");
    let (_, v) = send(&f.app, get("/api/lessons/mini/01-hello")).await;
    assert_eq!(v["project"], false, "{v}");
}

#[tokio::test]
async fn module_detail_marks_project_lessons() {
    let f = with_learner();
    let (_, v) = send(&f.app, get("/api/modules/mini")).await;
    let lessons = &v["chapters"][0]["lessons"];
    assert_eq!(lessons[0]["project"], false, "{v}");
    assert_eq!(lessons[1]["project"], true, "{v}");
}

#[tokio::test]
async fn module_detail_has_phone_window() {
    let f = fixture_from(Path::new("tests/fixtures_offline"));
    f.state.store.create_learner("Alex").unwrap();
    // No sandbox in this state, so the command lesson is a computer one:
    // window.json-style: o1 o2 open, then n1 (online) open, c1 blocks.
    let (status, v) = send(&f.app, get("/api/modules/window")).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let phone = &v["phone"];
    assert_eq!(phone["online_open"], json!(["o1", "o2", "n1"]), "{v}");
    assert_eq!(phone["offline_open"], json!(["o1", "o2"]), "{v}");
    assert_eq!(phone["blocked_online"], "c1", "{v}");
    assert_eq!(phone["blocked_offline"], "n1", "{v}");
    assert_eq!(phone["start_on_computer"], false, "{v}");
    // The library counts what the phone can open online.
    let (_, list) = send(&f.app, get("/api/modules")).await;
    let row = list
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["id"] == "window")
        .expect("window listed");
    assert_eq!(row["phone_ready"], 3, "{list}");
}

#[tokio::test]
async fn phone_window_absent_when_signed_out() {
    let f = fixture_from(Path::new("tests/fixtures_offline"));
    let (_, v) = send(&f.app, get("/api/modules/window")).await;
    assert!(v.get("phone").is_none(), "{v}");
    let (_, list) = send(&f.app, get("/api/modules")).await;
    assert!(list[0].get("phone_ready").is_none(), "{list}");
}

#[cfg(feature = "local")]
#[tokio::test]
async fn run_returns_stdout_and_records_nothing() {
    let f = with_learner();
    let (status, _) = send(
        &f.app,
        with_json(
            "PUT",
            "/api/lessons/mini/02-file/files/notes.txt",
            json!({"content": "hi there\n"}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, v) = send(
        &f.app,
        with_json("POST", "/api/lessons/mini/02-file/run", json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(
        v,
        json!({"stdout": "hi there\n", "stderr": "", "exit_code": 0, "timed_out": false, "truncated": false, "output_lost": false})
    );
    let who = f.state.store.learners().unwrap().remove(0);
    assert!(f.state.store.events_for(&who.id).unwrap().is_empty());
}

#[cfg(feature = "local")]
#[tokio::test]
async fn run_reports_timeout() {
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
    std::fs::write(l.join("main.sh"), "").unwrap();
    std::fs::write(
        l.join("lesson.md"),
        "+++\nwork_area = \"editor\"\neditable = [\"main.sh\"]\n\n[check]\ntype = \"answer\"\nexpected = \"a\"\n\n\
         [run]\ncmd = [\"sh\", \"-c\", \"exec sleep 10\"]\ntimeout_secs = 1\n+++\n\
         # T\n\n## Concept\n\nC.\n\n## Example\n\nE.\n\n## Try it\n\nT.\n\n## Check\n\nChecked.\n",
    )
    .unwrap();
    let f = fixture_from(root.path());
    assert!(
        f.state.modules.snapshot().load_errors.is_empty(),
        "{:?}",
        f.state.modules.snapshot().load_errors
    );
    f.state.store.create_learner("Alex").unwrap();
    let start = std::time::Instant::now();
    let (status, v) = send(
        &f.app,
        with_json("POST", "/api/lessons/x/01-l/run", json!({})),
    )
    .await;
    assert!(start.elapsed() < std::time::Duration::from_secs(4));
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["timed_out"], true, "{v}");
    assert_eq!(v["exit_code"], Value::Null, "{v}");
}

#[tokio::test]
async fn run_without_run_table_404() {
    let f = with_learner();
    let (status, v) = send(
        &f.app,
        with_json("POST", "/api/lessons/mini/01-hello/run", json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{v}");
    assert_eq!(v["error"], "this lesson has nothing to run", "{v}");
}

#[tokio::test]
async fn run_needs_learner_and_origin() {
    let f = fixture();
    let (status, _) = send(
        &f.app,
        with_json("POST", "/api/lessons/mini/02-file/run", json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let f = with_learner();
    let req = bare_json("POST", "/api/lessons/mini/02-file/run")
        .header("origin", "https://evil.example")
        .body(Body::from("{}"))
        .unwrap();
    let (status, _) = send(&f.app, req).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn lesson_html_hides_check_and_serves_hint_separately() {
    let f = with_learner();
    let (_, v) = send(&f.app, get("/api/lessons/mini/01-hello")).await;
    let html = v["html"].as_str().unwrap();
    assert!(html.contains("<h2>Concept</h2>"), "{html}");
    assert!(html.contains("<h2>Try it</h2>"), "{html}");
    assert!(!html.contains("Check</h2>"), "{html}");
    assert!(!html.contains("must equal"), "{html}");
    assert!(!html.contains("Hint"), "{html}");
    assert!(!html.contains("a greeting"), "{html}");
    let hint = v["hint_html"].as_str().expect("hint_html");
    assert!(hint.contains("It's a greeting."), "{hint}");
    assert!(!hint.contains("<h2>"), "{hint}");

    let (_, v) = send(&f.app, get("/api/lessons/mini/02-file")).await;
    assert_eq!(v["hint_html"], Value::Null, "{v}");
    assert!(!v["html"].as_str().unwrap().contains("must contain exactly"));
}

fn reveal(path: &str) -> Request<Body> {
    with_json("POST", path, json!({}))
}

#[tokio::test]
async fn solution_for_answer_lesson_is_answer_txt_and_is_recorded() {
    let f = with_learner();
    let (status, v) = send(&f.app, reveal("/api/lessons/mini/01-hello/solution")).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(
        v,
        json!({"files": [{"name": "answer.txt", "content": "hello\n"}]})
    );
    let who = f.state.store.learners().unwrap().remove(0);
    let events = f.state.store.events_for(&who.id).unwrap();
    assert_eq!(events.len(), 1, "{events:?}");
    assert_eq!(events[0].kind, trainer::progress::EventKind::Revealed);
    assert_eq!(events[0].lesson_id, "mini/01-hello");
    assert_eq!(events[0].detail, json!({"revision": 1}));
}

#[tokio::test]
async fn solution_for_editor_lesson_leaves_working_copy_alone() {
    let f = with_learner();
    let (_, before) = send(&f.app, get("/api/lessons/mini/02-file/files/notes.txt")).await;
    let (status, v) = send(&f.app, reveal("/api/lessons/mini/02-file/solution")).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(
        v,
        json!({"files": [{"name": "notes.txt", "content": "done\n"}]})
    );
    let (_, after) = send(&f.app, get("/api/lessons/mini/02-file/files/notes.txt")).await;
    assert_eq!(before, after);
    assert_ne!(after["content"], "done\n");
}

#[tokio::test]
async fn solution_missing_is_404_and_not_recorded() {
    let modules = fixture_copy();
    std::fs::remove_dir_all(modules.path().join("mini/solutions/01-basics/01-hello")).unwrap();
    let f = fixture_from(modules.path());
    f.state.store.create_learner("Alex").unwrap();
    let (status, v) = send(&f.app, reveal("/api/lessons/mini/01-hello/solution")).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{v}");
    assert_eq!(v["error"], "this lesson has no solution to show", "{v}");
    let who = f.state.store.learners().unwrap().remove(0);
    assert!(f.state.store.events_for(&who.id).unwrap().is_empty());
}

#[tokio::test]
async fn solution_needs_learner_and_origin() {
    let f = fixture();
    let (status, _) = send(&f.app, reveal("/api/lessons/mini/01-hello/solution")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let f = with_learner();
    let req = bare_json("POST", "/api/lessons/mini/01-hello/solution")
        .header("origin", "https://evil.example")
        .body(Body::from("{}"))
        .unwrap();
    let (status, _) = send(&f.app, req).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

// Unix only: the data dir is reached through a Unix symlink.
#[cfg(all(feature = "local", unix))]
#[tokio::test]
async fn run_output_names_files_relative_to_the_working_copy() {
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
    std::fs::write(l.join("main.py"), "print('hi')\nraise ValueError('boom')\n").unwrap();
    std::fs::write(
        l.join("lesson.md"),
        "+++\nwork_area = \"editor\"\neditable = [\"main.py\"]\n\n[check]\ntype = \"answer\"\nexpected = \"a\"\n\n\
         [run]\ncmd = [\"python3\", \"main.py\"]\n+++\n\
         # T\n\n## Concept\n\nC.\n\n## Example\n\nE.\n\n## Try it\n\nT.\n\n## Check\n\nChecked.\n",
    )
    .unwrap();
    // The data dir is reached through a symlink, so the absolute and the
    // canonical work paths differ (as /tmp and /private/tmp do on macOS).
    let real = tempfile::tempdir().unwrap();
    let link_parent = tempfile::tempdir().unwrap();
    let link = link_parent.path().join("data");
    std::os::unix::fs::symlink(real.path(), &link).unwrap();
    let (modules, load_errors) = load_modules(root.path());
    assert!(load_errors.is_empty(), "{load_errors:?}");
    let modules = Arc::new(SharedModules::new(modules, load_errors));
    let state = AppState::local(modules, &link, PORT, None).unwrap();
    state.store.create_learner("Alex").unwrap();
    let app = app(state);
    let (status, v) = send(
        &app,
        with_json("POST", "/api/lessons/x/01-l/run", json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let stderr = v["stderr"].as_str().unwrap();
    assert!(stderr.contains("File \"main.py\""), "{stderr}");
    assert!(stderr.contains("ValueError: boom"), "{stderr}");
    for dir in [link.clone(), std::fs::canonicalize(real.path()).unwrap()] {
        assert!(
            !stderr.contains(&*dir.to_string_lossy()),
            "{dir:?} in {stderr}"
        );
    }
    assert_eq!(v["stdout"], "hi\n");
    assert_eq!(v["exit_code"], 1);
}

// --- --watch ------------------------------------------------------------

use std::time::{Duration, Instant};

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let dest = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_dir(&e.path(), &dest);
        } else {
            std::fs::copy(e.path(), dest).unwrap();
        }
    }
}

/// A temp copy of the fixture modules, served with a learner.
fn watch_fixture(watch: bool) -> (Fixture, tempfile::TempDir) {
    let root = tempfile::tempdir().unwrap();
    copy_dir(Path::new("tests/fixtures"), root.path());
    let f = fixture_from(root.path());
    f.state.store.create_learner("Alex").unwrap();
    if watch {
        trainer::watch::spawn(
            f.state.modules.clone(),
            root.path().to_path_buf(),
            trainer::watch::WatchConfig {
                poll: Duration::from_millis(50),
                settle: Duration::from_millis(100),
            },
        );
    }
    (f, root)
}

/// Polls `path` until `pred` holds on its JSON, or panics after 10 seconds.
async fn eventually(app: &Router, path: &str, pred: impl Fn(StatusCode, &Value) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let (status, v) = send(app, get(path)).await;
        if pred(status, &v) {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "timed out on {path}: {status} {v}"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

fn hello(root: &Path) -> std::path::PathBuf {
    root.join("mini/01-basics/01-hello/lesson.md")
}

#[tokio::test]
async fn watch_picks_up_an_edited_title() {
    let (f, root) = watch_fixture(true);
    let p = hello(root.path());
    let text = std::fs::read_to_string(&p).unwrap();
    std::fs::write(&p, text.replace("# Say hello", "# Say goodbye")).unwrap();
    eventually(&f.app, "/api/lessons/mini/01-hello", |s, v| {
        s == StatusCode::OK && v["title"] == "Say goodbye"
    })
    .await;
}

#[tokio::test]
async fn watch_picks_up_a_new_lesson() {
    let (f, root) = watch_fixture(true);
    let (status, _) = send(&f.app, get("/api/lessons/mini/03-new")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let src = root.path().join("mini/01-basics/01-hello");
    copy_dir(&src, &root.path().join("mini/01-basics/03-new"));
    eventually(&f.app, "/api/lessons/mini/03-new", |s, _| {
        s == StatusCode::OK
    })
    .await;
}

#[tokio::test]
async fn watch_surfaces_a_broken_lesson_as_a_load_error() {
    let (f, root) = watch_fixture(true);
    let (_, v) = send(&f.app, get("/api/load-errors")).await;
    assert_eq!(v, json!([]));
    std::fs::write(hello(root.path()), "no front matter here\n").unwrap();
    eventually(&f.app, "/api/load-errors", |_, v| {
        v.as_array().is_some_and(|a| !a.is_empty())
    })
    .await;
}

#[tokio::test]
async fn watch_keeps_recorded_progress() {
    let (f, root) = watch_fixture(true);
    let (_, v) = send(
        &f.app,
        with_json(
            "POST",
            "/api/lessons/mini/01-hello/check",
            json!({"answer": "hello"}),
        ),
    )
    .await;
    assert_eq!(v["passed"], true, "{v}");
    let p = hello(root.path());
    let text = std::fs::read_to_string(&p).unwrap();
    std::fs::write(&p, text.replace("# Say hello", "# Say goodbye")).unwrap();
    eventually(&f.app, "/api/modules/mini", |_, v| {
        v["chapters"][0]["lessons"][0]["title"] == "Say goodbye"
    })
    .await;
    let (_, v) = send(&f.app, get("/api/modules/mini")).await;
    assert_eq!(v["chapters"][0]["lessons"][0]["done"], true, "{v}");
}

#[tokio::test]
async fn without_watch_nothing_reloads() {
    let (f, root) = watch_fixture(false);
    let p = hello(root.path());
    let text = std::fs::read_to_string(&p).unwrap();
    std::fs::write(&p, text.replace("# Say hello", "# Say goodbye")).unwrap();
    // A negative cannot be polled for: wait several poll+settle periods.
    tokio::time::sleep(Duration::from_millis(1500)).await;
    let (_, v) = send(&f.app, get("/api/lessons/mini/01-hello")).await;
    assert_eq!(v["title"], "Say hello");
}

#[tokio::test]
async fn progress_needs_learner() {
    let f = fixture();
    let (status, _) = send(&f.app, get("/api/progress")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn progress_summarises_and_validates_tz() {
    let f = with_learner();
    let (status, v) = send(&f.app, get("/api/progress?tz=660")).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["xp"], 0);
    assert_eq!(v["level"], 1);
    assert_eq!(v["heat"].as_array().unwrap().len(), 112);
    assert_eq!(v["modules"][0]["total"], 2);
    assert!(v["continue"].is_null());
    let (status, _) = send(&f.app, get("/api/progress")).await;
    assert_eq!(status, StatusCode::OK);
    for bad in ["abc", "841", "-841", "1.5", ""] {
        let (status, _) = send(&f.app, get(&format!("/api/progress?tz={bad}"))).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "tz={bad:?}");
    }
    for ok in ["840", "-840"] {
        let (status, _) = send(&f.app, get(&format!("/api/progress?tz={ok}"))).await;
        assert_eq!(status, StatusCode::OK, "tz={ok}");
    }
}

#[tokio::test]
async fn hint_records_event() {
    let f = with_learner();
    let (status, _) = send(&f.app, reveal("/api/lessons/mini/01-hello/hint")).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let who = f.state.store.learners().unwrap().remove(0);
    let events = f.state.store.events_for(&who.id).unwrap();
    assert_eq!(events.len(), 1, "{events:?}");
    assert_eq!(events[0].kind, trainer::progress::EventKind::Hinted);
    assert_eq!(events[0].lesson_id, "mini/01-hello");
    assert_eq!(events[0].detail, json!({"revision": 1}));
}

#[tokio::test]
async fn hint_needs_learner_origin_and_lesson() {
    let f = fixture();
    let (status, _) = send(&f.app, reveal("/api/lessons/mini/01-hello/hint")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let f = with_learner();
    let no_origin = bare_json("POST", "/api/lessons/mini/01-hello/hint")
        .body(Body::from("{}"))
        .unwrap();
    let (status, _) = send(&f.app, no_origin).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = send(&f.app, reveal("/api/lessons/mini/99-nope/hint")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn check_reports_xp_awarded_once() {
    let f = with_learner();
    let check = |answer: &str| {
        with_json(
            "POST",
            "/api/lessons/mini/01-hello/check",
            json!({"answer": answer}),
        )
    };
    let (_, v) = send(&f.app, check("wrong")).await;
    assert_eq!(v["passed"], false);
    assert_eq!(v["xp_awarded"], 0);
    // A hint first halves the award.
    send(&f.app, reveal("/api/lessons/mini/01-hello/hint")).await;
    let (_, v) = send(&f.app, check("hello")).await;
    assert_eq!(v["passed"], true, "{v}");
    assert_eq!(v["xp_awarded"], 10);
    let (_, v) = send(&f.app, check("hello")).await;
    assert_eq!(v["passed"], true);
    assert_eq!(v["xp_awarded"], 0);
    let (_, v) = send(&f.app, get("/api/progress")).await;
    assert_eq!(v["xp"], 10);
    assert_eq!(v["mastery"]["learning"], 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_passing_checks_award_xp_once() {
    let f = with_learner();
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let app = f.app.clone();
            tokio::spawn(async move {
                let req = with_json(
                    "POST",
                    "/api/lessons/mini/01-hello/check",
                    json!({"answer": "hello"}),
                );
                send(&app, req).await
            })
        })
        .collect();
    let mut awarded = Vec::new();
    for h in handles {
        let (status, v) = h.await.unwrap();
        assert_eq!(status, StatusCode::OK, "{v}");
        awarded.push(v["xp_awarded"].as_u64().unwrap());
    }
    assert_eq!(awarded.iter().filter(|&&x| x > 0).count(), 1, "{awarded:?}");
    assert_eq!(awarded.iter().sum::<u64>(), 20);
}

#[tokio::test]
async fn lesson_json_has_chapter_strip_and_builds_on() {
    let tmp = fixture_copy();
    let p = tmp.path().join("mini/01-basics/02-file/lesson.md");
    let s = std::fs::read_to_string(&p).unwrap().replacen(
        "+++\n",
        "+++\nbuilds_on = [\"01-hello\"]\n",
        1,
    );
    std::fs::write(&p, s).unwrap();
    let f = fixture_from(tmp.path());
    f.state.store.create_learner("Alex").unwrap();
    let pass = with_json(
        "POST",
        "/api/lessons/mini/01-hello/check",
        json!({"answer": "hello"}),
    );
    assert_eq!(send(&f.app, pass).await.0, StatusCode::OK);

    let (status, v) = send(&f.app, get("/api/lessons/mini/02-file")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        v["builds_on"],
        json!([{"key": "01-hello", "title": "Say hello"}]),
        "{v}"
    );
    assert_eq!(
        v["chapter"],
        json!({
            "title": "Basics",
            "index": 1,
            "lessons": [
                {"key": "01-hello", "done": true, "project": false},
                {"key": "02-file", "done": false, "project": true},
            ],
        }),
        "{v}"
    );
    // Goal names, so the goals card shows before the first Check.
    assert_eq!(v["goals"], json!([]), "{v}");

    let (_, v) = send(&f.app, get("/api/lessons/mini/01-hello")).await;
    assert_eq!(v["builds_on"], json!([]), "{v}");
}

#[tokio::test]
async fn lesson_json_lists_criteria_goals() {
    let f = fixture_from(Path::new("modules"));
    let (status, v) = send(&f.app, get("/api/lessons/python/split-the-bill")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(v["goals"][0], "items stored with the right types", "{v}");
    assert_eq!(v["goals"].as_array().map(Vec::len), Some(5), "{v}");
    assert_eq!(v["chapter"]["lessons"][7]["project"], true, "{v}");
}

#[tokio::test]
async fn lesson_json_has_potential_xp_halved_by_a_hint() {
    let f = fixture_from(Path::new("modules"));
    f.state.store.create_learner("Alex").unwrap();
    let (_, v) = send(&f.app, get("/api/lessons/python/split-the-bill")).await;
    assert_eq!(v["xp"], 150, "{v}");
    let (status, _) = send(&f.app, reveal("/api/lessons/python/split-the-bill/hint")).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, v) = send(&f.app, get("/api/lessons/python/split-the-bill")).await;
    assert_eq!(v["xp"], 75, "{v}");
}

// ---------- theme API (Task 6) ----------

fn arcade_toml() -> String {
    std::fs::read_to_string("themes/arcade/theme.toml").unwrap()
}

/// Arcade renamed so it can be saved as a user theme.
fn mine_toml() -> String {
    arcade_toml().replace("name = \"Arcade\"", "name = \"Mine\"")
}

/// A same-origin request with a raw body.
fn with_bytes(method: &str, path: &str, body: Vec<u8>) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(path)
        .header("host", HOST)
        .header("origin", ORIGIN)
        .header("content-type", "application/octet-stream")
        .body(Body::from(body))
        .unwrap()
}

async fn save_mine(f: &Fixture) {
    let (s, v) = send(
        &f.app,
        with_json("PUT", "/api/themes/mine", json!({ "toml": mine_toml() })),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
}

fn png(len: usize) -> Vec<u8> {
    let mut b = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
    b.resize(len.max(8), 0);
    b
}

#[tokio::test]
async fn save_rejects_builtin_name() {
    let f = fixture();
    let (s, v) = send(
        &f.app,
        with_json(
            "PUT",
            "/api/themes/arcade",
            json!({ "toml": arcade_toml() }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "{v}");
    let (s, list) = send(&f.app, get("/api/themes")).await;
    assert_eq!(s, StatusCode::OK);
    let arcade = list
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "arcade")
        .unwrap();
    assert_eq!(arcade["builtin"], true, "{list}");
    assert_eq!(arcade["active"], true, "{list}");
}

#[tokio::test]
async fn save_invalid_returns_diagnostics() {
    let f = fixture();
    let bad = mine_toml().replace("#F2B544", "orange");
    let (s, v) = send(
        &f.app,
        with_json("PUT", "/api/themes/mine", json!({ "toml": bad })),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST, "{v}");
    let d = v["diagnostics"].as_array().expect("diagnostics array");
    assert!(
        d.iter()
            .any(|x| x.as_str().unwrap().contains("colours.accent")),
        "{v}"
    );
    // Nothing was written.
    let (s, _) = send(&f.app, get("/api/themes/mine")).await;
    assert_eq!(s, StatusCode::NOT_FOUND);

    save_mine(&f).await;
    let (s, v) = send(&f.app, get("/api/themes/mine")).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["toml"], mine_toml());
    assert_eq!(v["theme"]["display_name"], "Mine");
    assert_eq!(v["theme"]["colours"]["accent"], "#F2B544");
    assert_eq!(v["theme"]["fonts"]["display"], "Sora");
}

#[tokio::test]
async fn preview_reports_low_contrast() {
    let f = fixture();
    let low = mine_toml().replace("muted = \"#9AA1B5\"", "muted = \"#555555\"");
    let (s, v) = send(
        &f.app,
        with_json("POST", "/api/themes/mine/preview", json!({ "toml": low })),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["ok"], true, "{v}");
    assert!(
        v["css"].as_str().unwrap().contains("--muted: #555555"),
        "{v}"
    );
    let w: Vec<&str> = v["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_str().unwrap())
        .collect();
    assert!(
        w.iter()
            .any(|x| x.contains("muted") && x.contains("surface")),
        "{w:?}"
    );
    // Preview never saves.
    let (s, _) = send(&f.app, get("/api/themes/mine")).await;
    assert_eq!(s, StatusCode::NOT_FOUND);

    let (s, v) = send(
        &f.app,
        with_json(
            "POST",
            "/api/themes/mine/preview",
            json!({ "toml": "mode = 3" }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["ok"], false, "{v}");
    assert!(!v["diagnostics"].as_array().unwrap().is_empty(), "{v}");
}

#[tokio::test]
async fn logo_upload_rejects_svg_and_fake_png_and_oversize() {
    let f = fixture();
    save_mine(&f).await;
    let svg = b"<svg xmlns=\"http://www.w3.org/2000/svg\"><script>alert(1)</script></svg>".to_vec();
    let fake_png = b"\x89PNGnot really".to_vec();
    let cases = [
        ("svg", svg, StatusCode::BAD_REQUEST),
        ("fake png", fake_png, StatusCode::BAD_REQUEST),
        (
            "oversize",
            png(512 * 1024 + 1),
            StatusCode::PAYLOAD_TOO_LARGE,
        ),
        (
            "riff not webp",
            b"RIFF\0\0\0\0WAVEfmt ".to_vec(),
            StatusCode::BAD_REQUEST,
        ),
    ];
    for (what, body, want) in cases {
        let (s, v) = send(&f.app, with_bytes("PUT", "/api/themes/mine/logo", body)).await;
        assert_eq!(s, want, "{what}: {v}");
    }
    let (s, _) = send(&f.app, get("/theme-assets/mine/logo")).await;
    assert_eq!(s, StatusCode::NOT_FOUND, "nothing was stored");

    // At the limit is fine, and so is WebP; built-ins cannot take a logo.
    let (s, v) = send(
        &f.app,
        with_bytes("PUT", "/api/themes/mine/logo", png(512 * 1024)),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let mut webp = b"RIFF\0\0\0\0WEBPVP8 ".to_vec();
    webp.resize(64, 0);
    let (s, v) = send(&f.app, with_bytes("PUT", "/api/themes/mine/logo", webp)).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let (s, _) = send(
        &f.app,
        with_bytes("PUT", "/api/themes/arcade/logo", png(64)),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
    let (s, _) = send(
        &f.app,
        with_bytes("PUT", "/api/themes/nobody/logo", png(64)),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn uploaded_logo_served_as_image_png_with_nosniff() {
    let f = fixture();
    save_mine(&f).await;
    let (s, v) = send(&f.app, with_bytes("PUT", "/api/themes/mine/logo", png(100))).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let res = f
        .app
        .clone()
        .oneshot(get("/theme-assets/mine/logo"))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(res.headers()["content-type"], "image/png");
    assert_eq!(res.headers()["x-content-type-options"], "nosniff");
    let body = res.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(body.to_vec(), png(100));

    // The theme now reports its logo; a WebP upload replaces the PNG.
    let (_, v) = send(&f.app, get("/api/themes/mine")).await;
    assert_eq!(v["logo_url"], "/theme-assets/mine/logo", "{v}");
    let mut webp = b"RIFF\0\0\0\0WEBPVP8 ".to_vec();
    webp.resize(64, 0);
    send(&f.app, with_bytes("PUT", "/api/themes/mine/logo", webp)).await;
    let res = f
        .app
        .clone()
        .oneshot(get("/theme-assets/mine/logo"))
        .await
        .unwrap();
    assert_eq!(res.headers()["content-type"], "image/webp");
}

#[tokio::test]
async fn font_upload_rejects_bad_name_and_magic() {
    let f = fixture();
    save_mine(&f).await;
    let mut font = b"wOF2".to_vec();
    font.resize(200, 0);
    let cases = [
        (
            "bad magic",
            "/api/themes/mine/fonts/a.woff2",
            b"wOFF....".to_vec(),
            StatusCode::BAD_REQUEST,
        ),
        (
            "bad ext",
            "/api/themes/mine/fonts/a.ttf",
            font.clone(),
            StatusCode::BAD_REQUEST,
        ),
        (
            "dot name",
            "/api/themes/mine/fonts/a.b.woff2",
            font.clone(),
            StatusCode::BAD_REQUEST,
        ),
        (
            "traversal",
            "/api/themes/mine/fonts/..%2Fa.woff2",
            font.clone(),
            StatusCode::BAD_REQUEST,
        ),
        (
            "oversize",
            "/api/themes/mine/fonts/big.woff2",
            {
                let mut b = font.clone();
                b.resize(1024 * 1024 + 1, 0);
                b
            },
            StatusCode::PAYLOAD_TOO_LARGE,
        ),
        (
            "built-in",
            "/api/themes/arcade/fonts/a.woff2",
            font.clone(),
            StatusCode::CONFLICT,
        ),
    ];
    for (what, path, body, want) in cases {
        let (s, v) = send(&f.app, with_bytes("PUT", path, body)).await;
        assert_eq!(s, want, "{what}: {v}");
    }
    let (s, v) = send(
        &f.app,
        with_bytes(
            "PUT",
            "/api/themes/mine/fonts/My_Font-1.woff2",
            font.clone(),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let res = f
        .app
        .clone()
        .oneshot(get("/theme-assets/mine/fonts/My_Font-1.woff2"))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(res.headers()["content-type"], "font/woff2");

    // A theme may now use it; a missing file is a save diagnostic.
    let uses = mine_toml().replace("display = \"Sora\"", "display = \"fonts/My_Font-1.woff2\"");
    let (s, v) = send(
        &f.app,
        with_json("PUT", "/api/themes/mine", json!({ "toml": uses })),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let missing = mine_toml().replace("display = \"Sora\"", "display = \"fonts/nope.woff2\"");
    let (s, v) = send(
        &f.app,
        with_json("PUT", "/api/themes/mine", json!({ "toml": missing })),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST, "{v}");
    assert!(v["diagnostics"].to_string().contains("nope.woff2"), "{v}");
}

#[tokio::test]
async fn export_import_round_trip() {
    let f = fixture();
    save_mine(&f).await;
    let logo = png(300);
    send(
        &f.app,
        with_bytes("PUT", "/api/themes/mine/logo", logo.clone()),
    )
    .await;
    let mut font = b"wOF2".to_vec();
    font.extend((0..=255u8).cycle().take(1000));
    send(
        &f.app,
        with_bytes("PUT", "/api/themes/mine/fonts/body.woff2", font.clone()),
    )
    .await;
    let uses = mine_toml().replace("body = \"IBM Plex Sans\"", "body = \"fonts/body.woff2\"");
    let (s, v) = send(
        &f.app,
        with_json("PUT", "/api/themes/mine", json!({ "toml": uses })),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");

    let (s, doc) = send(&f.app, get("/api/themes/mine/export")).await;
    assert_eq!(s, StatusCode::OK, "{doc}");
    assert_eq!(doc["name"], "mine");
    assert_eq!(doc["toml"], uses);
    assert_eq!(doc["logo"]["type"], "image/png");
    assert_eq!(doc["fonts"][0]["file"], "body.woff2");

    // Into a fresh data directory.
    let g = fixture();
    let (s, v) = send(&g.app, with_json("POST", "/api/themes/import", doc.clone())).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["name"], "mine");
    let (_, v) = send(&g.app, get("/api/themes/mine")).await;
    assert_eq!(v["toml"], uses, "{v}");
    let res = g
        .app
        .clone()
        .oneshot(get("/theme-assets/mine/logo"))
        .await
        .unwrap();
    assert_eq!(
        res.into_body().collect().await.unwrap().to_bytes().to_vec(),
        logo
    );
    let res = g
        .app
        .clone()
        .oneshot(get("/theme-assets/mine/fonts/body.woff2"))
        .await
        .unwrap();
    assert_eq!(
        res.into_body().collect().await.unwrap().to_bytes().to_vec(),
        font
    );

    // A second import of the same name conflicts; a renamed one does not.
    let (s, _) = send(&g.app, with_json("POST", "/api/themes/import", doc.clone())).await;
    assert_eq!(s, StatusCode::CONFLICT);
    let mut renamed = doc.clone();
    renamed["name"] = json!("mine-2");
    let (s, v) = send(&g.app, with_json("POST", "/api/themes/import", renamed)).await;
    assert_eq!(s, StatusCode::OK, "{v}");

    // Imports are validated exactly as uploads are, and write nothing on failure.
    let mut svg = doc.clone();
    svg["name"] = json!("bad-logo");
    svg["logo"] = json!({ "type": "image/svg+xml", "data": "PHN2Zz48L3N2Zz4=" });
    let mut fake_font = doc.clone();
    fake_font["name"] = json!("bad-font");
    fake_font["fonts"][0]["data"] = json!("d09GRg==");
    let mut bad_file = doc.clone();
    bad_file["name"] = json!("bad-file");
    bad_file["fonts"][0]["file"] = json!("../body.woff2");
    let mut bad_b64 = doc.clone();
    bad_b64["name"] = json!("bad-b64");
    bad_b64["logo"]["data"] = json!("!!!!");
    let mut builtin = doc.clone();
    builtin["name"] = json!("arcade");
    for (what, d, want) in [
        ("svg logo", svg, StatusCode::BAD_REQUEST),
        ("fake font", fake_font, StatusCode::BAD_REQUEST),
        ("bad font file", bad_file, StatusCode::BAD_REQUEST),
        ("bad base64", bad_b64, StatusCode::BAD_REQUEST),
        ("built-in name", builtin, StatusCode::CONFLICT),
    ] {
        let name = d["name"].as_str().unwrap().to_string();
        let (s, v) = send(&g.app, with_json("POST", "/api/themes/import", d)).await;
        assert_eq!(s, want, "{what}: {v}");
        if name != "arcade" {
            let (s, _) = send(&g.app, get(&format!("/api/themes/{name}"))).await;
            assert_eq!(s, StatusCode::NOT_FOUND, "{what} left a theme behind");
        }
    }
    let names: Vec<String> = std::fs::read_dir(g.state.data_dir.join("themes"))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    let mut sorted = names.clone();
    sorted.sort();
    assert_eq!(sorted, ["mine", "mine-2"], "no stray folders");
}

#[tokio::test]
async fn theme_mutations_need_origin() {
    let f = fixture();
    save_mine(&f).await;
    let body = json!({ "toml": mine_toml() }).to_string();
    let cases: Vec<(&str, &str, Vec<u8>)> = vec![
        ("PUT", "/api/themes/mine", body.clone().into_bytes()),
        (
            "POST",
            "/api/themes/mine/preview",
            body.clone().into_bytes(),
        ),
        (
            "POST",
            "/api/themes/active",
            json!({ "name": "mine" }).to_string().into_bytes(),
        ),
        ("PUT", "/api/themes/mine/logo", png(64)),
        (
            "PUT",
            "/api/themes/mine/fonts/a.woff2",
            b"wOF2xxxx".to_vec(),
        ),
        (
            "POST",
            "/api/themes/import",
            json!({ "name": "x", "toml": mine_toml() })
                .to_string()
                .into_bytes(),
        ),
        (
            "POST",
            "/api/themes/mine/duplicate",
            json!({ "new_name": "mine-2" }).to_string().into_bytes(),
        ),
    ];
    for (method, path, b) in cases {
        for origin in [None, Some("https://evil.example")] {
            let mut r = bare_json(method, path);
            if let Some(o) = origin {
                r = r.header("origin", o);
            }
            let (s, _) = send(&f.app, r.body(Body::from(b.clone())).unwrap()).await;
            assert_eq!(
                s,
                StatusCode::FORBIDDEN,
                "{method} {path} origin {origin:?}"
            );
        }
    }
    // With an allowed origin, activation works and /api/theme follows it.
    let (s, v) = send(
        &f.app,
        with_json("POST", "/api/themes/active", json!({ "name": "mine" })),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let (_, v) = send(&f.app, get("/api/theme")).await;
    assert_eq!(v["name"], "mine");
    assert_eq!(v["builtin"], false);
    let (s, _) = send(
        &f.app,
        with_json("POST", "/api/themes/active", json!({ "name": "nobody" })),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

// ---------- theme fix round 1 ----------

#[tokio::test]
async fn duplicate_copies_logo_and_fonts() {
    let f = fixture();
    save_mine(&f).await;
    let logo = png(200);
    send(
        &f.app,
        with_bytes("PUT", "/api/themes/mine/logo", logo.clone()),
    )
    .await;
    let mut font = b"wOF2".to_vec();
    font.resize(300, 7);
    send(
        &f.app,
        with_bytes("PUT", "/api/themes/mine/fonts/head.woff2", font.clone()),
    )
    .await;
    let uses = mine_toml().replace("display = \"Sora\"", "display = \"fonts/head.woff2\"");
    let (s, v) = send(
        &f.app,
        with_json("PUT", "/api/themes/mine", json!({ "toml": uses })),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");

    let (s, v) = send(
        &f.app,
        with_json(
            "POST",
            "/api/themes/mine/duplicate",
            json!({ "new_name": "mine-2" }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["name"], "mine-2");
    let (_, v) = send(&f.app, get("/api/themes/mine-2")).await;
    assert_eq!(v["theme"]["display_name"], "Mine copy", "{v}");
    assert_eq!(v["theme"]["fonts"]["display"], "fonts/head.woff2", "{v}");
    assert_eq!(v["logo_url"], "/theme-assets/mine-2/logo", "{v}");
    for (path, want) in [
        ("/theme-assets/mine-2/logo", logo),
        ("/theme-assets/mine-2/fonts/head.woff2", font),
    ] {
        let res = f.app.clone().oneshot(get(path)).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK, "{path}");
        let body = res.into_body().collect().await.unwrap().to_bytes();
        assert_eq!(body.to_vec(), want, "{path}");
    }

    // Onto an existing name, or a built-in name: conflict.
    for target in ["mine", "mine-2", "arcade"] {
        let (s, _) = send(
            &f.app,
            with_json(
                "POST",
                "/api/themes/mine/duplicate",
                json!({ "new_name": target }),
            ),
        )
        .await;
        assert_eq!(s, StatusCode::CONFLICT, "{target}");
    }
    // Built-ins duplicate too (their fonts are vendored).
    let (s, v) = send(
        &f.app,
        with_json(
            "POST",
            "/api/themes/studio/duplicate",
            json!({ "new_name": "my-studio" }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let (_, v) = send(&f.app, get("/api/themes/my-studio")).await;
    assert_eq!(v["theme"]["display_name"], "Studio copy", "{v}");
    assert_eq!(v["builtin"], false, "{v}");

    // No Origin: refused before anything is copied.
    let req = bare_json("POST", "/api/themes/mine/duplicate")
        .body(Body::from(json!({ "new_name": "mine-3" }).to_string()))
        .unwrap();
    let (s, _) = send(&f.app, req).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = send(&f.app, get("/api/themes/mine-3")).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn radius_above_24_round_trips() {
    let f = fixture();
    let toml = mine_toml().replace("radius = 14", "radius = 28");
    let (s, v) = send(
        &f.app,
        with_json("PUT", "/api/themes/mine", json!({ "toml": toml })),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let (_, v) = send(&f.app, get("/api/themes/mine")).await;
    assert_eq!(v["theme"]["radius"], 28, "{v}");
}

#[tokio::test]
async fn reserved_names_are_refused_and_listed_broken() {
    let f = fixture();
    for name in ["active", "import"] {
        let dir = f.state.data_dir.join("themes").join(name);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("theme.toml"), mine_toml()).unwrap();
    }
    let (_, list) = send(&f.app, get("/api/themes")).await;
    for name in ["active", "import"] {
        let t = list
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["name"] == name)
            .unwrap_or_else(|| panic!("{name} listed: {list}"));
        assert!(
            t["error"].as_str().is_some_and(|e| e.contains("reserved")),
            "{t}"
        );
    }
    let (s, v) = send(
        &f.app,
        with_json(
            "POST",
            "/api/themes/arcade/duplicate",
            json!({ "new_name": "import" }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST, "{v}");
}

/// Sets a folder's modification time. Windows opens a folder only with
/// FILE_FLAG_BACKUP_SEMANTICS, and setting its time needs write access.
fn set_dir_modified(dir: &std::path::Path, t: std::time::SystemTime) {
    let mut o = std::fs::OpenOptions::new();
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        o.write(true).custom_flags(0x0200_0000); // FILE_FLAG_BACKUP_SEMANTICS
    }
    #[cfg(not(windows))]
    o.read(true);
    o.open(dir).unwrap().set_modified(t).unwrap();
}

#[tokio::test]
async fn stale_import_staging_is_swept() {
    let f = fixture();
    let stale = f.state.data_dir.join(".theme-import-stale");
    let fresh = f.state.data_dir.join(".theme-import-fresh");
    for d in [&stale, &fresh] {
        std::fs::create_dir_all(d).unwrap();
        std::fs::write(d.join("theme.toml"), "x").unwrap();
    }
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    set_dir_modified(&stale, old);
    let _ = send(&f.app, get("/api/themes")).await;
    assert!(!stale.exists(), "an hour-old staging folder is removed");
    assert!(fresh.exists(), "an in-flight staging folder is left alone");
}

#[cfg(unix)]
#[tokio::test]
async fn failed_save_leaves_no_folder() {
    use std::os::unix::fs::PermissionsExt;
    let f = fixture();
    let themes = f.state.data_dir.join("themes");
    std::fs::create_dir_all(&themes).unwrap();
    std::fs::set_permissions(&themes, std::fs::Permissions::from_mode(0o555)).unwrap();
    let (s, _) = send(
        &f.app,
        with_json("PUT", "/api/themes/mine", json!({ "toml": mine_toml() })),
    )
    .await;
    std::fs::set_permissions(&themes, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(s, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(!themes.join("mine").exists());
    let stray: Vec<_> = std::fs::read_dir(&f.state.data_dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.starts_with(".theme-import-"))
        .collect();
    assert!(stray.is_empty(), "{stray:?}");
}

#[tokio::test]
async fn theme_json_rejections_are_json_errors() {
    let f = fixture();
    for (method, path, body) in [
        ("PUT", "/api/themes/mine", "{}"),
        ("POST", "/api/themes/mine/preview", "not json"),
        ("POST", "/api/themes/active", "{\"nam\": 1}"),
        ("POST", "/api/themes/import", "[]"),
        ("POST", "/api/themes/arcade/duplicate", "{}"),
    ] {
        let req = bare_json(method, path)
            .header("origin", ORIGIN)
            .body(Body::from(body))
            .unwrap();
        let (s, v) = send(&f.app, req).await;
        assert!(s.is_client_error(), "{path}: {s}");
        assert!(
            v["error"].as_str().is_some_and(|e| !e.is_empty()),
            "{path}: {v}"
        );
    }
}

#[tokio::test]
async fn broken_theme_detail_lists_its_diagnostics() {
    let f = fixture();
    let dir = f.state.data_dir.join("themes/bad");
    std::fs::create_dir_all(&dir).unwrap();
    let toml = mine_toml().replace("radius = 14", "radius = 99");
    std::fs::write(dir.join("theme.toml"), &toml).unwrap();
    let (s, v) = send(&f.app, get("/api/themes/bad")).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    let d = v["diagnostics"].as_array().expect("diagnostics array");
    assert!(
        d.iter().any(|m| m
            .as_str()
            .unwrap()
            .contains("radius must be between 0 and 32")),
        "{v}"
    );
}

// ---- lesson images (module assets) ----

const PNG: &[u8] = b"\x89PNG\r\n\x1a\nrest-of-png";
const JPEG: &[u8] = b"\xff\xd8\xff\xe0rest-of-jpeg";
const WEBP: &[u8] = b"RIFF\x00\x00\x00\x00WEBPVP8 rest";

/// The fixtures with `mini/assets/` holding good and bad files, and the
/// hello lesson's Concept showing `extra` (a line of Markdown).
fn image_fixture(extra: &str) -> (Fixture, tempfile::TempDir) {
    let t = fixture_copy();
    let mini = t.path().join("mini");
    let assets = mini.join("assets");
    std::fs::create_dir_all(&assets).unwrap();
    std::fs::write(assets.join("dog.png"), PNG).unwrap();
    std::fs::write(assets.join("cat.jpg"), JPEG).unwrap();
    std::fs::write(assets.join("owl.webp"), WEBP).unwrap();
    std::fs::write(assets.join("evil.svg"), "<svg onload=\"x()\"/>").unwrap();
    std::fs::write(assets.join("fake.png"), "not an image").unwrap();
    std::fs::write(mini.join("secret.txt"), "secret").unwrap();
    let lesson = mini.join("01-basics/01-hello/lesson.md");
    let text = std::fs::read_to_string(&lesson).unwrap().replace(
        "A first program traditionally greets the world.",
        &format!("A first program traditionally greets the world.\n\n{extra}"),
    );
    std::fs::write(&lesson, text).unwrap();
    let f = fixture_from(t.path());
    assert!(
        f.state.modules.snapshot().load_errors.is_empty(),
        "{:?}",
        f.state.modules.snapshot().load_errors
    );
    (f, t)
}

async fn fetch_raw(app: &Router, path: &str) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
    let res = app.clone().oneshot(get(path)).await.unwrap();
    let (status, headers) = (res.status(), res.headers().clone());
    let body = res.into_body().collect().await.unwrap().to_bytes().to_vec();
    (status, headers, body)
}

#[tokio::test]
async fn module_assets_serve_images_with_a_fixed_type() {
    let (f, _t) = image_fixture("");
    for (path, ct, bytes) in [
        ("/module-assets/mini/dog.png", "image/png", PNG),
        ("/module-assets/mini/cat.jpg", "image/jpeg", JPEG),
        ("/module-assets/mini/owl.webp", "image/webp", WEBP),
    ] {
        let (s, h, body) = fetch_raw(&f.app, path).await;
        assert_eq!(s, StatusCode::OK, "{path}");
        assert_eq!(h["content-type"], ct, "{path}");
        assert_eq!(h["x-content-type-options"], "nosniff", "{path}");
        assert_eq!(body, bytes, "{path}");
    }
}

#[tokio::test]
async fn module_assets_reject_traversal_bad_types_and_missing_files() {
    let (f, _t) = image_fixture("");
    #[cfg(unix)]
    std::os::unix::fs::symlink(
        _t.path().join("mini/secret.txt"),
        _t.path().join("mini/assets/link.png"),
    )
    .unwrap();
    for bad in [
        "/module-assets/mini/..%2Fsecret.txt",
        "/module-assets/mini/%2E%2E%2Fsecret.txt",
        "/module-assets/mini/../secret.txt",
        "/module-assets/mini/assets/dog.png",
        "/module-assets/mini/.hidden.png",
        "/module-assets/mini/evil.svg",
        "/module-assets/mini/fake.png",
        "/module-assets/mini/missing.png",
        "/module-assets/mini/link.png",
        "/module-assets/nope/dog.png",
        "/module-assets/mini/dog.png/x",
    ] {
        let (s, h, body) = fetch_raw(&f.app, bad).await;
        assert!(
            s == StatusCode::NOT_FOUND || s == StatusCode::BAD_REQUEST,
            "{bad} gave {s}"
        );
        let body = String::from_utf8_lossy(&body);
        assert!(!body.contains("secret"), "{bad}");
        assert!(!body.contains("<svg"), "{bad}");
        assert!(
            !body.contains("<html"),
            "{bad} fell through to the app shell"
        );
        assert_ne!(
            h.get("content-type").map(|v| v.as_bytes()),
            Some(&b"image/svg+xml"[..])
        );
    }
}

#[tokio::test]
async fn lesson_image_renders_as_a_lazy_img_with_escaped_alt() {
    let (f, _t) = image_fixture("![A \"good\" <dog> & co](assets/dog.png)");
    let (status, v) = send(&f.app, get("/api/lessons/mini/01-hello")).await;
    assert_eq!(status, StatusCode::OK);
    let html = v["html"].as_str().unwrap();
    assert!(
        html.contains(
            "<img src=\"/module-assets/mini/dog.png\" alt=\"A &quot;good&quot; &lt;dog&gt; &amp; co\" loading=\"lazy\">"
        ),
        "{html}"
    );
}

#[tokio::test]
async fn lesson_images_outside_assets_never_become_img() {
    for md in [
        "![A remote dog](https://example.com/dog.png)",
        "![A protocol-relative dog](//example.com/dog.png)",
        "![A data dog](data:image/png;base64,AAAA)",
        "![A climbing dog](../dog.png)",
        "![A rooted dog](/module-assets/mini/dog.png)",
        "![A nested dog](assets/sub/dog.png)",
        "![A vector dog](assets/evil.svg)",
        "![A script dog](javascript:alert(1))",
    ] {
        let (f, _t) = image_fixture(md);
        let (_, v) = send(&f.app, get("/api/lessons/mini/01-hello")).await;
        let html = v["html"].as_str().unwrap();
        assert!(!html.contains("<img"), "{md}: {html}");
        assert!(html.contains(" dog"), "{md}: alt text is shown: {html}");
    }
}

#[tokio::test]
async fn hint_images_render_too() {
    let t = fixture_copy();
    let lesson = t.path().join("mini/01-basics/01-hello/lesson.md");
    let text = std::fs::read_to_string(&lesson).unwrap().replace(
        "It's a greeting.",
        "It's a greeting.\n\n![A wave](assets/dog.png)",
    );
    std::fs::write(&lesson, text).unwrap();
    let f = fixture_from(t.path());
    let (_, v) = send(&f.app, get("/api/lessons/mini/01-hello")).await;
    let hint = v["hint_html"].as_str().unwrap();
    assert!(
        hint.contains("<img src=\"/module-assets/mini/dog.png\" alt=\"A wave\""),
        "{hint}"
    );
}

#[cfg(unix)]
#[tokio::test]
async fn symlinked_assets_folder_is_not_served() {
    let t = fixture_copy();
    let mini = t.path().join("mini");
    let real = t.path().join("elsewhere");
    std::fs::create_dir_all(&real).unwrap();
    std::fs::write(real.join("dog.png"), PNG).unwrap();
    std::os::unix::fs::symlink(&real, mini.join("assets")).unwrap();
    let f = fixture_from(t.path());
    let (s, _, _) = fetch_raw(&f.app, "/module-assets/mini/dog.png").await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

// ---------- multi-answer lessons ----------

fn answers_fixture() -> Fixture {
    let f = fixture_from(Path::new("tests/fixtures_answers"));
    f.state.store.create_learner("Alex").unwrap();
    f
}

const RECEIPT: &str = "/api/lessons/multi/receipt";

#[tokio::test]
async fn answers_lesson_json_lists_boxes_and_stretch_goals() {
    let f = answers_fixture();
    let (status, v) = send(&f.app, get(RECEIPT)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        v["goals"],
        json!([
            "Total bill",
            "Who paid",
            "Table code",
            "Stretch: the word for a tip"
        ]),
        "{v}"
    );
    assert_eq!(v["stretch"], json!([false, false, false, true]), "{v}");
    assert_eq!(
        v["answer_boxes"],
        json!([
            {"label": "Total bill", "optional": false},
            {"label": "Who paid", "optional": false},
            {"label": "Table code", "optional": false},
            {"label": "Stretch: the word for a tip", "optional": true},
        ]),
        "{v}"
    );
    // A single-answer lesson has no boxes and no stretch goals.
    let f = with_learner();
    let (_, v) = send(&f.app, get("/api/lessons/mini/01-hello")).await;
    assert_eq!(v["answer_boxes"], json!([]), "{v}");
    assert_eq!(v["stretch"], json!([]), "{v}");
}

#[tokio::test]
async fn criteria_lesson_json_marks_stretch_goals() {
    let f = fixture_from(Path::new("modules"));
    let (_, v) = send(&f.app, get("/api/lessons/python/split-the-bill")).await;
    assert_eq!(
        v["stretch"],
        json!([false, false, false, false, false]),
        "{v}"
    );
}

#[tokio::test]
async fn check_with_answers_passes_saves_and_counts_the_stretch_goal() {
    let f = answers_fixture();
    let body = json!({"answers": ["84.5", "PRIYA", "T07", "gratuity"]});
    let (status, v) = send(&f.app, with_json("POST", &format!("{RECEIPT}/check"), body)).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["passed"], true, "{v}");
    assert_eq!(v["criteria"][3]["optional"], true, "{v}");
    assert_eq!(v["criteria"][3]["passed"], true, "{v}");
    assert_eq!(v["xp_awarded"], 150, "a project pass earns project XP: {v}");

    let (_, v) = send(&f.app, get(&format!("{RECEIPT}/answers"))).await;
    assert_eq!(
        v["answers"],
        json!(["84.5", "PRIYA", "T07", "gratuity"]),
        "{v}"
    );
}

#[tokio::test]
async fn check_with_some_answers_wrong_reports_each_goal() {
    let f = answers_fixture();
    let body = json!({"answers": ["80", "Priya", ""]});
    let (_, v) = send(&f.app, with_json("POST", &format!("{RECEIPT}/check"), body)).await;
    assert_eq!(v["passed"], false, "{v}");
    let goals = v["criteria"].as_array().unwrap();
    assert_eq!(goals.len(), 4);
    assert_eq!(goals[0]["name"], "Total bill");
    assert_eq!(goals[0]["passed"], false);
    assert_eq!(
        goals[0]["failures"],
        json!([r#"you answered "80", which isn't right — Add the three meals."#])
    );
    assert_eq!(goals[1]["passed"], true);
    assert_eq!(goals[2]["failures"], json!(["type an answer first"]));
    assert_eq!(
        goals[3]["failures"],
        json!([]),
        "an empty stretch box is open, not wrong"
    );
}

#[tokio::test]
async fn stretch_goal_left_empty_still_passes() {
    let f = answers_fixture();
    let body = json!({"answers": ["84.5", "Priya", "T12", ""]});
    let (_, v) = send(&f.app, with_json("POST", &format!("{RECEIPT}/check"), body)).await;
    assert_eq!(v["passed"], true, "{v}");
    assert_eq!(v["failures"], json!([]), "{v}");
}

#[tokio::test]
async fn too_many_answers_is_a_bad_request() {
    let f = answers_fixture();
    let body = json!({"answers": ["1", "2", "3", "4", "5"]});
    let (status, v) = send(&f.app, with_json("POST", &format!("{RECEIPT}/check"), body)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{v}");
}

#[tokio::test]
async fn answer_drafts_survive_a_reload_and_reset_clears_them() {
    let f = answers_fixture();
    let (_, v) = send(&f.app, get(&format!("{RECEIPT}/answers"))).await;
    assert_eq!(v["answers"], json!([]), "{v}");
    let body = json!({"answers": ["84.5", "", "T \"12\""]});
    let (status, _) = send(
        &f.app,
        with_json("PUT", &format!("{RECEIPT}/answers"), body),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (_, v) = send(&f.app, get(&format!("{RECEIPT}/answers"))).await;
    assert_eq!(v["answers"], json!(["84.5", "", "T \"12\""]), "{v}");

    // Check with no body uses the saved draft, as Check after a reload would.
    let (_, v) = send(
        &f.app,
        with_json("POST", &format!("{RECEIPT}/check"), json!({})),
    )
    .await;
    assert_eq!(v["criteria"][0]["passed"], true, "{v}");
    assert_eq!(v["criteria"][1]["passed"], false, "{v}");

    send(
        &f.app,
        with_json("POST", &format!("{RECEIPT}/reset"), json!({})),
    )
    .await;
    let (_, v) = send(&f.app, get(&format!("{RECEIPT}/answers"))).await;
    assert_eq!(v["answers"], json!([]), "{v}");
}

#[tokio::test]
async fn answer_drafts_only_for_answers_lessons() {
    let f = with_learner();
    let (status, _) = send(&f.app, get("/api/lessons/mini/01-hello/answers")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let body = json!({"answers": ["x"]});
    let (status, _) = send(
        &f.app,
        with_json("PUT", "/api/lessons/mini/01-hello/answers", body),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn show_answer_lists_each_box_with_its_answer() {
    let f = answers_fixture();
    let (status, v) = send(
        &f.app,
        with_json("POST", &format!("{RECEIPT}/solution"), json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(
        v["files"],
        json!([{
            "name": "Answers",
            "content": "Total bill: 84.50\nWho paid: priya\nTable code: T-12\nStretch: the word for a tip: gratuity\n",
        }]),
        "{v}"
    );
}

#[tokio::test]
async fn preview_check_passes_on_the_answers_fixture() {
    let f = answers_fixture();
    let (status, v) = send(
        &f.app,
        with_json("POST", &format!("{RECEIPT}/preview-check"), json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["passed"], true, "{v}");
}

#[tokio::test]
async fn single_answer_body_still_works_and_ignores_answers() {
    let f = with_learner();
    let body = json!({"answer": "hello", "answers": ["nope"]});
    let (status, v) = send(
        &f.app,
        with_json("POST", "/api/lessons/mini/01-hello/check", body),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(v["passed"], true, "{v}");
    assert!(v["criteria"].is_null(), "{v}");
}

#[tokio::test]
async fn answers_file_is_not_writable_through_the_files_route() {
    let f = answers_fixture();
    let (status, _) = send(
        &f.app,
        with_json(
            "PUT",
            &format!("{RECEIPT}/files/answers.toml"),
            json!({"content": "answers = [\"84.5\", \"Priya\", \"T12\"]"}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = send(&f.app, get(&format!("{RECEIPT}/files/answers.toml"))).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    // Nor on a lesson that isn't an answers lesson.
    let f = with_learner();
    let (status, _) = send(
        &f.app,
        with_json(
            "PUT",
            "/api/lessons/mini/02-file/files/answers.toml",
            json!({"content": "x"}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn unreadable_saved_answers_are_reported_not_hidden() {
    let f = answers_fixture();
    send(&f.app, get(RECEIPT)).await;
    let (_, v) = send(&f.app, get(&format!("{RECEIPT}/answers"))).await;
    assert!(v["problem"].is_null(), "{v}");
    let who = f.state.store.learners().unwrap().remove(0).id;
    let dir = f
        .state
        .data_dir
        .join("work")
        .join(who)
        .join("multi/receipt");
    std::fs::write(dir.join("answers.toml"), "answers = 3\n").unwrap();
    let (status, v) = send(&f.app, get(&format!("{RECEIPT}/answers"))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(v["answers"], json!([]), "{v}");
    assert!(
        v["problem"]
            .as_str()
            .is_some_and(|p| p.starts_with("answers.toml")),
        "{v}"
    );
}

#[tokio::test]
async fn check_and_answers_bodies_reject_unknown_fields() {
    let f = answers_fixture();
    let (status, _) = send(
        &f.app,
        with_json("POST", &format!("{RECEIPT}/check"), json!({"answr": ["1"]})),
    )
    .await;
    assert!(status.is_client_error(), "{status}");
    let (status, _) = send(
        &f.app,
        with_json(
            "PUT",
            &format!("{RECEIPT}/answers"),
            json!({"answers": [], "extra": 1}),
        ),
    )
    .await;
    assert!(status.is_client_error(), "{status}");
}

#[tokio::test]
async fn show_answer_skips_empty_stretch_boxes() {
    let tmp = fixture_copy_of("tests/fixtures_answers");
    std::fs::write(
        tmp.path()
            .join("multi/solutions/01-bill/01-receipt/answers.toml"),
        "answers = [\"84.50\", \"priya\", \"T-12\"]\n",
    )
    .unwrap();
    let f = fixture_from(tmp.path());
    f.state.store.create_learner("Alex").unwrap();
    let (_, v) = send(
        &f.app,
        with_json("POST", &format!("{RECEIPT}/solution"), json!({})),
    )
    .await;
    assert_eq!(
        v["files"][0]["content"], "Total bill: 84.50\nWho paid: priya\nTable code: T-12\n",
        "{v}"
    );
}

#[tokio::test]
async fn solution_names_removed_and_new_files() {
    let modules = fixture_copy();
    let lesson = modules.path().join("mini/01-basics/02-file");
    let md = std::fs::read_to_string(lesson.join("lesson.md")).unwrap();
    std::fs::write(
        lesson.join("lesson.md"),
        md.replace(
            "editable = [\"notes.txt\"]",
            "editable = [\"notes.txt\", \"old/draft.txt\"]",
        ),
    )
    .unwrap();
    std::fs::create_dir_all(lesson.join("old")).unwrap();
    std::fs::write(lesson.join("old/draft.txt"), "starter secret\n").unwrap();
    std::fs::write(
        modules
            .path()
            .join("mini/solutions/01-basics/02-file/.removed"),
        "# the task deletes the old folder\nold\n",
    )
    .unwrap();
    // Files the solution creates are listed after the starter's, as new;
    // dotfiles (a .keep placeholder) are not.
    let sol = modules.path().join("mini/solutions/01-basics/02-file");
    std::fs::create_dir_all(sol.join("archive/empty")).unwrap();
    std::fs::write(sol.join("archive/draft.txt"), "moved draft\n").unwrap();
    std::fs::write(sol.join("archive/empty/.keep"), "").unwrap();
    let f = fixture_from(modules.path());
    f.state.store.create_learner("Alex").unwrap();
    let (status, v) = send(&f.app, reveal("/api/lessons/mini/02-file/solution")).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(
        v,
        json!({"files": [
            {"name": "notes.txt", "content": "done\n"},
            {"name": "old/draft.txt", "content": "", "deleted": true},
            {"name": "archive/draft.txt", "content": "moved draft\n", "new": true}
        ]})
    );
}

/// The mini fixture's `02-file` lesson made a terminal lesson, the only kind
/// a modes list may belong to.
fn as_terminal_lesson(modules: &Path) {
    let file = modules.join("mini/01-basics/02-file/lesson.md");
    let md = std::fs::read_to_string(&file).unwrap();
    let run = "[run]\ncmd = [\"cat\", \"notes.txt\"]\n";
    assert!(md.contains("work_area = \"editor\"") && md.contains(run));
    // `[run]` is for editor lessons only.
    std::fs::write(
        &file,
        md.replace("work_area = \"editor\"", "work_area = \"terminal\"")
            .replace(run, ""),
    )
    .unwrap();
}

#[tokio::test]
async fn solution_of_a_modes_only_lesson_is_the_starter_and_its_modes() {
    // A task that only changes modes has a list and no solution folder:
    // Show answer is the starter files and the File modes entry, never a 500.
    let modules = fixture_copy();
    as_terminal_lesson(modules.path());
    std::fs::remove_dir_all(modules.path().join("mini/solutions/01-basics/02-file")).unwrap();
    std::fs::write(
        modules
            .path()
            .join("mini/solutions/01-basics/02-file.modes"),
        "600 notes.txt\n",
    )
    .unwrap();
    let starter =
        std::fs::read_to_string(modules.path().join("mini/01-basics/02-file/notes.txt")).unwrap();
    let f = fixture_from(modules.path());
    f.state.store.create_learner("Alex").unwrap();
    let (status, v) = send(&f.app, reveal("/api/lessons/mini/02-file/solution")).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(
        v,
        json!({"files": [
            {"name": "notes.txt", "content": starter},
            {"name": "File modes", "content": "notes.txt: 600 (rw-------)\n"}
        ]})
    );
}

#[tokio::test]
async fn solution_lists_file_modes_and_never_the_list_itself() {
    // A modes list beside the solution folder is shown as one "File modes"
    // entry, as `ls -l` reads them; its own name is never listed.
    let modules = fixture_copy();
    as_terminal_lesson(modules.path());
    let sol = modules.path().join("mini/solutions/01-basics/02-file");
    std::fs::create_dir_all(sol.join("bin")).unwrap();
    std::fs::write(sol.join("bin/run.sh"), "echo hi\n").unwrap();
    std::fs::write(
        modules
            .path()
            .join("mini/solutions/01-basics/02-file.modes"),
        "# chmod 600 notes.txt; chmod 750 bin/run.sh\n600 notes.txt\n750 bin/run.sh\n700 bin\n",
    )
    .unwrap();
    let f = fixture_from(modules.path());
    f.state.store.create_learner("Alex").unwrap();
    let (status, v) = send(&f.app, reveal("/api/lessons/mini/02-file/solution")).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(
        v,
        json!({"files": [
            {"name": "notes.txt", "content": "done\n"},
            {"name": "bin/run.sh", "content": "echo hi\n", "new": true},
            {"name": "File modes", "content": "notes.txt: 600 (rw-------)\nbin/run.sh: 750 (rwxr-x---)\nbin/: 700 (rwx------)\n"}
        ]})
    );
}

#[tokio::test]
async fn solution_new_files_skip_pycache_and_name_binary_files() {
    // Bundles never carry __pycache__, so Show answer doesn't list it either;
    // a solution-only file that isn't UTF-8 text is named, not shown, and
    // never turns Show answer into an error.
    let modules = fixture_copy();
    let sol = modules.path().join("mini/solutions/01-basics/02-file");
    std::fs::create_dir_all(sol.join("__pycache__")).unwrap();
    std::fs::write(sol.join("__pycache__/x.pyc"), [0x42u8, 0x0d, 0xff, 0x00]).unwrap();
    std::fs::write(sol.join("photo.bin"), [0xffu8, 0xfe, 0x00, 0x80]).unwrap();
    let f = fixture_from(modules.path());
    f.state.store.create_learner("Alex").unwrap();
    let (status, v) = send(&f.app, reveal("/api/lessons/mini/02-file/solution")).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(
        v,
        json!({"files": [
            {"name": "notes.txt", "content": "done\n"},
            {"name": "photo.bin", "content": "", "new": true, "binary": true}
        ]})
    );
}
