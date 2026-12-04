//! The `serve` role (design §3.5–3.6): its config, its Host/Origin guard,
//! `/healthz`, and the rule that no learner code ever runs on the server.

use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{header, HeaderValue, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;
use trainer::accounts::UserRole;
use trainer::module::{load_modules, WorkArea};
use trainer::progress::EventKind;
use trainer::server::{CookieSecure, IpNet, PublicOrigin, ServeArgs, ServerConfig};
use trainer::web::{app, AppRole, AppState, SharedModules};

const HOST: &str = "192.0.2.22:8747";
const ORIGIN: &str = "http://192.0.2.22:8747";
const LOCAL_ONLY: &str = "Do this in the local app";

const BODY: &str =
    "# T\n\n## Concept\n\nC.\n\n## Example\n\nE.\n\n## Try it\n\nT.\n\n## Check\n\nChecked.\n";

fn lesson(dir: &Path, front: &str) {
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join("lesson.md"), format!("+++\n{front}\n+++\n{BODY}")).unwrap();
}

/// Module `srv` has one lesson of each kind the server must tell apart;
/// module `loc` is `requires = ["local"]`.
fn modules_dir() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    let srv = root.path().join("srv");
    let ch = srv.join("01-ch");
    std::fs::create_dir_all(&ch).unwrap();
    std::fs::write(
        srv.join("module.toml"),
        "id = \"srv\"\nversion = \"1\"\ntitle = \"Srv\"\nkind = \"tech\"\n",
    )
    .unwrap();
    std::fs::write(ch.join("_chapter.md"), "# Ch\n").unwrap();
    lesson(
        &ch.join("01-answer"),
        "work_area = \"answer\"\n\n[check]\ntype = \"answer\"\nexpected = \"hello\"",
    );
    lesson(
        &ch.join("02-answers"),
        "work_area = \"answer\"\n\n[check]\ntype = \"answers\"\n\n\
         [[check.items]]\nlabel = \"First\"\nexpected = \"one\"\n\n\
         [[check.items]]\nlabel = \"Second\"\nexpected = \"two\"",
    );
    lesson(
        &ch.join("03-criteria"),
        "work_area = \"answer\"\n\n[check]\ntype = \"criteria\"\n\n\
         [[check.items]]\nname = \"Says hello\"\n[check.items.check]\ntype = \"answer\"\nexpected = \"hello\"\n\n\
         [[check.items]]\nname = \"Any case\"\n[check.items.check]\ntype = \"answer\"\nmatch = \"case_insensitive\"\nexpected = \"HELLO\"",
    );
    let cmd = ch.join("04-command");
    lesson(
        &cmd,
        "work_area = \"editor\"\neditable = [\"main.py\"]\n\n[check]\ntype = \"command\"\nrun = [\"sh\", \"-c\", \"echo ran\"]\n\n\
         [run]\ncmd = [\"sh\", \"-c\", \"echo ran\"]",
    );
    std::fs::write(cmd.join("main.py"), "print('hi')\n").unwrap();
    let sql = ch.join("05-sql");
    lesson(
        &sql,
        "work_area = \"editor\"\neditable = [\"query.sql\"]\n\n[check]\ntype = \"sql_rows\"\nseed = \"seed.sql\"\nquery = \"query.sql\"\nexpected = [[1]]",
    );
    std::fs::write(sql.join("query.sql"), "SELECT 1;\n").unwrap();
    std::fs::write(sql.join("seed.sql"), "CREATE TABLE t (x);\n").unwrap();
    let shell = ch.join("06-shell");
    lesson(
        &shell,
        "work_area = \"terminal\"\neditable = [\"notes.txt\"]\nproject = true\n\n[check]\ntype = \"file_contains\"\nfile = \"notes.txt\"\nneedles = [\"x\"]",
    );
    std::fs::write(shell.join("notes.txt"), "\n").unwrap();
    // An answer work area whose criteria include a command goal still runs
    // code, so it stays local whatever its work area.
    lesson(
        &ch.join("07-answer-command"),
        "work_area = \"answer\"\n\n[check]\ntype = \"criteria\"\n\n\
         [[check.items]]\nname = \"Says hello\"\n[check.items.check]\ntype = \"answer\"\nexpected = \"hello\"\n\n\
         [[check.items]]\nname = \"Runs\"\n[check.items.check]\ntype = \"command\"\nrun = [\"sh\", \"-c\", \"echo ran\"]",
    );

    sandbox_module(root.path());

    let loc = root.path().join("loc");
    let ch = loc.join("01-ch");
    std::fs::create_dir_all(&ch).unwrap();
    std::fs::write(
        loc.join("module.toml"),
        "id = \"loc\"\nversion = \"1\"\ntitle = \"Loc\"\nkind = \"tech\"\nrequires = [\"local\"]\n",
    )
    .unwrap();
    std::fs::write(ch.join("_chapter.md"), "# Ch\n").unwrap();
    lesson(
        &ch.join("01-answers"),
        "work_area = \"answer\"\nproject = true\n\n[check]\ntype = \"answers\"\n\n\
         [[check.items]]\nlabel = \"Only\"\nexpected = \"one\"",
    );
    let sol = loc.join("solutions/01-ch/01-answers");
    std::fs::create_dir_all(&sol).unwrap();
    std::fs::write(sol.join("answers.toml"), "answers = [\"one\"]\n").unwrap();
    root
}

