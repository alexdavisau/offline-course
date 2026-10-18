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

const HOST: &str = "192.168.1.22:8747";
const ORIGIN: &str = "http://192.168.1.22:8747";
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

fn config(data: &Path, modules: &Path, origins: &[&str]) -> ServerConfig {
    ServerConfig {
        bind: "0.0.0.0:8747".parse().unwrap(),
        public_origins: origins.iter().map(|o| o.parse().unwrap()).collect(),
        trusted_proxies: vec![],
        cookie_secure: CookieSecure::Auto,
        data_dir: data.to_path_buf(),
        modules_dir: modules.to_path_buf(),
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
    let data = tempfile::tempdir().unwrap();
    let (loaded, errors) = load_modules(dir);
    assert!(errors.is_empty(), "{errors:?}");
    let shared = Arc::new(SharedModules::new(loaded, errors));
    let state = AppState::server(shared, config(data.path(), dir, origins)).unwrap();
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

/// Over the bundled modules, the server runs every `answer` lesson (all of
/// whose checks are answer checks) and no other.
#[tokio::test]
async fn bundled_answer_lessons_all_run_on_server() {
    let modules = Path::new(env!("CARGO_MANIFEST_DIR")).join("modules");
    let s = server_over_with(&modules, None, &[ORIGIN]);
    let set = s.state.modules.snapshot();
    let (mut here, mut local) = (0, 0);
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
            let answer = l.work_area == WorkArea::Answer;
            assert_eq!(row["runs_here"], answer, "{}/{}", m.id, l.key);
            if answer {
                here += 1;
            } else {
                local += 1;
                module_local += 1;
            }
        }
        assert_eq!(rows.len(), m.lessons().count(), "{}", m.id);
        let c = card(&s.app, &m.id).await;
        assert_eq!(c["local_lessons"], module_local, "{}", m.id);
        assert_eq!(c["runs_here"], module_local < rows.len(), "{}", m.id);
    }
    assert_eq!(here, 115, "answer lessons");
    assert_eq!(here + local, 265, "all lessons");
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
        (HOST, "https://192.168.1.22:8747"),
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
         public_origins = [\"http://192.168.1.22:8747\", \"https://trainer.herpaderpa.cc\"]\n\
         trusted_proxies = [\"172.18.0.0/16\", \"192.168.1.10\"]\n\
         cookie_secure = \"always\"\n",
    )
    .unwrap();
    let c = ServerConfig::load(data.path(), ServeArgs::default()).unwrap();
    let origins: Vec<String> = c.public_origins.iter().map(PublicOrigin::origin).collect();
    assert_eq!(
        origins,
        ["http://192.168.1.22:8747", "https://trainer.herpaderpa.cc"]
    );
    assert_eq!(c.trusted_proxies.len(), 2);
    assert_eq!(c.cookie_secure, CookieSecure::Always);
    assert_eq!(c.bind, "0.0.0.0:8747".parse().unwrap());
    assert_eq!(c.data_dir, data.path());
    assert_eq!(c.modules_dir, Path::new("/app/modules"));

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
    assert_eq!(c.modules_dir, Path::new("/m"));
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
        "http://192.168.1.22:8747/app",
        "http://192.168.1.22:8747/?x=1",
        "ftp://192.168.1.22",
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
    let s = server_with(&[ORIGIN, "https://trainer.herpaderpa.cc"]);
    let hint = |host: &str, origin: &str| {
        Request::post("/api/lessons/srv/01-answer/hint")
            .header("host", host)
            .header("origin", origin)
            .body(Body::empty())
            .unwrap()
    };
    let ok = hint("trainer.herpaderpa.cc", "https://trainer.herpaderpa.cc");
    assert_eq!(send(&s.app, ok).await.0, StatusCode::NO_CONTENT);
    let wrong_scheme = hint("trainer.herpaderpa.cc", "http://trainer.herpaderpa.cc");
    assert_eq!(send(&s.app, wrong_scheme).await.0, StatusCode::FORBIDDEN);
    let wrong_port = hint(
        "trainer.herpaderpa.cc:8747",
        "https://trainer.herpaderpa.cc",
    );
    assert_eq!(send(&s.app, wrong_port).await.0, StatusCode::FORBIDDEN);
    // Host names are case-insensitive; the Origin is matched as sent.
    let upper = hint("TRAINER.herpaderpa.cc", "https://trainer.herpaderpa.cc");
    assert_eq!(send(&s.app, upper).await.0, StatusCode::NO_CONTENT);
    let other = hint("TRAINER.example.org", "https://trainer.herpaderpa.cc");
    assert_eq!(send(&s.app, other).await.0, StatusCode::FORBIDDEN);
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
    assert!(v["reason"].is_string(), "{v}");
}

#[tokio::test]
async fn local_role_unchanged() {
    let modules = modules_dir();
    let data = tempfile::tempdir().unwrap();
    let (loaded, errors) = load_modules(modules.path());
    let shared = Arc::new(SharedModules::new(loaded, errors));
    let state = AppState::local(shared, data.path(), 4747).unwrap();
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
