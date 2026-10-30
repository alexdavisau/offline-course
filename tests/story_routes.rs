//! The story route, the saved path, the final-question gate and the ending
//! events (Adventure_Design §2, §3.3, §3.4, D12, D13), in the local app and
//! on the server. The fixture's best path is `start, channel, lineage, fix`.

use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{header, HeaderValue, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;
use trainer::accounts::UserRole;
use trainer::module::load_modules;
use trainer::progress::{Event, EventKind};
use trainer::server::{CookieSecure, ServerConfig};
use trainer::web::{app, AppState, SharedModules};

const HOST: &str = "127.0.0.1:4747";
const ORIGIN: &str = "http://127.0.0.1:4747";
const LESSON: &str = "/api/lessons/adventure_basic/01-orders";
const LOCKED: &str = "reach a good ending first";

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let p = entry.unwrap().path();
        let dest = to.join(p.file_name().unwrap());
        if p.is_dir() {
            copy_dir(&p, &dest);
        } else {
            std::fs::copy(&p, &dest).unwrap();
        }
    }
}

/// The local app on a copy of the story fixture, so a test may edit it.
struct Local {
    app: Router,
    state: AppState,
    learner: String,
    modules: tempfile::TempDir,
    data: tempfile::TempDir,
}

impl Local {
    fn new() -> Self {
        let modules = tempfile::tempdir().unwrap();
        copy_dir(
            Path::new("tests/fixtures_story/basic"),
            &modules.path().join("basic"),
        );
        let data = tempfile::tempdir().unwrap();
        let (loaded, errors) = load_modules(modules.path());
        assert!(errors.is_empty(), "{errors:?}");
        let shared = Arc::new(SharedModules::new(loaded, errors));
        let mut state = AppState::local(shared, data.path(), 4747, None).unwrap();
        state.device_id = "dev-test".into();
        let learner = state.store.create_learner("Alex").unwrap().id;
        Local {
            app: app(state.clone()),
            state,
            learner,
            modules,
            data,
        }
    }

    /// Loads the (edited) fixture again.
    fn reload(&self) {
        let (loaded, errors) = load_modules(self.modules.path());
        assert!(errors.is_empty(), "{errors:?}");
        self.state.modules.swap(loaded, errors);
    }

    fn lesson_dir(&self) -> std::path::PathBuf {
        self.modules.path().join("basic/01-case/01-orders")
    }

    /// The learner's working copy of the story lesson.
    fn work_dir(&self) -> std::path::PathBuf {
        self.data
            .path()
            .join("work")
            .join(&self.learner)
            .join("adventure_basic/01-orders")
    }

    async fn send(&self, req: Request<Body>) -> (StatusCode, Value) {
        send(&self.app, req).await
    }

    async fn get(&self, path: &str) -> (StatusCode, Value) {
        self.send(
            Request::get(path)
                .header("host", HOST)
                .body(Body::empty())
                .unwrap(),
        )
        .await
    }

    async fn post(&self, path: &str, body: Option<Value>) -> (StatusCode, Value) {
        self.send(post(path, body)).await
    }

    async fn story(&self, path: &[&str]) -> (StatusCode, Value) {
        self.post(&format!("{LESSON}/story"), Some(json!({ "path": path })))
            .await
    }

    fn attempts(&self) -> Vec<Event> {
        attempts(self.state.store.events_for(&self.learner).unwrap())
    }

    fn kinds(&self) -> Vec<EventKind> {
        self.state
            .store
            .events_for(&self.learner)
            .unwrap()
            .into_iter()
            .map(|e| e.kind)
            .collect()
    }
}

fn attempts(events: Vec<Event>) -> Vec<Event> {
    events
        .into_iter()
        .filter(|e| e.kind == EventKind::Attempt)
        .collect()
}