/// Module `sbx`: one lesson of each editor class the sandbox tells apart,
/// and a terminal and a Neovim lesson. Each starter passes its check.
fn sandbox_module(root: &Path) {
    let sbx = root.join("sbx");
    let ch = sbx.join("01-ch");
    std::fs::create_dir_all(&ch).unwrap();
    std::fs::write(
        sbx.join("module.toml"),
        "id = \"sbx\"\nversion = \"1\"\ntitle = \"Sbx\"\nkind = \"tech\"\n",
    )
    .unwrap();
    std::fs::write(ch.join("_chapter.md"), "# Ch\n").unwrap();
    let says_hi = "import pathlib\n\
                   if 'print' not in pathlib.Path('main.py').read_text():\n    \
                   print('{\"fail\": \"main.py should print\"}')\n";
    let py = ch.join("01-python");
    lesson(
        &py,
        "work_area = \"editor\"\neditable = [\"main.py\"]\n\n\
         [check]\ntype = \"python\"\nscript = \"check.py\"\n\n[run]\npython = \"main.py\"",
    );
    std::fs::write(py.join("main.py"), "print('hi')\n").unwrap();
    std::fs::write(py.join("check.py"), says_hi).unwrap();
    let sql = ch.join("02-sql");
    lesson(
        &sql,
        "work_area = \"editor\"\neditable = [\"query.sql\"]\n\n\
         [check]\ntype = \"sql_rows\"\nseed = \"seed.sql\"\nquery = \"query.sql\"\nexpected = [[1]]\n\n\
         [run]\nsql = \"query.sql\"\nseed = \"seed.sql\"",
    );
    std::fs::write(sql.join("query.sql"), "SELECT x FROM t;\n").unwrap();
    std::fs::write(
        sql.join("seed.sql"),
        "CREATE TABLE t (x);\nINSERT INTO t VALUES (1);\n",
    )
    .unwrap();
    let sqlcheck = ch.join("03-sqlcheck");
    lesson(
        &sqlcheck,
        "work_area = \"editor\"\neditable = [\"query.sql\"]\n\n\
         [check]\ntype = \"python\"\nscript = \"check.py\"\n\n\
         [run]\nsql = \"query.sql\"\nseed = \"seed.sql\"",
    );
    std::fs::write(sqlcheck.join("query.sql"), "SELECT 1;\n").unwrap();
    std::fs::write(sqlcheck.join("seed.sql"), "CREATE TABLE t (x);\n").unwrap();
    std::fs::write(
        sqlcheck.join("check.py"),
        "import sqlite3\n\
         rows = sqlite3.connect(':memory:').execute(open('query.sql').read()).fetchall()\n\
         if rows != [(1,)]:\n    print('{\"fail\": \"one row holding 1\"}')\n",
    )
    .unwrap();
    let cmd = ch.join("04-command");
    lesson(
        &cmd,
        "work_area = \"editor\"\neditable = [\"main.py\"]\n\n\
         [check]\ntype = \"command\"\nrun = [\"sh\", \"-c\", \"echo ran\"]",
    );
    std::fs::write(cmd.join("main.py"), "print('hi')\n").unwrap();
    let run_cmd = ch.join("05-run-cmd");
    lesson(
        &run_cmd,
        "work_area = \"editor\"\neditable = [\"main.py\"]\n\n\
         [check]\ntype = \"python\"\nscript = \"check.py\"\n\n\
         [run]\ncmd = [\"sh\", \"-c\", \"echo ran\"]",
    );
    std::fs::write(run_cmd.join("main.py"), "print('hi')\n").unwrap();
    std::fs::write(run_cmd.join("check.py"), says_hi).unwrap();
    let term = ch.join("06-terminal");
    lesson(
        &term,
        "work_area = \"terminal\"\neditable = [\"notes.txt\"]\n\n\
         [check]\ntype = \"file_contains\"\nfile = \"notes.txt\"\nneedles = [\"x\"]",
    );
    std::fs::write(term.join("notes.txt"), "x\n").unwrap();
    let nvim = ch.join("07-neovim");
    lesson(
        &nvim,
        "work_area = \"neovim\"\neditable = [\"notes.txt\"]\nproject = true\n\n\
         [check]\ntype = \"file_equals\"\nfile = \"notes.txt\"\nexpected = \"x\"",
    );
    std::fs::write(nvim.join("notes.txt"), "x\n").unwrap();
    let file = ch.join("08-file-editor");
    lesson(
        &file,
        "work_area = \"editor\"\neditable = [\"notes.txt\"]\n\n\
         [check]\ntype = \"file_contains\"\nfile = \"notes.txt\"\nneedles = [\"x\"]",
    );
    std::fs::write(file.join("notes.txt"), "x\n").unwrap();
    let mixed = ch.join("09-mixed");
    lesson(
        &mixed,
        "work_area = \"editor\"\neditable = [\"main.py\"]\n\n\
         [check]\ntype = \"criteria\"\n\n\
         [[check.items]]\nname = \"Prints\"\n[check.items.check]\ntype = \"python\"\nscript = \"check.py\"\n\n\
         [[check.items]]\nname = \"Runs\"\n[check.items.check]\ntype = \"command\"\nrun = [\"sh\", \"-c\", \"echo ran\"]\n\n\
         [run]\npython = \"main.py\"",
    );
    std::fs::write(mixed.join("main.py"), "print('hi')\n").unwrap();
    std::fs::write(mixed.join("check.py"), says_hi).unwrap();
}

fn config(data: &Path, modules: &Path, origins: &[&str]) -> ServerConfig {
    ServerConfig {
        bind: "0.0.0.0:8747".parse().unwrap(),
        public_origins: origins.iter().map(|o| o.parse().unwrap()).collect(),
        trusted_proxies: vec![],
        cookie_secure: CookieSecure::Auto,
        data_dir: data.to_path_buf(),
        modules_dir: Some(modules.to_path_buf()),
        facilitator_course_scope: Default::default(),
        update_check_hours: trainer::server::DEFAULT_UPDATE_CHECK_HOURS,
        downloads_dir: None,
    }
}

struct Server {
    /// The app as a signed-in learner sees it: every request carries the
    /// session cookie.
    app: Router,
    state: AppState,
    /// The signed-in user, whose id the server records events under.
    user_id: String,
    data: tempfile::TempDir,
    _modules: Option<tempfile::TempDir>,
}

fn server_with(origins: &[&str]) -> Server {
    let modules = modules_dir();
    let path = modules.path().to_path_buf();
    server_over_with(&path, Some(modules), origins)
}

/// A server over the modules in `dir`; `keep` holds a fixture's folder.
fn server_over_with(dir: &Path, keep: Option<tempfile::TempDir>, origins: &[&str]) -> Server {
    server_built(dir, keep, origins, |_| {})
}

/// [`server_over_with`], with `setup` applied to the state before the app
/// is made (a sandbox, say).
fn server_built(
    dir: &Path,
    keep: Option<tempfile::TempDir>,
    origins: &[&str],
    setup: impl FnOnce(&mut AppState),
) -> Server {
    let data = tempfile::tempdir().unwrap();
    let (loaded, errors) = load_modules(dir);
    assert!(errors.is_empty(), "{errors:?}");
    let shared = Arc::new(SharedModules::new(loaded, errors));
    let mut state = AppState::server(shared, config(data.path(), dir, origins)).unwrap();
    setup(&mut state);
    let server = state.server.as_ref().unwrap();
    let user = server
        .accounts
        .create_user("alex", "Alex", None, &[UserRole::Learner])
        .unwrap();
    let (secret, _) = server.sessions.create(&user.id).unwrap();
    let cookie: HeaderValue = format!("trainer_session={secret}").parse().unwrap();
    let app = app(state.clone()).layer(axum::middleware::map_request(
        move |mut req: Request<Body>| {
            let cookie = cookie.clone();
            async move {
                req.headers_mut().insert(header::COOKIE, cookie);
                req
            }
        },
    ));
    Server {
        app,
        state,
        user_id: user.id,
        data,
        _modules: keep,
    }
}

fn server() -> Server {
    server_with(&[ORIGIN])
}

async fn send(app: &Router, req: Request<Body>) -> (StatusCode, Value) {
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

fn get(path: &str) -> Request<Body> {
    Request::get(path)
        .header("host", HOST)
        .body(Body::empty())
        .unwrap()
}

fn json_req(method: &str, path: &str, body: Value) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(path)
        .header("host", HOST)
        .header("origin", ORIGIN)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap()
}

fn upgrade(path: &str) -> Request<Body> {
    Request::get(path)
        .header("host", HOST)
        .header("origin", ORIGIN)
        .header("connection", "upgrade")
        .header("upgrade", "websocket")
        .header("sec-websocket-version", "13")
        .header("sec-websocket-key", "dGhlIHNhbXBsZSBub25jZQ==")
        .body(Body::empty())
        .unwrap()
}

async fn assert_local_only(app: &Router, req: Request<Body>) {
    let what = format!("{} {}", req.method(), req.uri());
    let (status, v) = send(app, req).await;
    assert_eq!(status, StatusCode::CONFLICT, "{what}: {v}");
    assert_eq!(v["error"], LOCAL_ONLY, "{what}");
}

