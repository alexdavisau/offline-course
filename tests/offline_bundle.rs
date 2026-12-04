//! Phase 17 Task 4: the offline bundle routes. `GET /api/offline/courses`
//! lists the courses a learner has started or been assigned that a phone
//! can take offline; `GET /api/offline/courses/{id}` is one course's
//! bundle: its offline-open lessons with their checks and solutions. The
//! ordinary lesson JSON never carries answers.
//!
//! Course `bnd` is bundled: a choice lesson (with a `why`), an answer
//! lesson with an image, a command lesson (computer only) that closes the
//! phone's offline window, and an answer lesson after it. Course `idle` is
//! bundled and never touched. `larch` is imported.

#[path = "support/zips.rs"]
mod zips;

#[cfg(feature = "sandbox")]
#[path = "support/runtime.rs"]
mod support;

#[path = "support/events.rs"]
mod events;

use std::path::Path;
use std::sync::{Arc, Mutex};

use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;
use trainer::accounts::{SystemClock, User, UserRole};
use trainer::courses::targets::Target;
use trainer::courses::vet::JobState;
use trainer::courses::CourseStore;
use trainer::server::{ServerConfig, ServerHooks};
use trainer::web::auth::SESSION_COOKIE;
use trainer::web::{app, AppState, LibrarySource, SharedModules};
use zips::*;

const HOST: &str = "192.0.2.22:8747";
const ORIGIN: &str = "http://192.0.2.22:8747";
const PNG: &[u8] = b"\x89PNG\r\n\x1a\nrest-of-png";

fn lesson(dir: &Path, front: &str, extra: &str) {
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(
        dir.join("lesson.md"),
        format!(
            "+++\n{front}\n+++\n# T\n\n## Concept\n\nC.\n\n## Example\n\nE.\n\n## Try it\n\nT.\n{extra}\n\
             ## Hint\n\nLook at the **colour**.\n\n## Check\n\nChecked.\n"
        ),
    )
    .unwrap();
}