fn post(path: &str, body: Option<Value>) -> Request<Body> {
    let b = Request::post(path)
        .header("host", HOST)
        .header("origin", ORIGIN);
    match body {
        Some(v) => b
            .header("content-type", "application/json")
            .body(Body::from(v.to_string()))
            .unwrap(),
        None => b.body(Body::empty()).unwrap(),
    }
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

fn ids(v: &Value, key: &str) -> Vec<String> {
    v[key]
        .as_array()
        .unwrap_or_else(|| panic!("no {key}: {v}"))
        .iter()
        .map(|c| c["to"].as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn story_route_returns_start_for_empty_path() {
    let l = Local::new();
    let (status, v) = l.story(&[]).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["step"], 1, "{v}");
    assert_eq!(v["scene"]["id"], "start");
    assert_eq!(v["scene"]["question"], "What do you do first?");
    let html = v["scene"]["html"].as_str().unwrap();
    assert!(html.starts_with("<p>The dashboard says"), "{html}");
    assert_eq!(ids(&v, "choices"), ["channel", "refresh"]);
    assert_eq!(
        v["choices"][0]["text"],
        "Ask in the team channel who owns the orders tables"
    );
    assert_eq!(v["facts"], json!([]));
    assert_eq!(v["ending"], Value::Null);
    assert_eq!(v["final_unlocked"], false);
    assert_eq!(v["review"], Value::Null);
    assert_eq!(v["truncated"], Value::Null);
}

#[tokio::test]
async fn hidden_choice_not_sent() {
    let l = Local::new();
    let (_, v) = l.story(&["start"]).await;
    assert!(!ids(&v, "choices").contains(&"fix".to_string()), "{v}");
    // Back at the start once `owner` is known, the direct message shows.
    let (status, v) = l.story(&["start", "channel", "start"]).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["step"], 3);
    assert_eq!(ids(&v, "choices"), ["channel", "refresh", "fix"]);
    assert_eq!(
        v["facts"],
        json!(["The orders tables are owned by Priya in Finance."])
    );
}

#[tokio::test]
async fn path_is_saved_and_reloaded() {
    let l = Local::new();
    let (status, _) = l.story(&["start", "channel"]).await;
    assert_eq!(status, StatusCode::OK);
    // The lesson GET says it is a story, and never sends the scenes.
    let (status, lesson) = l.get(LESSON).await;
    assert_eq!(status, StatusCode::OK, "{lesson}");
    assert_eq!(lesson["story"], true, "{lesson}");
    let brief = lesson["brief_html"].as_str().unwrap();
    assert!(brief.contains("The weekly sales dashboard"), "{brief}");
    assert!(!brief.contains("<h2>"), "{brief}");
    // The final question waits for a good ending, as its hint does.
    assert_eq!(lesson["final_question_html"], Value::Null, "{lesson}");
    let all = lesson.to_string();
    for scene_text in [
        "Priya in Finance replies",
        "Replies trickle in",
        "orders_v2",
    ] {
        assert!(!all.contains(scene_text), "{scene_text} sent: {all}");
    }
    // The hint stays with the final question, behind a good ending.
    assert_eq!(lesson["hint_html"], Value::Null, "{lesson}");
    let (status, v) = l.story(&[]).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["step"], 2, "{v}");
    assert_eq!(v["scene"]["id"], "channel");
    assert_eq!(ids(&v, "choices"), ["lineage", "waited", "start"]);
}

#[tokio::test]
async fn fatal_ending_records_one_attempt() {
    let l = Local::new();
    let path = ["start", "channel", "waited"];
    let (status, v) = l.story(&path).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["choices"], json!([]));
    assert_eq!(v["ending"]["kind"], "fatal", "{v}");
    assert_eq!(v["ending"]["decisive_step"], 2);
    let better = v["ending"]["better_html"].as_str().unwrap();
    assert!(better.contains("go and look at the lineage"), "{better}");
    assert_eq!(v["final_unlocked"], false);
    assert_eq!(v["review"], Value::Null);
    let a = l.attempts();
    assert_eq!(a.len(), 1, "{a:?}");
    let d = &a[0].detail;
    assert_eq!(d["passed"], false, "{d}");
    assert_eq!(d["blank"], false, "{d}");
    assert_eq!(d["fault"], false, "{d}");
    assert_eq!(d["revision"], 1, "{d}");
    assert_eq!(
        d["story"],
        json!({"ending": "waited", "kind": "fatal", "decisive": "channel", "steps": 3})
    );
    // The same path again, and the resume of it, record nothing new.
    l.story(&path).await;
    l.story(&[]).await;
    assert_eq!(l.attempts().len(), 1);
    // The decisive step is the decisive scene's last visit.
    let (_, v) = l
        .story(&["start", "channel", "start", "channel", "waited"])
        .await;
    assert_eq!(v["ending"]["decisive_step"], 4, "{v}");
    assert_eq!(l.attempts().len(), 2);
}