/// Every acting route on a lesson, as the frontend sends it.
fn acting_requests(id: &str, key: &str, file: &str) -> Vec<Request<Body>> {
    let base = format!("/api/lessons/{id}/{key}");
    vec![
        json_req("POST", &format!("{base}/check"), json!({})),
        json_req("POST", &format!("{base}/run"), json!({})),
        json_req(
            "PUT",
            &format!("{base}/files/{file}"),
            json!({"content": "x"}),
        ),
        json_req("PUT", &format!("{base}/answers"), json!({"answers": []})),
        json_req("POST", &format!("{base}/reset"), json!({})),
        json_req("POST", &format!("{base}/solution"), json!({})),
        json_req("POST", &format!("{base}/hint"), json!({})),
        json_req("POST", &format!("{base}/preview-check"), json!({})),
        upgrade(&format!("/api/pty/{id}/{key}")),
        json_req("POST", &format!("/api/pty/{id}/{key}/ready"), json!({})),
    ]
}

#[tokio::test]
async fn server_role_never_runs_learner_code() {
    let s = server();
    for req in [
        json_req("POST", "/api/lessons/srv/04-command/run", json!({})),
        json_req("POST", "/api/lessons/srv/04-command/check", json!({})),
        json_req("POST", "/api/lessons/srv/05-sql/check", json!({})),
        json_req(
            "POST",
            "/api/lessons/srv/04-command/preview-check",
            json!({}),
        ),
        // Preview runs any check, so even an answer lesson's is refused.
        json_req(
            "POST",
            "/api/lessons/srv/01-answer/preview-check",
            json!({}),
        ),
        upgrade("/api/pty/srv/06-shell"),
        // The pane's trust preflight answers as the socket does.
        json_req("POST", "/api/pty/srv/06-shell/ready", json!({})),
    ] {
        assert_local_only(&s.app, req).await;
    }
    // Every other acting route on a lesson that runs code is refused too.
    for key in ["04-command", "05-sql", "06-shell"] {
        let file = if key == "05-sql" {
            "query.sql"
        } else {
            "main.py"
        };
        for req in acting_requests("srv", key, file) {
            assert_local_only(&s.app, req).await;
        }
    }
    assert!(s.state.store.events_for(&s.user_id).unwrap().is_empty());
    assert!(!s.data.path().join("work").exists());
    // Quitting is the local app's alone: the server has no such route.
    let (status, _) = send(&s.app, json_req("POST", "/api/local/quit", json!({}))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn answer_lesson_checks_on_server() {
    let s = server();
    for (key, body) in [
        ("01-answer", json!({"answer": "hello"})),
        ("02-answers", json!({"answers": ["one", "two"]})),
        ("03-criteria", json!({"answer": "hello"})),
    ] {
        let path = format!("/api/lessons/srv/{key}/check");
        let (status, v) = send(&s.app, json_req("POST", &path, body)).await;
        assert_eq!(status, StatusCode::OK, "{key}: {v}");
        assert_eq!(v["passed"], true, "{key}: {v}");
    }
    // A wrong answer is checked from the body too, and fails.
    let (_, v) = send(
        &s.app,
        json_req(
            "POST",
            "/api/lessons/srv/01-answer/check",
            json!({"answer": "bye"}),
        ),
    )
    .await;
    assert_eq!(v["passed"], false, "{v}");

    // Drafts are kept in the database (Task 7), never in a working copy.
    let (status, _) = send(
        &s.app,
        json_req(
            "PUT",
            "/api/lessons/srv/02-answers/answers",
            json!({"answers": ["one"]}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, v) = send(&s.app, get("/api/lessons/srv/02-answers/answers")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(v["answers"], json!(["one"]));
    let (status, _) = send(
        &s.app,
        json_req("POST", "/api/lessons/srv/01-answer/reset", json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let events = s.state.store.events_for(&s.user_id).unwrap();
    for key in ["01-answer", "02-answers", "03-criteria"] {
        let lesson_id = format!("srv/{key}");
        assert!(
            events
                .iter()
                .any(|e| e.lesson_id == lesson_id && e.kind == EventKind::Passed),
            "no pass for {key}"
        );
    }
    assert!(!s.data.path().join("work").exists());
}

/// Plan 2g Task 5, the server half of `attempt_records_the_lesson_revision`
/// (tests/api.rs): the shared handler writes the same key in this role.
#[tokio::test]
async fn attempt_records_the_lesson_revision() {
    let modules = modules_dir();
    let dir = modules.path().to_path_buf();
    let s = server_over_with(&dir, Some(modules), &[ORIGIN]);
    let wrong = || {
        json_req(
            "POST",
            "/api/lessons/srv/01-answer/check",
            json!({"answer": "bye"}),
        )
    };
    let attempts = |s: &Server| {
        s.state
            .store
            .events_for(&s.user_id)
            .unwrap()
            .into_iter()
            .filter(|e| e.kind == EventKind::Attempt)
            .map(|e| e.detail["revision"].clone())
            .collect::<Vec<_>>()
    };
    let (status, v) = send(&s.app, wrong()).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(attempts(&s), vec![json!(1)]);

    let p = dir.join("srv/01-ch/01-answer/lesson.md");
    let text = std::fs::read_to_string(&p).unwrap();
    std::fs::write(&p, text.replacen("work_area", "revision = 3\nwork_area", 1)).unwrap();
    let (loaded, errors) = load_modules(&dir);
    assert!(errors.is_empty(), "{errors:?}");
    s.state.modules.swap(loaded, errors);
    let (status, v) = send(&s.app, wrong()).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let got = attempts(&s);
    assert_eq!(got.len(), 2);
    assert!(
        got.contains(&json!(1)) && got.contains(&json!(3)),
        "{got:?}"
    );
}

/// The card for module `id` in `GET /api/modules`.
async fn card(app: &Router, id: &str) -> Value {
    let (_, cards) = send(app, get("/api/modules")).await;
    cards
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["id"] == id)
        .cloned()
        .unwrap_or_else(|| panic!("no card {id}: {cards}"))
}

#[tokio::test]
async fn answer_lessons_run_on_server_whatever_requires() {
    let s = server();
    let base = "/api/lessons/loc/01-answers";
    let (status, v) = send(&s.app, get(base)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(v["runs_here"], true, "{v}");
    assert_eq!(v["local_reason"], Value::Null);

    // Its boxes are saved and read back.
    let (status, v) = send(
        &s.app,
        json_req(
            "PUT",
            &format!("{base}/answers"),
            json!({"answers": ["on"]}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let (status, v) = send(&s.app, get(&format!("{base}/answers"))).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["answers"], json!(["on"]));

    // Hint, check, reveal and reset.
    let (status, _) = send(&s.app, json_req("POST", &format!("{base}/hint"), json!({}))).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, v) = send(
        &s.app,
        json_req(
            "POST",
            &format!("{base}/check"),
            json!({"answers": ["one"]}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["passed"], true, "{v}");
    let (status, v) = send(
        &s.app,
        json_req("POST", &format!("{base}/solution"), json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["files"][0]["content"], "Only: one\n", "{v}");
    let (status, _) = send(
        &s.app,
        json_req("POST", &format!("{base}/reset"), json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (_, v) = send(&s.app, get(&format!("{base}/answers"))).await;
    assert_eq!(v["answers"], json!([]), "{v}");

    let events = s.state.store.events_for(&s.user_id).unwrap();
    for kind in [EventKind::Hinted, EventKind::Passed, EventKind::Revealed] {
        assert!(
            events
                .iter()
                .any(|e| e.lesson_id == "loc/01-answers" && e.kind == kind),
            "no {kind:?} event"
        );
    }

    // `requires` is only a hint now: the card and the module page start.
    let loc = card(&s.app, "loc").await;
    assert_eq!(loc["runs_here"], true, "{loc}");
    assert_eq!(loc["local_lessons"], 0, "{loc}");
    let (_, detail) = send(&s.app, get("/api/modules/loc")).await;
    assert_eq!(detail["runs_here"], true);
    assert_eq!(detail["local_lessons"], 0);
    assert_eq!(detail["chapters"][0]["lessons"][0]["runs_here"], true);
    assert!(!s.data.path().join("work").exists());
}

#[tokio::test]
async fn code_lessons_still_local_on_server() {
    let s = server();
    for key in ["04-command", "07-answer-command"] {
        for req in acting_requests("srv", key, "main.py") {
            assert_local_only(&s.app, req).await;
        }
        let (status, v) = send(&s.app, get(&format!("/api/lessons/srv/{key}/answers"))).await;
        assert_eq!(status, StatusCode::CONFLICT, "{key}: {v}");
    }
    let (_, v) = send(&s.app, get("/api/lessons/srv/07-answer-command")).await;
    assert_eq!(v["runs_here"], false, "{v}");
    assert_eq!(v["local_reason"], "this lesson runs code on your computer");
    assert_local_only(&s.app, upgrade("/api/pty/srv/04-command")).await;
    let (_, v) = send(&s.app, get("/api/lessons/srv/04-command")).await;
    assert_eq!(v["runs_here"], false);
    assert_eq!(v["local_reason"], "this lesson runs code on your computer");
    let (_, v) = send(&s.app, get("/api/lessons/srv/01-answer")).await;
    assert_eq!(v["runs_here"], true);
    assert_eq!(v["local_reason"], Value::Null);

    // `srv` has three answer lessons and four that run code or a terminal.
    let srv = card(&s.app, "srv").await;
    assert_eq!(srv["runs_here"], true, "{srv}");
    assert_eq!(srv["total"], 7, "{srv}");
    assert_eq!(srv["local_lessons"], 4, "{srv}");
    let (_, detail) = send(&s.app, get("/api/modules/srv")).await;
    assert_eq!(detail["local_lessons"], 4);
    assert!(s.state.store.events_for(&s.user_id).unwrap().is_empty());
    assert!(!s.data.path().join("work").exists());
}

/// Over the bundled modules, the server runs exactly the lessons that
/// `runs_on_server` admits (the predicate the API uses), and every answer
/// lesson is among them. Nothing is counted from a fixed total, so a new
/// course changes no expectation here.
#[tokio::test]
async fn bundled_answer_lessons_all_run_on_server() {
    use trainer::check::runs_on_server;
    let modules = Path::new(env!("CARGO_MANIFEST_DIR")).join("modules");
    let s = server_over_with(&modules, None, &[ORIGIN]);
    let set = s.state.modules.snapshot();
    let (on_disk, errors) = load_modules(&modules);
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(
        set.modules.len(),
        on_disk.len(),
        "every bundled module is served"
    );
    for m in set.modules.iter() {
        let path = format!("/api/modules/{}", m.id);
        let (status, detail) = send(&s.app, get(&path)).await;
        assert_eq!(status, StatusCode::OK, "{path}");
        let rows: Vec<Value> = detail["chapters"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|c| c["lessons"].as_array().unwrap().clone())
            .collect();
        let mut module_local = 0;
        for (l, row) in m.lessons().zip(&rows) {
            assert_eq!(row["key"], l.key.as_str());
            let here = runs_on_server(l, false).is_ok();
            assert_eq!(row["runs_here"], here, "{}/{}", m.id, l.key);
            // Only answer-style work runs on a server without a sandbox.
            assert!(
                !here || matches!(l.work_area, WorkArea::Answer | WorkArea::Story),
                "{}/{}: {:?} runs here",
                m.id,
                l.key,
                l.work_area
            );
            // Every answer lesson runs here.
            assert!(
                l.work_area != WorkArea::Answer || here,
                "{}/{}: an answer lesson stays local",
                m.id,
                l.key
            );
            if !here {
                module_local += 1;
            }
        }
        assert_eq!(rows.len(), m.lessons().count(), "{}", m.id);
        let c = card(&s.app, &m.id).await;
        assert_eq!(c["local_lessons"], module_local, "{}", m.id);
        assert_eq!(c["runs_here"], module_local < rows.len(), "{}", m.id);
    }
}

#[tokio::test]
async fn server_guard_allows_configured_origins_only() {
    let s = server();
    let req = Request::get("/api/modules")
        .header("host", "evil.example")
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(&s.app, req).await.0, StatusCode::FORBIDDEN);

    let hint = || json_req("POST", "/api/lessons/srv/01-answer/hint", json!({}));
    assert_eq!(send(&s.app, hint()).await.0, StatusCode::NO_CONTENT);

    // The local app's names are not this server's.
    for (host, origin) in [
        (HOST, "http://127.0.0.1:8747"),
        (HOST, "https://192.0.2.22:8747"),
        ("localhost:8747", ORIGIN),
    ] {
        let mut req = hint();
        req.headers_mut().insert("host", host.parse().unwrap());
        req.headers_mut().insert("origin", origin.parse().unwrap());
        assert_eq!(
            send(&s.app, req).await.0,
            StatusCode::FORBIDDEN,
            "{host} {origin}"
        );
    }
    // A POST must still carry an Origin.
    let mut req = hint();
    req.headers_mut().remove("origin");
    assert_eq!(send(&s.app, req).await.0, StatusCode::FORBIDDEN);
}

#[test]
fn server_config_reads_public_origins_and_trusted_proxies() {
    let data = tempfile::tempdir().unwrap();
    std::fs::write(
        data.path().join("config.toml"),
        "[theme]\nactive = \"default\"\n\n[server]\n\
         public_origins = [\"http://192.0.2.22:8747\", \"https://trainer.example.org\"]\n\
         trusted_proxies = [\"172.18.0.0/16\", \"192.168.1.10\"]\n\
         cookie_secure = \"always\"\n",
    )
    .unwrap();
    let c = ServerConfig::load(data.path(), ServeArgs::default()).unwrap();
    let origins: Vec<String> = c.public_origins.iter().map(PublicOrigin::origin).collect();
    assert_eq!(
        origins,
        ["http://192.0.2.22:8747", "https://trainer.example.org"]
    );
    assert_eq!(c.trusted_proxies.len(), 2);
    assert_eq!(c.cookie_secure, CookieSecure::Always);
    assert_eq!(c.bind, "0.0.0.0:8747".parse().unwrap());
    assert_eq!(c.data_dir, data.path());
    // No --modules: the deployed server starts with no courses (Plan 2e.1).
    assert_eq!(c.modules_dir, None);

    // A flag given at all replaces that list; the other list stays.
    let args = ServeArgs {
        public_origins: vec!["http://10.0.0.5:8747".into()],
        bind: Some("127.0.0.1:9000".parse().unwrap()),
        modules: Some("/m".into()),
        ..ServeArgs::default()
    };
    let c = ServerConfig::load(data.path(), args).unwrap();
    assert_eq!(c.public_origins.len(), 1);
    assert_eq!(c.public_origins[0].host_header(), "10.0.0.5:8747");
    assert_eq!(c.trusted_proxies.len(), 2);
    assert_eq!(c.bind.port(), 9000);
    assert_eq!(c.modules_dir.as_deref(), Some(Path::new("/m")));
    let args = ServeArgs {
        trusted_proxies: vec!["10.0.0.1".into()],
        ..ServeArgs::default()
    };
    let c = ServerConfig::load(data.path(), args).unwrap();
    assert_eq!(
        c.trusted_proxies,
        vec!["10.0.0.1".parse::<IpNet>().unwrap()]
    );
    assert_eq!(c.public_origins.len(), 2);

    for bad in [
        "http://192.0.2.22:8747/app",
        "http://192.0.2.22:8747/?x=1",
        "ftp://192.0.2.22",
    ] {
        assert!(bad.parse::<PublicOrigin>().is_err(), "{bad}");
        let args = ServeArgs {
            public_origins: vec![bad.into()],
            ..ServeArgs::default()
        };
        assert!(ServerConfig::load(data.path(), args).is_err(), "{bad}");
    }

    let net: IpNet = "172.18.0.0/16".parse().unwrap();
    assert!(net.contains("172.18.3.4".parse().unwrap()));
    assert!(!net.contains("172.19.0.1".parse().unwrap()));
    let one: IpNet = "192.168.1.10".parse().unwrap();
    assert_eq!(one.prefix, 32);
    assert!(one.contains("192.168.1.10".parse().unwrap()));
    assert!(!one.contains("192.168.1.11".parse().unwrap()));

    // No config file at all is fine: no origins, no proxies.
    let empty = tempfile::tempdir().unwrap();
    let c = ServerConfig::load(empty.path(), ServeArgs::default()).unwrap();
    assert!(c.public_origins.is_empty() && c.trusted_proxies.is_empty());
}

#[tokio::test]
async fn server_guard_accepts_https_public_origin() {
    let s = server_with(&[ORIGIN, "https://trainer.example.org"]);
    let hint = |host: &str, origin: &str| {
        Request::post("/api/lessons/srv/01-answer/hint")
            .header("host", host)
            .header("origin", origin)
            .body(Body::empty())
            .unwrap()
    };
    let ok = hint("trainer.example.org", "https://trainer.example.org");
    assert_eq!(send(&s.app, ok).await.0, StatusCode::NO_CONTENT);
    let wrong_scheme = hint("trainer.example.org", "http://trainer.example.org");
    assert_eq!(send(&s.app, wrong_scheme).await.0, StatusCode::FORBIDDEN);
    let wrong_port = hint("trainer.example.org:8747", "https://trainer.example.org");
    assert_eq!(send(&s.app, wrong_port).await.0, StatusCode::FORBIDDEN);
    // Host names are case-insensitive; the Origin is matched as sent.
    let upper = hint("TRAINER.example.org", "https://trainer.example.org");
    assert_eq!(send(&s.app, upper).await.0, StatusCode::NO_CONTENT);
    // A Host that is not an allowed name is refused, whatever the Origin.
    let other_host = hint("other.example.org", "https://trainer.example.org");
    assert_eq!(send(&s.app, other_host).await.0, StatusCode::FORBIDDEN);
    // An Origin that is not an allowed one is refused too.
    let other_origin = hint("TRAINER.example.org", "https://other.example.org");
    assert_eq!(send(&s.app, other_origin).await.0, StatusCode::FORBIDDEN);
}

#[cfg(unix)]
#[tokio::test]
async fn healthz_ok_and_fails_when_data_dir_unwritable() {
    use std::os::unix::fs::PermissionsExt;
    // Root writes through 0555, so the unwritable half can't be shown.
    // SAFETY: geteuid has no preconditions and can't fail.
    if unsafe { libc::geteuid() } == 0 {
        eprintln!("skipped: running as root, which can write to a read-only folder");
        return;
    }
    let s = server();
    // The in-container healthcheck: loopback Host, no Origin, no session.
    let probe = || {
        Request::get("/healthz")
            .header("host", "127.0.0.1:8747")
            .body(Body::empty())
            .unwrap()
    };
    let (status, v) = send(&s.app, probe()).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["ok"], true);
    assert_eq!(v["role"], "server");
    assert_eq!(v["version"], env!("CARGO_PKG_VERSION"));
    // The Host rule still applies.
    let req = Request::get("/healthz")
        .header("host", "evil.example")
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(&s.app, req).await.0, StatusCode::FORBIDDEN);

    let dir = s.data.path();
    std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o555)).unwrap();
    let (status, v) = send(&s.app, probe()).await;
    std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{v}");
    assert_eq!(v["ok"], false);
    // A fixed reason: the route is public, so the io error and the
    // probe file's path go to the server log only.
    assert_eq!(v["reason"], "data directory not writable", "{v}");
    assert!(!v.to_string().contains(".healthz-"), "{v}");
}

#[tokio::test]
async fn local_role_unchanged() {
    let modules = modules_dir();
    let data = tempfile::tempdir().unwrap();
    let (loaded, errors) = load_modules(modules.path());
    let shared = Arc::new(SharedModules::new(loaded, errors));
    let state = AppState::local(shared, data.path(), 4747, None).unwrap();
    assert_eq!(state.role, AppRole::Local);
    assert!(state.server.is_none());
    state.store.create_learner("Alex").unwrap();
    let app = app(state);
    let local = |path: &str| {
        Request::get(path)
            .header("host", "127.0.0.1:4747")
            .body(Body::empty())
            .unwrap()
    };
    // Everything runs in the local app, `requires = ["local"]` included.
    let (status, v) = send(&app, local("/api/lessons/loc/01-answers")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(v["runs_here"], true);
    let (_, v) = send(&app, local("/api/lessons/srv/04-command")).await;
    assert_eq!(v["runs_here"], true);
    let (_, cards) = send(&app, local("/api/modules")).await;
    assert!(cards
        .as_array()
        .unwrap()
        .iter()
        .all(|m| m["runs_here"] == true));
    let (status, v) = send(&app, local("/healthz")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(v["role"], "local");
    // A second launch knows a running app by this marker (I2).
    assert_eq!(v["app"], "trainer");
    // The server's names are not the local app's.
    let (status, _) = send(&app, get("/api/modules")).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

/// A database the server refuses to migrate (two old usernames that differ
/// only in case) stops `trainer serve` with that reason, and no
/// "listening" line comes before it.
#[test]
fn refused_migration_prints_no_listening_line() {
    let data = tempfile::tempdir().unwrap();
    let modules = modules_dir();
    let conn = rusqlite::Connection::open(data.path().join("progress.db")).unwrap();
    conn.execute_batch(
        "CREATE TABLE users (
             id TEXT PRIMARY KEY,
             username TEXT NOT NULL UNIQUE COLLATE NOCASE,
             display_name TEXT NOT NULL,
             password_hash TEXT,
             team_id TEXT,
             created_at INTEGER NOT NULL,
             disabled INTEGER NOT NULL DEFAULT 0
         );
         INSERT INTO users (id, username, display_name, created_at) VALUES ('u0', 'Émile', 'Émile', 0);
         INSERT INTO users (id, username, display_name, created_at) VALUES ('u1', 'émile', 'émile', 0);",
    )
    .unwrap();
    drop(conn);
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_trainer"))
        .args(["serve", "--bind", "127.0.0.1:0", "--data-dir"])
        .arg(data.path())
        .arg("--modules")
        .arg(modules.path())
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "{stdout}{stderr}");
    assert!(!stdout.contains("listening"), "{stdout}");
    assert!(stderr.contains("differ only in case"), "{stderr}");
}

/// The lesson classes the route matrix covers: the lesson, and the file its
/// file routes name.
const CLASSES: [(&str, &str, &str); 10] = [
    ("answer, requires=local", "loc/01-answers", "answer.txt"),
    ("python editor", "sbx/01-python", "main.py"),
    ("sql_rows editor", "sbx/02-sql", "query.sql"),
    ("sqlcheck editor", "sbx/03-sqlcheck", "query.sql"),
    ("command editor", "sbx/04-command", "main.py"),
    ("[run] cmd editor", "sbx/05-run-cmd", "main.py"),
    ("terminal", "sbx/06-terminal", "notes.txt"),
    ("neovim", "sbx/07-neovim", "notes.txt"),
    ("file_* editor", "sbx/08-file-editor", "notes.txt"),
    ("python+command criteria editor", "sbx/09-mixed", "main.py"),
];

/// The routes of [`acting_requests`], in its order.
const ROUTES: [&str; 10] = [
    "check",
    "run",
    "files PUT",
    "answers PUT",
    "reset",
    "solution",
    "hint",
    "preview-check",
    "PTY upgrade",
    "PTY ready",
];

/// Every acting route on every lesson class, with the expected status, the
/// sandbox off and on. Rows follow [`CLASSES`], columns [`ROUTES`]. 409 is
/// "Do this in the local app"; 403 a file the lesson doesn't let the learner
/// edit; 404 no answer boxes, or no solution to show. `preview-check`, the
/// PTY, and the `command`, `[run] cmd`, `file_*` and mixed python+command
/// lessons are 409 in every case.
#[rustfmt::skip]
const MATRIX_OFF: [[u16; 10]; 10] = [
    //  check run  file ans  reset sol  hint prev pty  ready
    [200, 409, 403, 200, 200, 200, 204, 409, 409, 409], // answer, requires=local
    [409, 409, 409, 409, 409, 409, 409, 409, 409, 409], // python editor
    [409, 409, 409, 409, 409, 409, 409, 409, 409, 409], // sql_rows editor
    [409, 409, 409, 409, 409, 409, 409, 409, 409, 409], // sqlcheck editor
    [409, 409, 409, 409, 409, 409, 409, 409, 409, 409], // command editor
    [409, 409, 409, 409, 409, 409, 409, 409, 409, 409], // [run] cmd editor
    [409, 409, 409, 409, 409, 409, 409, 409, 409, 409], // terminal
    [409, 409, 409, 409, 409, 409, 409, 409, 409, 409], // neovim
    [409, 409, 409, 409, 409, 409, 409, 409, 409, 409], // file_* editor
    [409, 409, 409, 409, 409, 409, 409, 409, 409, 409], // python+command criteria editor
];

#[cfg(feature = "sandbox")]
#[rustfmt::skip]
const MATRIX_ON: [[u16; 10]; 10] = [
    //  check run  file ans  reset sol  hint prev pty  ready
    [200, 409, 403, 200, 200, 200, 204, 409, 409, 409], // answer, requires=local
    [200, 200, 200, 404, 200, 404, 204, 409, 409, 409], // python editor
    [200, 200, 200, 404, 200, 404, 204, 409, 409, 409], // sql_rows editor
    [200, 200, 200, 404, 200, 404, 204, 409, 409, 409], // sqlcheck editor
    [409, 409, 409, 409, 409, 409, 409, 409, 409, 409], // command editor
    [409, 409, 409, 409, 409, 409, 409, 409, 409, 409], // [run] cmd editor
    [409, 409, 409, 409, 409, 409, 409, 409, 409, 409], // terminal
    [409, 409, 409, 409, 409, 409, 409, 409, 409, 409], // neovim
    [409, 409, 409, 409, 409, 409, 409, 409, 409, 409], // file_* editor
    [409, 409, 409, 409, 409, 409, 409, 409, 409, 409], // python+command criteria editor
];

/// Sends every acting request of every class and compares the statuses
/// with `expected`; a 409 must be "Do this in the local app".
async fn assert_matrix(s: &Server, expected: &[[u16; 10]; 10], label: &str) {
    assert_eq!(acting_requests("x", "y", "z").len(), ROUTES.len());
    let mut wrong = Vec::new();
    for ((class, lesson, file), row) in CLASSES.iter().zip(expected) {
        let (id, key) = lesson.split_once('/').unwrap();
        for ((route, req), want) in ROUTES.iter().zip(acting_requests(id, key, file)).zip(row) {
            let (status, v) = send(&s.app, req).await;
            if status.as_u16() != *want {
                wrong.push(format!("{class} / {route}: {status} (want {want}) {v}"));
            } else if *want == 409 && v["error"] != LOCAL_ONLY {
                wrong.push(format!("{class} / {route}: 409 but {v}"));
            }
        }
    }
    assert!(wrong.is_empty(), "sandbox {label}:\n{}", wrong.join("\n"));
}

/// Plan 2c Q4: which lessons the server runs, by every acting route, with
/// the sandbox off and on. With the `local` feature in the build too (the
/// default build plus `sandbox`), a `command` check and a `[run] cmd` are
/// still refused: the server never runs a host program.
#[tokio::test(flavor = "multi_thread")]
async fn server_route_matrix() {
    let off = server();
    assert_matrix(&off, &MATRIX_OFF, "off").await;
    assert!(!off.data.path().join("work").exists());

    #[cfg(feature = "sandbox")]
    {
        let on = sandbox_server();
        assert_matrix(&on, &MATRIX_ON, "on").await;
        assert!(!on.data.path().join("work").exists());
        // The command lessons' programs never ran, whatever the build.
        let events = on.state.store.events_for(&on.user_id).unwrap();
        for key in [
            "04-command",
            "05-run-cmd",
            "06-terminal",
            "07-neovim",
            "08-file-editor",
            "09-mixed",
        ] {
            let id = format!("sbx/{key}");
            assert!(
                events.iter().all(|e| e.lesson_id != id),
                "{id} recorded an event"
            );
        }
    }
}

/// With no `--sandbox-runtime`, every Python or SQL editor lesson stays in
/// the local app: `runs_here: false`, its check 409.
#[tokio::test]
async fn sandbox_off_keeps_code_local() {
    let modules = Path::new(env!("CARGO_MANIFEST_DIR")).join("modules");
    let s = server_over_with(&modules, None, &[ORIGIN]);
    let set = s.state.modules.snapshot();
    let mut seen = 0;
    for m in set.modules.iter() {
        for l in m.lessons().filter(|l| l.work_area == WorkArea::Editor) {
            let base = format!("/api/lessons/{}/{}", m.id, l.key);
            let (_, v) = send(&s.app, get(&base)).await;
            assert_eq!(v["runs_here"], false, "{base}");
            assert_eq!(v["run_here"], false, "{base}");
            assert_eq!(v["local_reason"], "this lesson runs code on your computer");
            assert_local_only(
                &s.app,
                json_req("POST", &format!("{base}/check"), json!({})),
            )
            .await;
            seen += 1;
        }
    }
    // 106, plus shell chapter 7's eight script lessons (editor, `command` check, `[run] cmd`),
    // chapter 8's project, csv-summary, and Regex chapter 1's seven pattern lessons,
    // chapter 2's eight, chapter 3's seven and chapter 4's three (re-sub, lookahead and
    // the project; its grep and sed lessons are terminal lessons), and Security practitioner
    // part 1's eight crypto lessons (six in chapter 2, two in chapter 3) and chapter 5's
    // attack-surface-review project, and part 2's spot-the-spray and its chapter 6 project,
    // and part 3's two sshd_config lessons (harden-sshd and its chapter 12 project)
    // and its chapter 13's two Python function lessons (validate-with-regex, luhn-check)
    // and its chapter 14's three SQL lessons (asset-inventory, triage-findings and the
    // remediation-queue project), and its chapter 16's three script lessons
    // (desired-state-script, add-a-guardrail and the automate-the-leaver project),
    // and its chapter 17's three Python lessons (decode-a-token, totp and
    // breached-password-check) and two SQL lessons (access-review-query and
    // the quarterly-access-audit project), and part 4's chapter 18's Python
    // lesson (hash-the-evidence) and script lesson (build-a-timeline), Python's
    // Content Wave 5 chapters, and
    // SQL's Content Wave 6 chapters: Changing data's seven editor lessons,
    // Window functions' six, and Modelling and performance's three, and
    // Content Wave 7's Lua course, chapters 1 to 4: 27 editor lessons (its
    // other five are answer lessons), and Content Wave 9's Rust course,
    // chapters 1 to 4: 23 editor lessons (its other eight are answer lessons),
    // and Content Wave 10's Rust chapters 5 to 9: 32 editor lessons (nine answer lessons).
    assert_eq!(seen, 312, "editor lessons");
    assert!(s.state.store.events_for(&s.user_id).unwrap().is_empty());
}

#[cfg(feature = "sandbox")]
#[path = "support/runtime.rs"]
mod support;

/// The sandbox the tests share: the plan's defaults, on an ordinary folder.
#[cfg(feature = "sandbox")]
fn shared_sandbox() -> Arc<trainer::sandbox::Sandbox> {
    use std::sync::OnceLock;
    use trainer::sandbox::{Sandbox, SandboxConfig};
    static S: OnceLock<(Arc<Sandbox>, tempfile::TempDir)> = OnceLock::new();
    S.get_or_init(|| {
        support::require_sqlite("the server_role sandbox tests");
        let scratch = tempfile::tempdir().unwrap();
        let mut cfg = SandboxConfig::new(support::runtime_dir(), scratch.path());
        cfg.dev_scratch = true;
        (Sandbox::new(cfg).unwrap(), scratch)
    })
    .0
    .clone()
}

/// [`server`] with the shared sandbox.
#[cfg(feature = "sandbox")]
fn sandbox_server() -> Server {
    let modules = modules_dir();
    let path = modules.path().to_path_buf();
    server_built(&path, Some(modules), &[ORIGIN], |st| {
        st.sandbox = Some(shared_sandbox())
    })
}

/// What a sandbox server shows and runs: the lesson JSON's `runs_here` and
/// `run_here`, real verdicts and Run output from the learner's saved files.
#[cfg(feature = "sandbox")]
#[tokio::test(flavor = "multi_thread")]
async fn sandbox_server_runs_python_and_sql() {
    let s = sandbox_server();
    for (key, runs, run) in [
        ("01-python", true, true),
        ("02-sql", true, true),
        ("03-sqlcheck", true, true),
        ("04-command", false, false),
        ("05-run-cmd", false, false),
        ("06-terminal", false, false),
    ] {
        let (_, v) = send(&s.app, get(&format!("/api/lessons/sbx/{key}"))).await;
        assert_eq!(v["runs_here"], runs, "{key}: {v}");
        assert_eq!(v["run_here"], run, "{key}: {v}");
    }
    let (_, v) = send(&s.app, get("/api/lessons/loc/01-answers")).await;
    assert_eq!(
        (v["runs_here"].clone(), v["run_here"].clone()),
        (json!(true), json!(false))
    );

    let base = "/api/lessons/sbx/01-python";
    let (_, v) = send(
        &s.app,
        json_req("POST", &format!("{base}/check"), json!({})),
    )
    .await;
    assert_eq!(v["passed"], true, "{v}");
    let (_, v) = send(&s.app, json_req("POST", &format!("{base}/run"), json!({}))).await;
    assert_eq!(v["stdout"], "hi\n", "{v}");
    // The learner's saved file, not the starter.
    let (status, _) = send(
        &s.app,
        json_req(
            "PUT",
            &format!("{base}/files/main.py"),
            json!({"content": "x = 1\n"}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (_, v) = send(
        &s.app,
        json_req("POST", &format!("{base}/check"), json!({})),
    )
    .await;
    assert_eq!(v["failures"], json!(["main.py should print"]), "{v}");
    let (_, v) = send(&s.app, json_req("POST", &format!("{base}/run"), json!({}))).await;
    assert_eq!(
        (v["stdout"].clone(), v["exit_code"].clone()),
        (json!(""), json!(0)),
        "{v}"
    );

    let base = "/api/lessons/sbx/02-sql";
    let (_, v) = send(
        &s.app,
        json_req("POST", &format!("{base}/check"), json!({})),
    )
    .await;
    assert_eq!(v["passed"], true, "{v}");
    let (_, v) = send(&s.app, json_req("POST", &format!("{base}/run"), json!({}))).await;
    assert_eq!(v["stdout"], "x\n-\n1\n", "{v}");
    let base = "/api/lessons/sbx/03-sqlcheck";
    let (_, v) = send(
        &s.app,
        json_req("POST", &format!("{base}/check"), json!({})),
    )
    .await;
    assert_eq!(v["passed"], true, "{v}");

    let card = card(&s.app, "sbx").await;
    assert_eq!(
        (card["runs_here"].clone(), card["local_lessons"].clone()),
        (json!(true), json!(6))
    );
    assert!(!s.data.path().join("work").exists());
}

/// Over the bundled modules on a sandbox server, the lessons that run here
/// are exactly those `runs_on_server` admits (the API's predicate). The
/// spec's own cases are checked independently: terminal and Neovim lessons
/// stay local, and an editor lesson stays local only when it has a host
/// command (a `command` check or a `[run] cmd`).
#[cfg(feature = "sandbox")]
#[tokio::test(flavor = "multi_thread")]
async fn bundled_placement() {
    use trainer::check::{runs_on_server, CheckSpec};
    use trainer::module::RunForm;
    let modules = Path::new(env!("CARGO_MANIFEST_DIR")).join("modules");
    let s = server_built(&modules, None, &[ORIGIN], |st| {
        st.sandbox = Some(shared_sandbox())
    });
    let set = s.state.modules.snapshot();
    let (on_disk, errors) = load_modules(&modules);
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(
        set.modules.len(),
        on_disk.len(),
        "every bundled module is served"
    );
    let (mut here_count, mut local) = (0, Vec::new());
    for m in set.modules.iter() {
        let (_, detail) = send(&s.app, get(&format!("/api/modules/{}", m.id))).await;
        let rows: Vec<Value> = detail["chapters"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|c| c["lessons"].as_array().unwrap().clone())
            .collect();
        assert_eq!(rows.len(), m.lessons().count(), "{}", m.id);
        let mut module_local = 0;
        for (l, row) in m.lessons().zip(&rows) {
            let id = m.lesson_id(l);
            assert_eq!(row["key"], l.key.as_str());
            let here = runs_on_server(l, true).is_ok();
            assert_eq!(row["runs_here"], here, "{id}");
            let (_, v) = send(&s.app, get(&format!("/api/lessons/{}/{}", m.id, l.key))).await;
            assert_eq!(v["runs_here"], here, "{id}");
            // The Run button shows exactly when the lesson has a Run here.
            assert_eq!(v["run_here"], here && l.run.is_some(), "{id}");
            // Except the Regex course's: a pattern has nothing to run, and
            // its check reports up to three failing samples instead. And
            // Security practitioner's sshd_config lessons: a config file has
            // nothing to run either, and its check names each wrong line.
            let config_only = m.id == "security-practitioner-3"
                && matches!(l.key.as_str(), "harden-sshd" | "harden-the-dock-server")
                && l.editable == ["sshd_config"];
            if here && l.work_area == WorkArea::Editor && m.id != "regex" && !config_only {
                assert!(l.run.is_some(), "{id}: every bundled code lesson has a Run");
            }
            // The spec's cases, independent of the predicate.
            let host_command = matches!(l.check, CheckSpec::Command { .. })
                || matches!(l.run.as_ref().and_then(|r| r.form()), Some(RunForm::Cmd(_)));
            if matches!(l.work_area, WorkArea::Terminal | WorkArea::Neovim) {
                assert!(!here, "{id}: a terminal or Neovim lesson runs here");
            }
            if l.work_area == WorkArea::Editor {
                assert_eq!(!here, host_command, "{id}: an editor lesson's placement");
            }
            if here {
                here_count += 1;
            } else {
                local.push(id);
                module_local += 1;
            }
        }
        let c = card(&s.app, &m.id).await;
        assert_eq!(c["local_lessons"], module_local, "{}", m.id);
        assert_eq!(c["runs_here"], module_local < rows.len(), "{}", m.id);
    }
    assert!(here_count > 0 && !local.is_empty(), "{local:?}");
}

/// A Check on a 7-goal project whose `main.py` never ends: the goals share
/// one `CHECK_BUDGET` (20 s), so the request ends within about that, well
/// inside the tunnel's 100 s, with every goal failed (the first by its own
/// 15 s, every later one by the budget's timeout message); and the user's in-flight mark and the slot are free
/// again, so the next check runs at once.
#[cfg(feature = "sandbox")]
#[tokio::test(flavor = "multi_thread")]
async fn a_looping_project_check_ends_within_the_budget() {
    use std::time::Instant;
    use trainer::check::{command::timeout_message, CheckSpec, CHECK_BUDGET};
    let modules = Path::new(env!("CARGO_MANIFEST_DIR")).join("modules");
    let s = server_built(&modules, None, &[ORIGIN], |st| {
        st.sandbox = Some(shared_sandbox())
    });
    let set = s.state.modules.snapshot();
    let m = set.modules.iter().find(|m| m.id == "python").unwrap();
    let l = m.lesson("bill-any-items").unwrap();
    let CheckSpec::Criteria { items } = &l.check else {
        panic!("bill-any-items is a goals check");
    };
    assert_eq!(items.len(), 7);
    let base = "/api/lessons/python/bill-any-items";
    let (status, _) = send(
        &s.app,
        json_req(
            "PUT",
            &format!("{base}/files/main.py"),
            json!({"content": "while True:\n    pass\n"}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let started = Instant::now();
    let (status, v) = send(
        &s.app,
        json_req("POST", &format!("{base}/check"), json!({})),
    )
    .await;
    let took = started.elapsed();
    assert_eq!(status, StatusCode::OK, "{v}");
    assert!(
        took < CHECK_BUDGET + std::time::Duration::from_secs(3),
        "the check took {took:?}"
    );
    assert!(took >= CHECK_BUDGET, "the check ended early: {took:?}");
    assert_eq!(v["passed"], false, "{v}");
    let budget = timeout_message(CHECK_BUDGET.as_secs());
    assert_eq!(
        budget,
        "the check took longer than 20 s — is there an infinite loop?"
    );
    let goals = v["criteria"].as_array().unwrap();
    assert_eq!(goals.len(), 7, "{v}");
    // The first goal runs out its own 15 s; the second is stopped by the
    // budget, and the rest never run.
    assert_eq!(goals[0]["failures"], json!([timeout_message(15)]), "{v}");
    for g in &goals[1..] {
        assert_eq!(g["passed"], false, "{g}");
        assert_eq!(g["failures"], json!([budget]), "{g}");
    }

    // The next check runs at once: not 429 (still going), not the budget.
    let (status, _) = send(
        &s.app,
        json_req(
            "PUT",
            &format!("{base}/files/main.py"),
            json!({"content": "print('hi')\n"}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let started = Instant::now();
    let (status, v) = send(
        &s.app,
        json_req("POST", &format!("{base}/check"), json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert!(started.elapsed() < std::time::Duration::from_secs(10));
    let goals = v["criteria"].as_array().unwrap();
    assert!(
        goals.iter().all(|g| g["failures"] != json!([budget])),
        "{v}"
    );
}

/// A Check or Run the user's quota would refuse is refused before anything
/// is read for it: with the user's last run still going, a lesson whose
/// folder has gone gets 429 "still going", not an error from reading it.
/// An answer check, which runs nothing, is not held up by the quota.
#[cfg(feature = "sandbox")]
#[tokio::test(flavor = "multi_thread")]
async fn the_quota_is_asked_before_inputs_are_read() {
    let s = sandbox_server();
    let clock = s.state.server.as_ref().unwrap().clock.clone();
    let quotas = s.state.sandbox.as_ref().unwrap().quotas().clone();
    let going = quotas.admit(&s.user_id, clock.now()).unwrap();
    let root = s._modules.as_ref().unwrap().path();
    std::fs::remove_dir_all(root.join("sbx/01-ch/01-python")).unwrap();

    let base = "/api/lessons/sbx/01-python";
    for route in ["check", "run"] {
        let (status, v) = send(
            &s.app,
            json_req("POST", &format!("{base}/{route}"), json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "{route}: {v}");
        assert_eq!(v["error"], trainer::sandbox::STILL_GOING, "{route}: {v}");
    }
    let (status, v) = send(
        &s.app,
        json_req(
            "POST",
            "/api/lessons/loc/01-answers/check",
            json!({"answer": "x"}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    drop(going);
    assert!(s.state.store.events_for(&s.user_id).unwrap().len() == 1);
}