/// The bundled folder: `bnd` and `idle`.
fn bundled(root: &Path) {
    let bnd = root.join("bnd");
    let ch = bnd.join("01-ch");
    std::fs::create_dir_all(bnd.join("assets")).unwrap();
    std::fs::write(bnd.join("assets/dot.png"), PNG).unwrap();
    std::fs::write(
        bnd.join("module.toml"),
        "id = \"bnd\"\nversion = \"2.0.0\"\ntitle = \"Bundle course\"\nkind = \"tech\"\nsummary = \"s\"\n",
    )
    .unwrap();
    std::fs::create_dir_all(&ch).unwrap();
    std::fs::write(ch.join("_chapter.md"), "# Ch\n").unwrap();
    lesson(
        &ch.join("01-pick"),
        "key = \"pick\"\nwork_area = \"answer\"\n\n[check]\ntype = \"choice\"\n\n[[check.items]]\nlabel = \"Colour\"\nquestion = \"Which?\"\noptions = [{ text = \"red\", correct = true, why = \"Because **red** is right.\" }, { text = \"blue\", why = \"No.\" }]",
        "",
    );
    lesson(
        &ch.join("02-say"),
        "key = \"say\"\nwork_area = \"answer\"\n\n[check]\ntype = \"answer\"\nexpected = \"red\"\nhint = \"think\"",
        "\n![a dot](assets/dot.png)\n\nProse may name `/module-assets/bnd/notes.txt` or `/module-assets/bnd/..` without it being a file.\n",
    );
    // A second image, shown only in the hint.
    std::fs::write(bnd.join("assets/hint.png"), PNG).unwrap();
    let say = ch.join("02-say/lesson.md");
    let text = std::fs::read_to_string(&say).unwrap();
    std::fs::write(
        &say,
        text.replace(
            "Look at the **colour**.",
            "Look at the **colour**.\n\n![h](assets/hint.png)",
        ),
    )
    .unwrap();
    lesson(
        &ch.join("03-cmd"),
        "key = \"cmd\"\nwork_area = \"editor\"\neditable = [\"main.py\"]\n\n[check]\ntype = \"command\"\nrun = [\"sh\", \"-c\", \"true\"]",
        "",
    );
    std::fs::write(ch.join("03-cmd/main.py"), "x\n").unwrap();
    lesson(
        &ch.join("04-after"),
        "key = \"after\"\nwork_area = \"answer\"\n\n[check]\ntype = \"answer\"\nexpected = \"later\"",
        "",
    );
    let sol = bnd.join("solutions/01-ch/02-say");
    std::fs::create_dir_all(&sol).unwrap();
    std::fs::write(sol.join("answer.txt"), "red\n").unwrap();

    // `crt`: its certificate needs only `fin`, in the closing chapter.
    let crt = root.join("crt");
    std::fs::create_dir_all(crt.join("01-a")).unwrap();
    std::fs::create_dir_all(crt.join("02-end")).unwrap();
    std::fs::write(
        crt.join("module.toml"),
        "id = \"crt\"\nversion = \"1.0.0\"\ntitle = \"Cert course\"\nkind = \"tech\"\nsummary = \"s\"\n\n[certificate]\ncomplete_when = [\"fin\"]\n",
    )
    .unwrap();
    std::fs::write(crt.join("01-a/_chapter.md"), "# A\n").unwrap();
    std::fs::write(crt.join("02-end/_chapter.md"), "# End\n").unwrap();
    for (dir, key) in [
        ("01-a/01-a", "a"),
        ("02-end/01-fin", "fin"),
        ("02-end/02-extra", "extra"),
    ] {
        lesson(
            &crt.join(dir),
            &format!("key = \"{key}\"\nwork_area = \"answer\"\n\n[check]\ntype = \"answer\"\nexpected = \"{key}\""),
            "",
        );
    }

    let idle = root.join("idle");
    std::fs::create_dir_all(idle.join("01-ch")).unwrap();
    std::fs::write(
        idle.join("module.toml"),
        "id = \"idle\"\nversion = \"1.0.0\"\ntitle = \"Idle course\"\nkind = \"tech\"\nsummary = \"s\"\n",
    )
    .unwrap();
    std::fs::write(idle.join("01-ch/_chapter.md"), "# Ch\n").unwrap();
    lesson(
        &idle.join("01-ch/01-one"),
        "key = \"one\"\nwork_area = \"answer\"\n\n[check]\ntype = \"answer\"\nexpected = \"one\"",
        "",
    );
}

fn larch() -> Files {
    let lesson = |key: &str, expected: &str| {
        format!(
            "+++\nkey = \"{key}\"\nwork_area = \"answer\"\nproject = true\n\n[check]\n\
             type = \"answer\"\nexpected = \"{expected}\"\n+++\n# {key}\n\n## Concept\n\n\
             A colour.\n\n## Example\n\nGrass is green.\n\n## Try it\n\nType it.\n\n\
             ## Check\n\nYour answer must equal `{expected}`.\n"
        )
    };
    let files = versioned(course("notes"), "1.0.0");
    let files = with(
        files,
        "module.toml",
        "id = \"larch\"\nversion = \"1.0.0\"\ntitle = \"Larch Grove Primer\"\nkind = \"tech\"\nsummary = \"s\"\n",
    );
    with(
        files,
        "01-start/01-colour/lesson.md",
        &lesson("colour", "blue"),
    )
}

struct Env {
    _tmp: tempfile::TempDir,
    store: Arc<CourseStore>,
    state: AppState,
    app: Router,
    fay: User,
    lee: User,
    kim: User,
}