#[tokio::test]
async fn final_question_locked_until_good_ending() {
    let l = Local::new();
    let check = format!("{LESSON}/check");
    let hint = format!("{LESSON}/hint");
    let solution = format!("{LESSON}/solution");
    let answer = || Some(json!({"answer": "orders_clean"}));
    for path in [
        &[][..],
        &["start", "channel", "lineage"],
        &["start", "refresh"],
    ] {
        if !path.is_empty() {
            l.story(path).await;
        }
        for (route, body) in [(&check, answer()), (&hint, None), (&solution, None)] {
            let (status, v) = l.post(route, body).await;
            assert_eq!(status, StatusCode::CONFLICT, "{route} at {path:?}: {v}");
            assert_eq!(v["error"], LOCKED, "{route}");
        }
    }
    let before = l.kinds();
    assert!(!before.contains(&EventKind::Hinted), "{before:?}");
    assert!(!before.contains(&EventKind::Revealed), "{before:?}");
    // Only the fatal refresh ending is recorded.
    assert_eq!(l.attempts().len(), 1);

    let (_, v) = l.story(&["start", "channel", "lineage", "fix"]).await;
    assert_eq!(v["final_unlocked"], true, "{v}");
    let (status, v) = l.post(&hint, None).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let hint_html = v["hint_html"].as_str().unwrap();
    assert!(hint_html.contains("The lineage view lists"), "{hint_html}");
    let (status, v) = l.post(&solution, None).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let (status, v) = l.post(&check, answer()).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["passed"], true, "{v}");
    // A lesson GET at a good ending carries the hint again.
    let (_, lesson) = l.get(LESSON).await;
    assert!(lesson["hint_html"].is_string(), "{lesson}");
    // Going back locks it again.
    l.story(&["start", "channel"]).await;
    let (status, _) = l.post(&check, answer()).await;
    assert_eq!(status, StatusCode::CONFLICT);
}