impl Env {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let data = tmp.path().join("data");
        let modules = tmp.path().join("modules");
        std::fs::create_dir_all(&data).unwrap();
        std::fs::create_dir_all(&modules).unwrap();
        bundled(&modules);
        let store =
            Arc::new(CourseStore::open(&data.join("progress.db"), Arc::new(SystemClock)).unwrap());
        let (shared, errors) = SharedModules::library(LibrarySource::Server {
            modules_dir: Some(modules.clone()),
            data_dir: data.clone(),
            courses: store.clone(),
        });
        assert!(shared.snapshot().load_errors.is_empty(), "{errors:?}");
        let config = ServerConfig {
            bind: "0.0.0.0:8747".parse().unwrap(),
            public_origins: vec![ORIGIN.parse().unwrap()],
            trusted_proxies: Vec::new(),
            cookie_secure: Default::default(),
            data_dir: data,
            modules_dir: Some(modules),
            facilitator_course_scope: Default::default(),
            update_check_hours: trainer::server::DEFAULT_UPDATE_CHECK_HOURS,
            downloads_dir: None,
        };
        let log = Arc::new(Mutex::new(Vec::<String>::new()));
        let hooks = ServerHooks {
            clock: Arc::new(SystemClock),
            log: Arc::new(move |line| log.lock().unwrap().push(line)),
            ..ServerHooks::default()
        };
        let state = AppState::server_with(Arc::new(shared), config, hooks).unwrap();
        let peer: std::net::SocketAddr = "192.168.1.50:50000".parse().unwrap();
        let app = app(state.clone()).layer(MockConnectInfo(peer));
        let server = state.server.clone().unwrap();
        let user = |name: &str, roles: &[UserRole]| {
            server
                .accounts
                .create_user(name, name, None, roles)
                .unwrap()
        };
        Env {
            fay: user("fay", &[UserRole::Learner, UserRole::Facilitator]),
            lee: user("lee", &[UserRole::Learner]),
            kim: user("kim", &[UserRole::Learner]),
            _tmp: tmp,
            store,
            state,
            app,
        }
    }

    fn server(&self) -> &trainer::server::ServerState {
        self.state.server.as_deref().unwrap()
    }

    fn cookie(&self, user: &User) -> String {
        let (secret, _) = self.server().sessions.create(&user.id).unwrap();
        format!("{SESSION_COOKIE}={secret}")
    }

    async fn call(
        &self,
        method: Method,
        path: &str,
        user: Option<&User>,
        body: Option<(&str, Vec<u8>)>,
    ) -> (StatusCode, Vec<u8>) {
        let mut req = Request::builder()
            .method(method)
            .uri(path)
            .header("host", HOST)
            .header("origin", ORIGIN);
        if let Some(u) = user {
            req = req.header("cookie", self.cookie(u));
        }
        let body = match body {
            Some((ty, bytes)) => {
                req = req.header("content-type", ty);
                Body::from(bytes)
            }
            None => Body::empty(),
        };
        let res = self
            .app
            .clone()
            .oneshot(req.body(body).unwrap())
            .await
            .unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes().to_vec();
        (status, bytes)
    }

    async fn json(
        &self,
        method: Method,
        path: &str,
        user: Option<&User>,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let body = body.map(|b| ("application/json", b.to_string().into_bytes()));
        let (status, bytes) = self.call(method, path, user, body).await;
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    async fn get(&self, path: &str, user: &User) -> (StatusCode, Value) {
        self.json(Method::GET, path, Some(user), None).await
    }

    /// Imports `larch` as Fay and waits for it to be installed.
    async fn import(&self) {
        let body = Some(("application/zip", zip_course("larch/", &larch())));
        let (status, bytes) = self
            .call(
                Method::POST,
                "/api/manage/courses/upload",
                Some(&self.fay),
                body,
            )
            .await;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(status, StatusCode::ACCEPTED, "{v}");
        let job = self
            .server()
            .jobs
            .wait(v["job"].as_str().unwrap())
            .await
            .unwrap();
        assert_eq!(job.state, JobState::Done, "{job:#?}");
    }

    /// A wrong answer: the learner has started the course.
    async fn start(&self, user: &User, course: &str, key: &str) {
        let (status, v) = self
            .json(
                Method::POST,
                &format!("/api/lessons/{course}/{key}/check"),
                Some(user),
                Some(json!({"answer": "nope"})),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{v}");
    }

    async fn courses(&self, user: &User) -> Vec<Value> {
        let (status, v) = self.get("/api/offline/courses", user).await;
        assert_eq!(status, StatusCode::OK, "{v}");
        v["courses"].as_array().unwrap().clone()
    }
}

fn ids(courses: &[Value]) -> Vec<&str> {
    courses.iter().map(|c| c["id"].as_str().unwrap()).collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn bundle_lists_started_and_assigned_only() {
    let env = Env::new();
    env.import().await;
    assert_eq!(env.courses(&env.lee).await, Vec::<Value>::new());
    env.start(&env.lee, "bnd", "say").await;
    let list = env.courses(&env.lee).await;
    assert_eq!(ids(&list), ["bnd"], "{list:?}");
    let row = &list[0];
    assert_eq!(row["version"], "2.0.0");
    assert_eq!(row["title"], "Bundle course");
    assert_eq!(row["lessons"], 2);
    assert!(row["bytes"].as_u64().unwrap() > 0, "{row}");
    // Assigned, though never started.
    env.store
        .assign(
            "larch",
            None,
            &[Target::User(env.lee.id.clone())],
            None,
            None,
        )
        .unwrap();
    let list = env.courses(&env.lee).await;
    let mut got = ids(&list);
    got.sort();
    assert_eq!(got, ["bnd", "larch"], "{list:?}");
    // Someone else has started and been assigned nothing.
    assert_eq!(env.courses(&env.kim).await, Vec::<Value>::new());
}

#[tokio::test(flavor = "multi_thread")]
async fn bundle_holds_only_offline_open_lessons() {
    let env = Env::new();
    let (status, v) = env.get("/api/offline/courses/bnd", &env.lee).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["id"], "bnd");
    assert_eq!(v["version"], "2.0.0");
    assert_eq!(v["title"], "Bundle course");
    // Both offline lessons; the command lesson and the one after it are not.
    let lessons = v["lessons"].as_array().unwrap();
    let keys: Vec<&str> = lessons.iter().map(|l| l["key"].as_str().unwrap()).collect();
    assert_eq!(keys, ["pick", "say"], "{v}");
    assert_eq!(v["window"]["offline_open"], json!(["pick", "say"]));
    assert_eq!(v["window"]["blocked_offline"], "cmd");
    assert_eq!(
        v["revision_map"],
        json!({"pick": 1, "say": 1, "cmd": 1, "after": 1}),
        "{v}"
    );
    let say = &lessons[1];
    assert_eq!(say["title"], "T");
    assert_eq!(say["chapter"], "Ch");
    assert_eq!(say["revision"], 1);
    assert_eq!(say["done"], false);
    // As the lesson route renders it, hint included.
    let (_, route) = env.get("/api/lessons/bnd/say", &env.lee).await;
    assert_eq!(say["html"], route["html"]);
    assert_eq!(say["hint_html"], route["hint_html"]);
    assert!(say["hint_html"]
        .as_str()
        .unwrap()
        .contains("<strong>colour</strong>"));
    assert_eq!(say["solution"], json!(["red"]));
    assert_eq!(
        say["spec"],
        json!({"type": "answer", "expected": "red", "match": "exact", "hint": "think"})
    );
    // A choice option's `why` also arrives as the server's HTML.
    let opts = &lessons[0]["spec"]["items"][0]["options"];
    assert_eq!(opts[0]["why"], "Because **red** is right.");
    assert_eq!(
        opts[0]["why_html"],
        "<p>Because <strong>red</strong> is right.</p>\n"
    );
    assert_eq!(opts[1]["why_html"], "<p>No.</p>\n");
    assert_eq!(lessons[0]["solution"], json!(["a"]));
    // The question and each option's text arrive as the lesson route's HTML.
    let (_, route) = env.get("/api/lessons/bnd/pick", &env.lee).await;
    let theirs = &route["choice_items"][0];
    let ours = &lessons[0]["spec"]["items"][0];
    assert_eq!(ours["question_html"], theirs["question_html"]);
    assert!(ours["question_html"].as_str().unwrap().contains("Which?"));
    for n in 0..2 {
        assert_eq!(
            ours["options"][n]["text_html"],
            theirs["options"][n]["text_html"]
        );
        assert!(ours["options"][n]["text_html"].is_string());
    }
    assert!(!route.to_string().contains("\"correct\""));
    // Every image the lessons show.
    assert_eq!(
        v["assets"],
        json!(["/module-assets/bnd/dot.png", "/module-assets/bnd/hint.png"]),
        "{v}"
    );
    // Only choice items get rendered choice parts.
    assert!(say["spec"].get("question_html").is_none(), "{say}");
    let text = say["spec"].to_string();
    assert!(
        !text.contains("question_html") && !text.contains("text_html"),
        "{text}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn bundle_done_follows_passes() {
    let env = Env::new();
    let (status, v) = env
        .json(
            Method::POST,
            "/api/lessons/bnd/say/check",
            Some(&env.lee),
            Some(json!({"answer": "red"})),
        )
        .await;
    assert_eq!(
        (status, &v["passed"]),
        (StatusCode::OK, &json!(true)),
        "{v}"
    );
    let (_, v) = env.get("/api/offline/courses/bnd", &env.lee).await;
    let done: Vec<bool> = v["lessons"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["done"].as_bool().unwrap())
        .collect();
    assert_eq!(done, [false, true], "{v}");
}

#[tokio::test(flavor = "multi_thread")]
async fn bundle_spec_has_answers_lesson_json_does_not() {
    let env = Env::new();
    let (_, bundle) = env.get("/api/offline/courses/bnd", &env.lee).await;
    let text = bundle.to_string();
    assert!(text.contains("\"correct\":true"), "{text}");
    assert!(text.contains("\"expected\":\"red\""), "{text}");
    for key in ["pick", "say"] {
        let (status, lesson) = env.get(&format!("/api/lessons/bnd/{key}"), &env.lee).await;
        assert_eq!(status, StatusCode::OK);
        let text = lesson.to_string();
        for leak in [
            "\"correct\"",
            "\"expected\"",
            "\"why\"",
            "\"solution\"",
            "\"spec\"",
        ] {
            assert!(!text.contains(leak), "{key} leaks {leak}: {text}");
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn bundle_skips_event_gated_course() {
    let s = events::Server::new();
    let lee = s.learner("lee");
    let cookie = s.cookie(&lee);
    // Started on their own, before any event.
    let (status, _) = s
        .send(
            &cookie,
            Method::POST,
            "/api/lessons/events/first/check",
            Some(json!({"answer": "nope"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let (_, v) = s
        .send(&cookie, Method::GET, "/api/offline/courses", None)
        .await;
    assert_eq!(v["courses"][0]["id"], "events", "{v}");
    // Seated at a running event on it: event mode is never offline.
    let ev = s.event("events", 1, json!({})).await;
    s.seat_at(&ev, &[&lee], 0).await;
    s.reach(&ev, "running").await;
    let (_, v) = s
        .send(&cookie, Method::GET, "/api/offline/courses", None)
        .await;
    assert_eq!(v["courses"], json!([]), "{v}");
    let (status, v) = s
        .send(&cookie, Method::GET, "/api/offline/courses/events", None)
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{v}");
}

#[tokio::test(flavor = "multi_thread")]
async fn bundle_refuses_invisible_course() {
    let env = Env::new();
    env.import().await;
    let (status, v) = env
        .json(
            Method::PUT,
            "/api/manage/courses/larch/visibility",
            Some(&env.fay),
            Some(json!({"mode": "only", "targets": [{"user": env.fay.id}]})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let (status, _) = env.get("/api/offline/courses/larch", &env.lee).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = env.get("/api/offline/courses/nope", &env.lee).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    // Still there for someone who sees it.
    let (status, _) = env.get("/api/offline/courses/larch", &env.fay).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test(flavor = "multi_thread")]
async fn bundle_needs_session() {
    let env = Env::new();
    for path in ["/api/offline/courses", "/api/offline/courses/bnd"] {
        let (status, _) = env.json(Method::GET, path, None, None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{path}");
    }
}

impl Env {
    /// A right answer to `key` (its expected answer is `answer`).
    async fn pass(&self, user: &User, course: &str, key: &str, answer: &str) {
        let (status, v) = self
            .json(
                Method::POST,
                &format!("/api/lessons/{course}/{key}/check"),
                Some(user),
                Some(json!({"answer": answer})),
            )
            .await;
        assert_eq!(
            (status, &v["passed"]),
            (StatusCode::OK, &json!(true)),
            "{v}"
        );
    }

    async fn row(&self, user: &User, id: &str) -> Value {
        let list = self.courses(user).await;
        list.iter()
            .find(|c| c["id"] == id)
            .unwrap_or_else(|| panic!("{id} not listed: {list:?}"))
            .clone()
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn listing_marks_finished_by_lessons() {
    let env = Env::new();
    env.start(&env.lee, "idle", "one").await;
    let row = env.row(&env.lee, "idle").await;
    assert_eq!(row["finished"], false, "{row}");
    assert!(row["etag"].is_string(), "{row}");
    env.pass(&env.lee, "idle", "one", "one").await;
    let row = env.row(&env.lee, "idle").await;
    assert_eq!(row["finished"], true, "every lesson done: {row}");
    assert_eq!(row["etag"], Value::Null, "no bundle built: {row}");
    assert_eq!(row["version"], "1.0.0");
}

#[tokio::test(flavor = "multi_thread")]
async fn listing_marks_finished_by_certificate() {
    let env = Env::new();
    env.start(&env.lee, "crt", "a").await;
    assert_eq!(env.row(&env.lee, "crt").await["finished"], false);
    env.pass(&env.lee, "crt", "a", "a").await;
    assert_eq!(env.row(&env.lee, "crt").await["finished"], false);
    env.pass(&env.lee, "crt", "fin", "fin").await;
    let (_, cert) = env.get("/api/certificate/crt?tz=0", &env.lee).await;
    assert_eq!(cert["complete"], true, "{cert}");
    let row = env.row(&env.lee, "crt").await;
    assert_eq!(
        row["finished"], true,
        "certificate earned, `extra` not done: {row}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn listing_window_matches_bundle() {
    let env = Env::new();
    env.start(&env.lee, "bnd", "say").await;
    let row = env.row(&env.lee, "bnd").await;
    let (_, bundle) = env.get("/api/offline/courses/bnd", &env.lee).await;
    assert_eq!(row["window"], bundle["window"]);
    assert_eq!(row["window"]["blocked_offline"], "cmd", "{row}");
}

#[tokio::test(flavor = "multi_thread")]
async fn listing_etag_changes_with_content() {
    let env = Env::new();
    env.start(&env.lee, "bnd", "say").await;
    let first = env.row(&env.lee, "bnd").await["etag"].clone();
    assert_eq!(first.as_str().map(str::len), Some(64), "{first}");
    assert_eq!(
        env.row(&env.lee, "bnd").await["etag"],
        first,
        "same content, same etag"
    );
    // A pass flips the lesson's `done` in the bundle.
    env.pass(&env.lee, "bnd", "say", "red").await;
    let second = env.row(&env.lee, "bnd").await["etag"].clone();
    assert_ne!(second, first);
    // Another learner's bundle of the same course differs by their progress only.
    env.start(&env.kim, "bnd", "say").await;
    assert_eq!(env.row(&env.kim, "bnd").await["etag"], first);
}

/// The SHA-256 (hex) of the bundle Lee would download now.
async fn bundle_etag(env: &Env) -> String {
    use sha2::{Digest, Sha256};
    let (status, bytes) = env
        .call(
            Method::GET,
            "/api/offline/courses/bnd",
            Some(&env.lee),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    Sha256::digest(&bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Review of T4: with the listing cache warm, its etag is still the
/// fingerprint of the bundle the phone would download, after a pass and
/// after an import (a new loaded set).
#[tokio::test(flavor = "multi_thread")]
async fn listing_etag_matches_the_bundle_with_the_cache_warm() {
    let env = Env::new();
    env.start(&env.lee, "bnd", "say").await;
    for _ in 0..2 {
        let row = env.row(&env.lee, "bnd").await;
        assert_eq!(row["etag"], json!(bundle_etag(&env).await), "{row}");
    }
    env.pass(&env.lee, "bnd", "say", "red").await;
    let row = env.row(&env.lee, "bnd").await;
    assert_eq!(row["etag"], json!(bundle_etag(&env).await), "after a pass");
    env.import().await;
    let row = env.row(&env.lee, "bnd").await;
    assert_eq!(
        row["etag"],
        json!(bundle_etag(&env).await),
        "after an import"
    );
}