#[tokio::test]
async fn good_path_then_right_answer_passes() {
    let l = Local::new();
    let path = ["start", "channel", "start", "channel", "lineage", "fix"];
    let (status, v) = l.story(&path).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["ending"]["kind"], "good", "{v}");
    assert_eq!(v["ending"]["decisive_step"], Value::Null);
    assert_eq!(v["ending"]["better_html"], Value::Null);
    assert_eq!(v["final_unlocked"], true);
    assert_eq!(
        v["review"],
        json!({
            "steps": 6,
            "best_steps": 4,
            "best": ["start", "channel", "lineage", "fix"],
            "best_choices": [
                "Ask in the team channel who owns the orders tables",
                "Open the lineage view for the dashboard",
                "Point the dashboard at orders_clean and tell Priya",
            ],
            "detours": [{"step": 3, "cost": "Half a day waiting for replies"}],
        })
    );
    // Reaching a good ending records nothing by itself.
    assert!(l.attempts().is_empty());

    let (status, v) = l
        .post(
            &format!("{LESSON}/check"),
            Some(json!({"answer": "orders_v2"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["passed"], false);
    let (status, v) = l
        .post(
            &format!("{LESSON}/check"),
            Some(json!({"answer": "orders_clean"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["passed"], true, "{v}");
    let a = l.attempts();
    assert_eq!(a.len(), 2, "{a:?}");
    let story = json!({"ending": "fix", "kind": "good", "steps": 6, "best_steps": 4});
    for (e, passed) in a.iter().zip([false, true]) {
        assert_eq!(e.detail["passed"], passed, "{}", e.detail);
        assert_eq!(e.detail["story"], story, "{}", e.detail);
        assert_eq!(e.detail["revision"], 1, "{}", e.detail);
    }
    let kinds = l.kinds();
    assert_eq!(kinds.last(), Some(&EventKind::Passed), "{kinds:?}");
}

#[tokio::test]
async fn stale_path_truncates_to_last_valid_step() {
    let l = Local::new();
    // An unknown scene id: the valid prefix is kept and saved.
    let (status, v) = l.story(&["start", "nowhere", "fix"]).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["step"], 1, "{v}");
    assert_eq!(v["scene"]["id"], "start");
    assert!(v["truncated"]["reason"].is_string(), "{v}");
    let (_, v) = l.story(&[]).await;
    assert_eq!(v["step"], 1, "{v}");
    assert_eq!(v["truncated"], Value::Null, "{v}");

    // A choice the scene doesn't offer (the hidden one, before `owner`).
    let (_, v) = l.story(&["start", "fix"]).await;
    assert_eq!(v["step"], 1, "{v}");
    assert!(v["truncated"]["reason"].is_string(), "{v}");
    assert_eq!(v["final_unlocked"], false);

    // A path saved before the story lost a scene mid-path.
    l.story(&["start", "channel", "lineage"]).await;
    std::fs::remove_file(l.lesson_dir().join("scenes/lineage.md")).unwrap();
    l.reload();
    let (status, v) = l.story(&[]).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["step"], 2, "{v}");
    assert_eq!(v["scene"]["id"], "channel");
    assert!(v["truncated"]["reason"].is_string(), "{v}");
    let (_, v) = l.story(&[]).await;
    assert_eq!(v["step"], 2, "{v}");
    assert_eq!(v["truncated"], Value::Null, "{v}");
}

#[tokio::test]
async fn scene_files_never_served() {
    let l = Local::new();
    for name in ["scenes/start.md", "facts.toml", "lesson.md"] {
        let (status, v) = l.get(&format!("{LESSON}/files/{name}")).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{name}: {v}");
        assert!(!v.to_string().contains("+++"), "{name}: {v}");
    }
}

#[tokio::test]
async fn story_route_refuses_other_lessons() {
    let l = Local::new();
    let (status, v) = l
        .post(
            "/api/lessons/adventure_basic/nope/story",
            Some(json!({"path": []})),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{v}");
    let s = Server::new();
    let (status, v) = s
        .json(
            "/api/lessons/mem/01-answer/story",
            json!({"path": ["start"]}),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{v}");
}

// ---- the server: the path is a stored file, in progress.db -------------

const S_HOST: &str = "192.168.1.22:8747";
const S_ORIGIN: &str = "http://192.168.1.22:8747";

struct Server {
    app: Router,
    state: AppState,
    user_id: String,
    _data: tempfile::TempDir,
    _modules: tempfile::TempDir,
}

impl Server {
    fn new() -> Self {
        let modules = tempfile::tempdir().unwrap();
        copy_dir(
            Path::new("tests/fixtures_story/basic"),
            &modules.path().join("basic"),
        );
        copy_dir(
            Path::new("tests/fixtures_server/mem"),
            &modules.path().join("mem"),
        );
        let data = tempfile::tempdir().unwrap();
        let (loaded, errors) = load_modules(modules.path());
        assert!(errors.is_empty(), "{errors:?}");
        let config = ServerConfig {
            bind: "0.0.0.0:8747".parse().unwrap(),
            public_origins: vec![S_ORIGIN.parse().unwrap()],
            trusted_proxies: vec![],
            cookie_secure: CookieSecure::Auto,
            data_dir: data.path().to_path_buf(),
            modules_dir: Some(modules.path().to_path_buf()),
            facilitator_course_scope: Default::default(),
            update_check_hours: trainer::server::DEFAULT_UPDATE_CHECK_HOURS,
            downloads_dir: None,
        };
        let state = AppState::server(Arc::new(SharedModules::new(loaded, errors)), config).unwrap();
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
            _data: data,
            _modules: modules,
        }
    }

    async fn json(&self, path: &str, body: Value) -> (StatusCode, Value) {
        self.method("POST", path, Some(body)).await
    }

    async fn method(&self, method: &str, path: &str, body: Option<Value>) -> (StatusCode, Value) {
        let b = Request::builder()
            .method(method)
            .uri(path)
            .header("host", S_HOST)
            .header("origin", S_ORIGIN);
        let req = match body {
            Some(v) => b
                .header("content-type", "application/json")
                .body(Body::from(v.to_string()))
                .unwrap(),
            None => b.body(Body::empty()).unwrap(),
        };
        send(&self.app, req).await
    }

    fn stored_path(&self) -> Option<String> {
        self.state
            .server
            .as_ref()
            .unwrap()
            .files
            .get(
                &self.user_id,
                "adventure_basic",
                "01-orders",
                1,
                "story_path.txt",
            )
            .unwrap()
            .map(|f| f.content)
    }
}

#[tokio::test]
async fn server_keeps_the_path_as_a_stored_file() {
    let s = Server::new();
    let (status, v) = s
        .json(
            &format!("{LESSON}/story"),
            json!({"path": ["start", "channel"]}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(s.stored_path().as_deref(), Some("start\nchannel\n"));
    let (_, v) = s
        .json(&format!("{LESSON}/story"), json!({"path": []}))
        .await;
    assert_eq!(v["scene"]["id"], "channel", "{v}");

    // The file routes never write (or read) it: the story route is its
    // only writer, so every saved path has been replayed.
    let file = format!("{LESSON}/files/story_path.txt");
    let (status, v) = s
        .method(
            "PUT",
            &file,
            Some(json!({"content": "start\nchannel\nlineage\nfix\n"})),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{v}");
    assert_eq!(s.stored_path().as_deref(), Some("start\nchannel\n"));
    let (status, _) = s.method("GET", &file, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, v) = s
        .json(
            &format!("{LESSON}/check"),
            json!({"answer": "orders_clean"}),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{v}");
    assert_eq!(v["error"], LOCKED);

    // A path stored some other way (a device's sync) is replayed on read.
    let files = &s.state.server.as_ref().unwrap().files;
    let (user, module, key) = (&s.user_id, "adventure_basic", "01-orders");
    let seq = files
        .get(user, module, key, 1, "story_path.txt")
        .unwrap()
        .map(|f| f.seq);
    files
        .save(user, module, key, 1, "story_path.txt", "start\nfix\n", seq)
        .unwrap();
    let (status, v) = s
        .json(
            &format!("{LESSON}/check"),
            json!({"answer": "orders_clean"}),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{v}");
    let (_, v) = s
        .json(&format!("{LESSON}/story"), json!({"path": []}))
        .await;
    assert_eq!(v["step"], 1, "{v}");
    assert!(v["truncated"]["reason"].is_string(), "{v}");

    // Through to a good ending, the check passes on the server too.
    s.json(
        &format!("{LESSON}/story"),
        json!({"path": ["start", "channel", "lineage", "fix"]}),
    )
    .await;
    let (status, v) = s
        .json(
            &format!("{LESSON}/check"),
            json!({"answer": "orders_clean"}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["passed"], true, "{v}");
}

#[tokio::test]
async fn response_carries_the_saved_path() {
    let l = Local::new();
    let path = ["start", "channel", "start"];
    let (_, v) = l.story(&path).await;
    assert_eq!(v["path"], json!(path), "{v}");
    let (_, v) = l.story(&[]).await;
    assert_eq!(v["path"], json!(path), "{v}");
    // A refused path answers with the prefix it saved.
    let (_, v) = l.story(&["start", "channel", "nowhere"]).await;
    assert_eq!(v["path"], json!(["start", "channel"]), "{v}");
    let (_, v) = l.story(&[]).await;
    assert_eq!(v["path"], json!(["start", "channel"]), "{v}");
}

#[tokio::test]
async fn best_choices_name_the_best_path() {
    let l = Local::new();
    let (_, v) = l.story(&["start", "channel", "lineage", "fix"]).await;
    assert_eq!(
        v["review"]["best"],
        json!(["start", "channel", "lineage", "fix"])
    );
    assert_eq!(
        v["review"]["best_choices"],
        json!([
            "Ask in the team channel who owns the orders tables",
            "Open the lineage view for the dashboard",
            "Point the dashboard at orders_clean and tell Priya",
        ])
    );
    assert_eq!(v["review"]["detours"], json!([]));
}

#[tokio::test]
async fn save_conflict_answers_from_the_stored_path() {
    let s = Server::new();
    let (status, _) = s
        .json(
            &format!("{LESSON}/story"),
            json!({"path": ["start", "channel"]}),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let files = &s.state.server.as_ref().unwrap().files;
    let (user, module, key) = (&s.user_id, "adventure_basic", "01-orders");
    let seq = files
        .get(user, module, key, 1, "story_path.txt")
        .unwrap()
        .map(|f| f.seq);
    // Another device saves first, from the same base, a little later.
    let later = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64
        + 60;
    let theirs = "start\nchannel\nlineage\n";
    files
        .put(
            user,
            module,
            key,
            1,
            "story_path.txt",
            theirs,
            later,
            "other",
            seq,
        )
        .unwrap();
    // A save from the stale base keeps theirs, and answers with it.
    let set = s.state.modules.snapshot();
    let m = set.modules.iter().find(|m| m.id == module).unwrap();
    let l = m.lesson(key).unwrap();
    let (stored, ours) = s
        .state
        .work
        .save_story_path(user, m, l, &["start".to_string()], seq)
        .unwrap();
    assert_eq!(stored, ["start", "channel", "lineage"]);
    assert!(!ours);
    assert_eq!(s.stored_path().as_deref(), Some(theirs));
    let (_, v) = s
        .json(&format!("{LESSON}/story"), json!({"path": []}))
        .await;
    assert_eq!(v["path"], json!(["start", "channel", "lineage"]), "{v}");
    assert_eq!(v["scene"]["id"], "lineage");
}

#[tokio::test]
async fn stored_path_over_the_cap_is_truncated() {
    let l = Local::new();
    l.story(&[]).await;
    let long: Vec<&str> = (0..600)
        .map(|i| if i % 2 == 0 { "start" } else { "channel" })
        .collect();
    let file = l.work_dir().join("story_path.txt");
    std::fs::write(&file, long.join("\n")).unwrap();
    let (status, v) = l.story(&[]).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["step"], 500, "{v}");
    assert_eq!(v["path"].as_array().unwrap().len(), 500);
    assert!(v["truncated"]["reason"].is_string(), "{v}");
    assert_eq!(std::fs::read_to_string(&file).unwrap().lines().count(), 500);
    let (_, v) = l.story(&[]).await;
    assert_eq!(v["truncated"], Value::Null, "{v}");
    // A posted path over the cap is refused outright.
    let (status, _) = l.story(&long).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn unreadable_stored_path_is_empty_not_500() {
    let l = Local::new();
    l.story(&[]).await;
    let file = l.work_dir().join("story_path.txt");
    for unreadable in ["folder", "not utf-8"] {
        let _ = std::fs::remove_file(&file);
        if unreadable == "folder" {
            std::fs::create_dir(&file).unwrap();
            std::fs::write(file.join("inside"), "x").unwrap();
        } else {
            std::fs::write(&file, [0xff, 0xfe, b'\n']).unwrap();
        }
        let (status, v) = l.get(LESSON).await;
        assert_eq!(status, StatusCode::OK, "{unreadable}: {v}");
        assert_eq!(v["hint_html"], Value::Null);
        for (route, body) in [
            ("check", Some(json!({"answer": "orders_clean"}))),
            ("hint", None),
            ("solution", None),
        ] {
            let (status, v) = l.post(&format!("{LESSON}/{route}"), body).await;
            assert_eq!(status, StatusCode::CONFLICT, "{unreadable} {route}: {v}");
            assert_eq!(v["error"], LOCKED);
        }
        let (status, v) = l.story(&[]).await;
        assert_eq!(status, StatusCode::OK, "{unreadable}: {v}");
        assert_eq!(v["path"], json!(["start"]), "{v}");
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "start\n");
    }
    // The folder was moved aside, never deleted.
    let moved = l.work_dir().join("story_path.txt.moved");
    assert_eq!(std::fs::read_to_string(moved.join("inside")).unwrap(), "x");
}

#[tokio::test]
async fn a_folder_in_the_way_is_moved_aside_with_its_contents() {
    let l = Local::new();
    l.story(&[]).await;
    let dir = l.work_dir();
    let file = dir.join("story_path.txt");
    // `.moved` is taken already, so the next is `.moved-1`, then `.moved-2`.
    std::fs::write(dir.join("story_path.txt.moved"), "mine").unwrap();
    for (n, name) in [(1, "story_path.txt.moved-1"), (2, "story_path.txt.moved-2")] {
        std::fs::remove_file(&file).unwrap();
        std::fs::create_dir_all(file.join("deep")).unwrap();
        std::fs::write(file.join("deep/notes.md"), format!("notes {n}")).unwrap();
        let (status, v) = l.story(&["start", "channel"]).await;
        assert_eq!(status, StatusCode::OK, "{v}");
        l.story(&["start"]).await;
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "start\n");
        let kept = dir.join(name).join("deep/notes.md");
        assert_eq!(std::fs::read_to_string(kept).unwrap(), format!("notes {n}"));
    }
    assert_eq!(
        std::fs::read_to_string(dir.join("story_path.txt.moved")).unwrap(),
        "mine"
    );
}

// ---- I1: an ending is recorded when a POST moves the path onto it -----

#[tokio::test]
async fn reload_does_not_record_a_fatal_ending_again() {
    let l = Local::new();
    let path = ["start", "channel", "waited"];
    l.story(&path).await;
    assert_eq!(l.attempts().len(), 1);
    // A reload: the lesson GET, the resume, and the same path posted again.
    for _ in 0..2 {
        l.get(LESSON).await;
        l.story(&[]).await;
        l.story(&path).await;
    }
    assert_eq!(l.attempts().len(), 1, "{:?}", l.attempts());
}

#[tokio::test]
async fn same_fatal_ending_after_start_again_records_again() {
    let l = Local::new();
    l.story(&["start", "channel", "waited"]).await;
    // Start again, then the same three steps, one POST each.
    l.story(&["start"]).await;
    l.story(&["start", "channel"]).await;
    let (_, v) = l.story(&["start", "channel", "waited"]).await;
    assert_eq!(v["ending"]["kind"], "fatal", "{v}");
    let a = l.attempts();
    assert_eq!(a.len(), 2, "{a:?}");
    assert_ne!(a[0].event_id, a[1].event_id);
    // Go back to the decisive step and on to the ending again: a third.
    l.story(&["start", "channel"]).await;
    l.story(&["start", "channel", "waited"]).await;
    assert_eq!(l.attempts().len(), 3);
}

#[tokio::test]
async fn linked_identity_rereading_a_synced_fatal_path_records_nothing() {
    let s = Server::new();
    let store = &s.state.store;
    let set = s.state.modules.snapshot();
    let m = set
        .modules
        .iter()
        .find(|m| m.id == "adventure_basic")
        .unwrap();
    let base = |id: &str, learner: &str, kind: EventKind, detail: Value| Event {
        event_id: id.into(),
        learner_id: learner.into(),
        device_id: "mac".into(),
        module_id: m.id.clone(),
        module_version: m.version.clone(),
        lesson_id: String::new(),
        kind,
        detail,
        at: 1,
    };
    // The Mac's learner, linked to this account, reached `waited` there.
    store
        .append(&base(
            "link",
            "mac-local",
            EventKind::LearnerLinked,
            json!({"local_id": "mac-local", "server_id": s.user_id}),
        ))
        .unwrap();
    let mut fatal = base(
        "mac-fatal",
        "mac-local",
        EventKind::Attempt,
        json!({
            "passed": false, "blank": false, "fault": false, "revision": 1,
            "failures": [],
            "story": {"ending": "waited", "kind": "fatal", "decisive": "channel", "steps": 3},
        }),
    );
    fatal.lesson_id = m.lesson_id(m.lesson("01-orders").unwrap());
    store.append(&fatal).unwrap();
    // Its path arrives by sync.
    s.state
        .server
        .as_ref()
        .unwrap()
        .files
        .save(
            &s.user_id,
            "adventure_basic",
            "01-orders",
            1,
            "story_path.txt",
            "start\nchannel\nwaited\n",
            None,
        )
        .unwrap();
    // Opened on the server: the lesson, then the player's resume, twice.
    for _ in 0..2 {
        let (status, _) = s.method("GET", LESSON, None).await;
        assert_eq!(status, StatusCode::OK);
        let (status, v) = s
            .json(&format!("{LESSON}/story"), json!({"path": []}))
            .await;
        assert_eq!(status, StatusCode::OK, "{v}");
        assert_eq!(v["ending"]["kind"], "fatal", "{v}");
    }
    let a = attempts(store.events_for(&s.user_id).unwrap());
    assert_eq!(a.len(), 1, "{a:?}");
    assert_eq!(a[0].event_id, "mac-fatal");
}

// ---- I2: the final question is sent only after a good ending ---------

#[tokio::test]
async fn final_question_html_waits_for_a_good_ending() {
    const FQ: &str = "Which table should the dashboard read from?";
    let l = Local::new();
    let (_, lesson) = l.get(LESSON).await;
    assert_eq!(lesson["final_question_html"], Value::Null, "{lesson}");
    for path in [
        &["start"][..],
        &["start", "channel", "lineage"],
        &["start", "channel", "waited"],
    ] {
        let (_, v) = l.story(path).await;
        assert_eq!(v["final_question_html"], Value::Null, "{path:?}: {v}");
        assert!(!v.to_string().contains(FQ), "{path:?}: {v}");
        let (_, lesson) = l.get(LESSON).await;
        assert_eq!(lesson["final_question_html"], Value::Null, "{lesson}");
    }
    let (_, v) = l.story(&["start", "channel", "lineage", "fix"]).await;
    let fq = v["final_question_html"]
        .as_str()
        .unwrap_or_else(|| panic!("{v}"));
    assert!(fq.contains(FQ), "{fq}");
    assert!(!fq.contains("<h2>"), "{fq}");
    let (_, lesson) = l.get(LESSON).await;
    let fq = lesson["final_question_html"].as_str().unwrap();
    assert!(fq.contains(FQ), "{fq}");
    // Going back holds it back again.
    let (_, v) = l.story(&["start", "channel"]).await;
    assert_eq!(v["final_question_html"], Value::Null, "{v}");
    let (_, lesson) = l.get(LESSON).await;
    assert_eq!(lesson["final_question_html"], Value::Null, "{lesson}");

    // The same on the server.
    let s = Server::new();
    let (_, lesson) = s.method("GET", LESSON, None).await;
    assert_eq!(lesson["final_question_html"], Value::Null, "{lesson}");
    let (_, v) = s
        .json(
            &format!("{LESSON}/story"),
            json!({"path": ["start", "refresh"]}),
        )
        .await;
    assert_eq!(v["final_question_html"], Value::Null, "{v}");
    let (_, v) = s
        .json(
            &format!("{LESSON}/story"),
            json!({"path": ["start", "channel", "lineage", "fix"]}),
        )
        .await;
    assert!(
        v["final_question_html"].as_str().unwrap().contains(FQ),
        "{v}"
    );
    let (_, lesson) = s.method("GET", LESSON, None).await;
    assert!(lesson["final_question_html"].as_str().unwrap().contains(FQ));
}

#[tokio::test]
async fn story_without_a_start_scene_is_a_plain_error() {
    let l = Local::new();
    l.story(&["start", "channel"]).await;
    std::fs::remove_file(l.lesson_dir().join("scenes/start.md")).unwrap();
    l.reload();
    for path in [&[][..], &["start"], &["channel", "lineage"]] {
        let (status, v) = l.story(path).await;
        assert_eq!(status, StatusCode::CONFLICT, "{path:?}: {v}");
        assert_eq!(v["error"], "a story needs scenes/start.md", "{v}");
    }
    let (status, v) = l.get(LESSON).await;
    assert_eq!(status, StatusCode::OK, "{v}");
}
