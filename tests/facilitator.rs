//! The facilitator's event routes (Plan 2d Task 2): creating events with
//! their defaults, settings frozen after the lobby, the lifecycle control
//! and the audit trail. Gating itself is in `tests/roles.rs`.

use std::net::SocketAddr;
use std::path::Path;
use std::sync::{Arc, Mutex};

use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;
use trainer::accounts::{User, UserRole};
use trainer::eventmode::{BonusMode, EventSettings, LogKind};
use trainer::module::{load_module, Module};
use trainer::server::{ServerConfig, ServerHooks};
use trainer::web::auth::SESSION_COOKIE;
use trainer::web::{app, AppState, SharedModules};

const LAN: &str = "192.168.1.22:8747";
const LAN_ORIGIN: &str = "http://192.168.1.22:8747";
const TUNNEL_ORIGIN: &str = "https://course.example.net";

#[cfg(feature = "sandbox")]
#[path = "support/runtime.rs"]
mod support;

/// The sandbox these tests share, on an ordinary folder.
#[cfg(feature = "sandbox")]
fn shared_sandbox() -> Arc<trainer::sandbox::Sandbox> {
    use std::sync::OnceLock;
    use trainer::sandbox::{Sandbox, SandboxConfig};
    static S: OnceLock<(Arc<Sandbox>, tempfile::TempDir)> = OnceLock::new();
    S.get_or_init(|| {
        support::require_sqlite("the facilitator sandbox tests");
        let scratch = tempfile::tempdir().unwrap();
        let mut cfg = SandboxConfig::new(support::runtime_dir(), scratch.path());
        cfg.dev_scratch = true;
        (Sandbox::new(cfg).unwrap(), scratch)
    })
    .0
    .clone()
}

struct Server {
    app: Router,
    state: AppState,
    log: Arc<Mutex<Vec<String>>>,
    fay: User,
    cookie: String,
    _data: tempfile::TempDir,
}

fn module(path: &str) -> Module {
    load_module(&Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).expect("module loads")
}

impl Server {
    /// A server playing `modules`, with a signed-in facilitator, Fay.
    fn new(modules: Vec<Module>, setup: impl FnOnce(&mut AppState)) -> Self {
        let data = tempfile::tempdir().unwrap();
        let config = ServerConfig {
            bind: "0.0.0.0:8747".parse().unwrap(),
            public_origins: vec![LAN_ORIGIN.parse().unwrap(), TUNNEL_ORIGIN.parse().unwrap()],
            trusted_proxies: Vec::new(),
            cookie_secure: Default::default(),
            data_dir: data.path().to_path_buf(),
            modules_dir: Some(data.path().join("modules")),
            facilitator_course_scope: Default::default(),
            update_check_hours: trainer::server::DEFAULT_UPDATE_CHECK_HOURS,
            downloads_dir: None,
        };
        let log = Arc::new(Mutex::new(Vec::new()));
        let sink = log.clone();
        let hooks = ServerHooks {
            log: Arc::new(move |line| sink.lock().unwrap().push(line)),
            ..ServerHooks::default()
        };
        let shared = Arc::new(SharedModules::new(modules, Vec::new()));
        let mut state = AppState::server_with(shared, config, hooks).unwrap();
        setup(&mut state);
        let peer: SocketAddr = "192.168.1.50:50000".parse().unwrap();
        let app = app(state.clone()).layer(MockConnectInfo(peer));
        let mut s = Server {
            app,
            state,
            log,
            fay: dummy(),
            cookie: String::new(),
            _data: data,
        };
        s.fay = s.user("fay", &[UserRole::Facilitator]);
        s.cookie = s.cookie_for(&s.fay);
        s
    }

    fn fixture() -> Self {
        Self::new(vec![module("tests/fixtures_events/events")], |_| {})
    }

    fn server(&self) -> &trainer::server::ServerState {
        self.state.server.as_deref().unwrap()
    }

    fn user(&self, username: &str, roles: &[UserRole]) -> User {
        self.server()
            .accounts
            .create_user(username, username, None, roles)
            .unwrap()
    }

    fn cookie_for(&self, user: &User) -> String {
        let (secret, _) = self.server().sessions.create(&user.id).unwrap();
        format!("{SESSION_COOKIE}={secret}")
    }

    async fn send_as(
        &self,
        cookie: &str,
        method: Method,
        path: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let req = Request::builder()
            .method(method)
            .uri(path)
            .header("host", LAN)
            .header("origin", LAN_ORIGIN)
            .header("cookie", cookie);
        let req = match body {
            Some(b) => req
                .header("content-type", "application/json")
                .body(Body::from(b.to_string())),
            None => req.body(Body::empty()),
        }
        .unwrap();
        let res = self.app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    async fn send(&self, method: Method, path: &str, body: Option<Value>) -> (StatusCode, Value) {
        self.send_as(&self.cookie, method, path, body).await
    }

    /// A draft event on the fixture with `tables` tables; its id.
    async fn event(&self, title: &str, tables: usize) -> String {
        let (status, body) = self
            .send(
                Method::POST,
                "/api/facilitator/events",
                Some(json!({"title": title, "module_id": "events", "tables": tables})),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        body["id"].as_str().unwrap().to_string()
    }

    async fn go(&self, id: &str, to: &str) -> (StatusCode, Value) {
        self.send(
            Method::POST,
            &format!("/api/facilitator/events/{id}/transition"),
            Some(json!({ "to": to })),
        )
        .await
    }

    async fn patch(&self, id: &str, body: Value) -> (StatusCode, Value) {
        self.send(
            Method::PATCH,
            &format!("/api/facilitator/events/{id}"),
            Some(body),
        )
        .await
    }

    fn lines(&self) -> Vec<String> {
        self.log.lock().unwrap().clone()
    }
}

fn dummy() -> User {
    User {
        id: String::new(),
        username: String::new(),
        display_name: String::new(),
        roles: Vec::new(),
        team_id: None,
        created_at: 0,
        disabled: false,
    }
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|s| s.as_str().unwrap().to_string())
        .collect()
}

/// What creating on case-0 with no settings gives, with or without the
/// sandbox: the play chapter `play`, `03-case-closed` gated, assigned
/// tables, hints after two wrong answers, and "Table 1…3".
async fn case_0_defaults(s: &Server, play: &str) {
    let (status, body) = s
        .send(
            Method::POST,
            "/api/facilitator/events",
            Some(json!({"title": "Case night", "module_id": "case-0", "tables": 3})),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(body["state"], "draft");
    assert_eq!(body["module_id"], "case-0");
    assert_eq!(body["created_by"], json!(s.fay.id));
    let settings = &body["settings"];
    assert_eq!(strings(&settings["play_chapters"]), [play]);
    assert_eq!(strings(&settings["gated_chapters"]), ["03-case-closed"]);
    assert_eq!(settings["team_mode"], "assigned");
    assert_eq!(settings["hint_unlock_after"], 2);
    let names: Vec<&str> = body["teams"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Table 1", "Table 2", "Table 3"]);

    // The case starts in lesson 1 of `01-the-case`, whichever chapter plays.
    let m = module("modules/case-0");
    let settings: EventSettings = serde_json::from_value(settings.clone()).unwrap();
    let scope = settings.play_scope(&m);
    let first = &m.chapters[0].lessons[0];
    assert_eq!(m.chapters[0].dir, "01-the-case");
    assert!(
        scope.iter().any(|l| l.key == first.key),
        "lesson 1 of 01-the-case is in the scope"
    );
}

#[tokio::test]
async fn create_event_defaults_on_case_0() {
    let s = Server::new(vec![module("modules/case-0")], |_| {});
    case_0_defaults(&s, "02-without-sql").await;
}

/// The create form's module list: only modules an event can play here,
/// each chapter with how many of its lessons can't be in an event.
#[tokio::test]
async fn event_modules_list_playable_modules_and_chapters() {
    let s = Server::new(
        vec![
            module("tests/fixtures_events/events"),
            module("modules/case-0"),
            module("modules/vim"),
        ],
        |_| {},
    );
    let (status, body) = s.send(Method::GET, "/api/facilitator/modules", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let list = body.as_array().unwrap();
    let ids: Vec<&str> = list.iter().map(|m| m["id"].as_str().unwrap()).collect();
    // Vim's lessons need a terminal: no event can play it here.
    assert_eq!(ids, ["events", "case-0"]);

    let chapters = |id: &str| -> Vec<(String, u64, u64)> {
        list.iter().find(|m| m["id"] == id).unwrap()["chapters"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| {
                (
                    c["dir"].as_str().unwrap().to_string(),
                    c["lessons"].as_u64().unwrap(),
                    c["needs_local"].as_u64().unwrap(),
                )
            })
            .collect()
    };
    // Learner Python can't be in an event (P4).
    assert_eq!(
        chapters("events"),
        [
            ("01-warm-up".to_string(), 3, 0),
            ("02-python".to_string(), 2, 1),
            ("03-debrief".to_string(), 1, 0),
        ]
    );
    // Without the sandbox, case-0's SQL chapter needs the local app.
    let case = chapters("case-0");
    assert_eq!(case[0].0, "01-the-case");
    assert!(case[0].2 > 0, "{case:?}");
    assert_eq!(case[1], ("02-without-sql".to_string(), case[1].1, 0));
    // Lesson titles by key, for the board's cards.
    let titles = &list[1]["lesson_titles"];
    assert_eq!(titles.as_object().unwrap().len(), 14, "{titles}");
    assert_eq!(titles["upstream-no-sql"], "Clue 1: Upstream");
    let defaults = &list[1]["defaults"];
    assert_eq!(strings(&defaults["play_chapters"]), ["02-without-sql"]);
    assert_eq!(defaults["bonus_mode"], "first");

    // Facilitators only.
    let lee = s.user("lee", &[UserRole::Learner]);
    let (status, _) = s
        .send_as(
            &s.cookie_for(&lee),
            Method::GET,
            "/api/facilitator/modules",
            None,
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[cfg(feature = "sandbox")]
#[tokio::test]
async fn create_event_defaults_on_case_0_with_the_sandbox() {
    let s = Server::new(vec![module("modules/case-0")], |st| {
        st.sandbox = Some(shared_sandbox())
    });
    case_0_defaults(&s, "01-the-case").await;
}

#[tokio::test]
async fn create_event_checks_its_tables_module_and_settings() {
    let s = Server::fixture();
    let new = |body: Value| s.send(Method::POST, "/api/facilitator/events", Some(body));
    for (body, why) in [
        (
            json!({"title": "E", "module_id": "events", "tables": 0}),
            "no tables",
        ),
        (
            json!({"title": "E", "module_id": "events", "tables": 31}),
            "too many",
        ),
        // Checked before any name is made: no allocation, no panic (I2).
        (
            json!({"title": "E", "module_id": "events", "tables": 1u64 << 40}),
            "2^40",
        ),
        (
            json!({"title": "E", "module_id": "events", "tables": usize::MAX}),
            "usize::MAX",
        ),
        (json!({"title": "E", "module_id": "events"}), "neither"),
        (
            json!({"title": "E", "module_id": "events", "tables": 2, "names": ["A"]}),
            "both",
        ),
        (
            json!({"title": "E", "module_id": "events", "names": ["x".repeat(41)]}),
            "a long name",
        ),
        (
            json!({"title": "E", "module_id": "nope", "tables": 1}),
            "no module",
        ),
        (
            json!({"title": " ", "module_id": "events", "tables": 1}),
            "no title",
        ),
        (
            json!({"title": "E", "module_id": "events", "tables": 1,
                   "settings": {"play_chapters": ["02-python"]}}),
            "learner Python",
        ),
        (
            json!({"title": "E", "module_id": "events", "tables": 1,
                   "settings": {"show_answer": true}}),
            "an unknown setting",
        ),
    ] {
        let (status, body) = new(body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{why}: {body}");
    }
    assert!(s.server().events.list().unwrap().is_empty());

    // Named tables, and settings laid over the defaults.
    let (status, body) = new(json!({
        "title": "Named", "module_id": "events", "names": ["Red", "Blue"],
        "settings": {"team_mode": "self_select", "points": {"clue": 120}}
    }))
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(body["teams"][1]["name"], "Blue");
    assert_eq!(body["settings"]["team_mode"], "self_select");
    assert_eq!(body["settings"]["points"]["clue"], 120);
    assert_eq!(body["settings"]["points"]["accusation"], 300);
    assert_eq!(strings(&body["settings"]["play_chapters"]), ["01-warm-up"]);
}

#[tokio::test]
async fn events_list_newest_first_and_are_shared() {
    let s = Server::fixture();
    let first = s.event("First", 2).await;
    let second = s.event("Second", 1).await;
    let sam = s.user("sam", &[UserRole::Learner]);
    let team = s.server().events.teams(&first).unwrap()[0].id.clone();
    s.server()
        .events
        .add_members(&first, &[&sam.id], Some(&team), &s.fay.id)
        .unwrap();

    // A co-facilitator sees and runs the same events.
    let gus = s.user("gus", &[UserRole::Facilitator]);
    let gus = s.cookie_for(&gus);
    let (status, list) = s
        .send_as(&gus, Method::GET, "/api/facilitator/events", None)
        .await;
    assert_eq!(status, StatusCode::OK);
    let ids: Vec<&str> = list
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, [second.as_str(), first.as_str()], "newest first");
    assert_eq!(list[1]["title"], "First");
    assert_eq!(list[1]["module_id"], "events");
    assert_eq!(list[1]["state"], "draft");
    assert_eq!(list[1]["team_mode"], "assigned");
    assert_eq!(list[1]["tables"], 2);
    assert_eq!(list[1]["members"], 1);
    assert_eq!(list[1]["created_by"], json!(s.fay.id));
    let (status, _) = s
        .send_as(
            &gus,
            Method::POST,
            &format!("/api/facilitator/events/{first}/transition"),
            Some(json!({"to": "lobby"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn event_detail_has_roster_tables_and_card_origin() {
    let s = Server::fixture();
    let id = s.event("Detail", 2).await;
    let teams = s.server().events.teams(&id).unwrap();
    let sam = s.user("sam", &[UserRole::Learner]);
    let kim = s.user("kim", &[UserRole::Learner]);
    s.server()
        .events
        .add_members(&id, &[&sam.id], Some(&teams[1].id), &s.fay.id)
        .unwrap();
    s.server()
        .events
        .add_members(&id, &[&kim.id], None, &s.fay.id)
        .unwrap();
    let (status, body) = s
        .send(Method::GET, &format!("/api/facilitator/events/{id}"), None)
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["title"], "Detail");
    assert_eq!(body["state"], "draft");
    assert_eq!(body["teams"].as_array().unwrap().len(), 2);
    assert_eq!(body["roster"][0]["username"], "sam");
    assert_eq!(body["roster"][0]["display_name"], "sam");
    assert_eq!(body["roster"][0]["table"], "Table 2");
    assert_eq!(body["roster"][0]["team_id"], json!(teams[1].id));
    assert_eq!(body["roster"][1]["username"], "kim");
    assert_eq!(body["roster"][1]["table"], Value::Null);
    // The tunnel's https origin, though the request came over the LAN (P14).
    assert_eq!(body["card_origin"], TUNNEL_ORIGIN);

    let (status, _) = s
        .send(Method::GET, "/api/facilitator/events/nope", None)
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn tables_are_added_and_renamed() {
    let s = Server::fixture();
    let id = s.event("Tables", 1).await;
    let teams = format!("/api/facilitator/events/{id}/teams");
    let (status, t2) = s.send(Method::POST, &teams, None).await;
    assert_eq!(status, StatusCode::CREATED, "{t2}");
    assert_eq!(t2["name"], "Table 2");
    assert!(t2["learner_id"].as_str().unwrap().starts_with("team:"));
    let (status, t3) = s
        .send(Method::POST, &teams, Some(json!({"name": "Late"})))
        .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(t3["name"], "Late");

    let rename = format!("{teams}/{}", t2["id"].as_str().unwrap());
    let (status, body) = s
        .send(Method::PATCH, &rename, Some(json!({"name": "Owls"})))
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["name"], "Owls");
    for bad in [String::new(), "x".repeat(41)] {
        let (status, _) = s
            .send(Method::PATCH, &rename, Some(json!({ "name": bad })))
            .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }
    let (status, _) = s
        .send(
            Method::PATCH,
            &rename,
            Some(json!({"name": "x".repeat(40)})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "40 characters is fine");
    let (status, _) = s
        .send(
            Method::PATCH,
            &format!("{teams}/nope"),
            Some(json!({"name": "A"})),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // A late table can start while running, not after the reveal.
    s.go(&id, "lobby").await;
    s.go(&id, "running").await;
    let (status, _) = s.send(Method::POST, &teams, None).await;
    assert_eq!(status, StatusCode::CREATED, "while running");
    s.go(&id, "revealed").await;
    let (status, _) = s.send(Method::POST, &teams, None).await;
    assert_eq!(status, StatusCode::CONFLICT, "after the reveal");
}

#[tokio::test]
async fn illegal_transition_is_409_with_reason() {
    let s = Server::fixture();
    let id = s.event("Moves", 1).await;
    let (status, body) = s.go(&id, "running").await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(
        body["error"],
        trainer::eventmode::state::transition(
            trainer::eventmode::EventState::Draft,
            trainer::eventmode::EventState::Running
        )
        .unwrap_err()
    );
    let (status, body) = s.go(&id, "draft").await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["error"], "The event is already in that state");
    let (status, _) = s.go(&id, "started").await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "no such state");

    // Start, Pause, Resume, Reveal and Close.
    for to in ["lobby", "running", "paused", "running", "revealed"] {
        let (status, body) = s.go(&id, to).await;
        assert_eq!(status, StatusCode::OK, "{to}: {body}");
        assert_eq!(body["state"], to);
    }
    let (status, body) = s.go(&id, "running").await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["error"], "A revealed event can only be closed");
    let (status, _) = s.go(&id, "closed").await;
    assert_eq!(status, StatusCode::OK);
    let (status, body) = s.go(&id, "lobby").await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["error"], "Nothing leaves a closed event");
    assert_eq!(
        s.server().events.get(&id).unwrap().state.as_str(),
        "closed",
        "the refusals changed nothing"
    );
}

#[tokio::test]
async fn settings_frozen_after_lobby() {
    let s = Server::fixture();
    let id = s.event("Frozen", 1).await;

    let (status, body) = s
        .patch(&id, json!({"settings": {"team_mode": "self_select"}}))
        .await;
    assert_eq!(status, StatusCode::OK, "draft: {body}");
    assert_eq!(body["settings"]["team_mode"], "self_select");
    assert_eq!(strings(&body["settings"]["play_chapters"]), ["01-warm-up"]);
    // Re-validated, and an unknown key refused.
    for bad in [
        json!({"settings": {"play_chapters": ["nope"]}}),
        json!({"settings": {"hint_unlock_after": 11}}),
        json!({"points": {"clue": 1001}}),
        json!({"settings": {"show_answer": true}}),
        json!({"points": {"bonus": 1}}),
    ] {
        let (status, body) = s.patch(&id, bad.clone()).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{bad}: {body}");
    }

    s.go(&id, "lobby").await;
    let (status, body) = s
        .patch(
            &id,
            json!({"points": {"clue": 120}, "settings": {"hint_unlock_after": 3}}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "lobby: {body}");
    assert_eq!(body["settings"]["points"]["clue"], 120);
    assert_eq!(body["settings"]["points"]["debrief"], 150, "the rest kept");
    assert_eq!(body["settings"]["hint_unlock_after"], 3);
    let (status, _) = s
        .patch(&id, json!({"settings": {"team_mode": "assigned"}}))
        .await;
    assert_eq!(status, StatusCode::OK, "team mode in the lobby");

    s.go(&id, "running").await;
    let before = s.server().events.get(&id).unwrap();
    for frozen in [
        json!({"settings": {"team_mode": "self_select"}}),
        json!({"settings": {"hint_unlock_after": 0}}),
        json!({"points": {"clue": 1}}),
        json!({"title": "Renamed", "points": {"clue": 1}}),
    ] {
        let (status, body) = s.patch(&id, frozen.clone()).await;
        assert_eq!(status, StatusCode::CONFLICT, "{frozen}: {body}");
    }
    assert_eq!(
        s.server().events.get(&id).unwrap(),
        before,
        "nothing changed"
    );
    // The title can still change.
    let (status, body) = s.patch(&id, json!({"title": "Renamed"})).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["title"], "Renamed");
    let (status, _) = s.patch(&id, json!({})).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "nothing to change");
}

#[tokio::test]
async fn facilitator_actions_logged() {
    let s = Server::fixture();
    let id = s.event("Audit", 1).await;
    let (_, t) = s
        .send(
            Method::POST,
            &format!("/api/facilitator/events/{id}/teams"),
            None,
        )
        .await;
    let team = t["id"].as_str().unwrap();
    s.send(
        Method::PATCH,
        &format!("/api/facilitator/events/{id}/teams/{team}"),
        Some(json!({"name": "Owls"})),
    )
    .await;
    s.patch(&id, json!({"title": "Audited", "points": {"clue": 90}}))
        .await;
    s.go(&id, "lobby").await;
    // A refusal is not a write, and logs nothing.
    let (status, _) = s.go(&id, "revealed").await;
    assert_eq!(status, StatusCode::CONFLICT);

    // Each names what it touched (review M3).
    let lines = s.lines();
    let want = [
        ("create", "module \"events\" tables 1"),
        ("add_table", "table \"Table 2\""),
        ("rename_table", "table \"Table 2\" to \"Owls\""),
        ("update", "title settings"),
        ("transition_lobby", "from draft to lobby"),
    ];
    assert_eq!(lines.len(), want.len(), "{lines:?}");
    for (line, (action, detail)) in lines.iter().zip(want) {
        assert_eq!(
            *line,
            format!("facilitator: action {action} event {id} actor fay {detail}"),
        );
    }

    // And every write is in the event's log, with Fay as the actor.
    let log = s.server().events.log(&id).unwrap();
    let kinds: Vec<LogKind> = log.iter().map(|r| r.kind).collect();
    assert_eq!(
        kinds,
        [
            LogKind::EventCreated,
            LogKind::TeamAdded,
            LogKind::TeamAdded,
            LogKind::TeamRenamed,
            LogKind::TitleChanged,
            LogKind::SettingsChanged,
            LogKind::Transition,
        ]
    );
    assert!(log.iter().all(|r| r.actor_user_id == s.fay.id), "{log:?}");
}

/// A PATCH that changes nothing writes nothing: no log row, no version
/// bump, no audit line (M4).
#[tokio::test]
async fn a_no_op_patch_writes_nothing() {
    let s = Server::fixture();
    let id = s.event("Same", 1).await;
    let before = s.server().events.get(&id).unwrap();
    let log = s.server().events.log(&id).unwrap().len();
    let lines = s.lines().len();
    for same in [
        json!({"settings": {}}),
        json!({"points": {}}),
        json!({"title": "Same"}),
        json!({"settings": {"team_mode": "assigned"}, "points": {"clue": 100}}),
    ] {
        let (status, body) = s.patch(&id, same.clone()).await;
        assert_eq!(status, StatusCode::OK, "{same}: {body}");
        assert_eq!(body["version"], before.version, "{same}");
    }
    assert_eq!(s.server().events.get(&id).unwrap(), before);
    assert_eq!(s.server().events.log(&id).unwrap().len(), log);
    assert_eq!(s.lines().len(), lines, "no audit line");
}

/// A stored row this version can't read (a newer binary's team mode, a
/// number too wide) is listed as unreadable; the other events list as
/// usual, and only that event's detail and actions are refused (I1).
#[tokio::test]
async fn an_unreadable_event_does_not_break_the_list() {
    let s = Server::fixture();
    let good = s.event("Good", 1).await;
    let newer = s.event("Newer", 1).await;
    let wide = s.event("Wide", 1).await;
    let raw = rusqlite::Connection::open(s.state.data_dir.join("progress.db")).unwrap();
    for (id, key, value) in [
        (&newer, "team_mode", json!("random")),
        (&wide, "hint_unlock_after", json!(70000)),
    ] {
        let mut v = serde_json::to_value(s.server().events.get(id).unwrap().settings).unwrap();
        v[key] = value;
        raw.execute(
            "UPDATE em_events SET settings_json = ?2 WHERE id = ?1",
            rusqlite::params![id, v.to_string()],
        )
        .unwrap();
    }

    let (status, list) = s.send(Method::GET, "/api/facilitator/events", None).await;
    assert_eq!(status, StatusCode::OK, "{list}");
    let list = list.as_array().unwrap();
    assert_eq!(list.len(), 3);
    let entry = |id: &str| list.iter().find(|e| e["id"] == id).unwrap().clone();
    assert_eq!(entry(&good)["state"], "draft");
    assert_eq!(entry(&good)["unreadable"], Value::Null);
    for (id, title) in [(&newer, "Newer"), (&wide, "Wide")] {
        let e = entry(id);
        assert_eq!(e["unreadable"], true, "{e}");
        assert_eq!(e["title"], title);
        assert_eq!(e["state"], Value::Null);
        assert!(
            e["reason"]
                .as_str()
                .unwrap()
                .contains("saved by a newer version"),
            "{e}"
        );
    }

    let (status, body) = s
        .send(
            Method::GET,
            &format!("/api/facilitator/events/{newer}"),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(
        body["error"]
            .as_str()
            .unwrap()
            .contains("saved by a newer version"),
        "{body}"
    );
    let (status, _) = s.go(&newer, "lobby").await;
    assert_eq!(status, StatusCode::CONFLICT, "its actions are refused too");
    let (status, _) = s.go(&good, "lobby").await;
    assert_eq!(status, StatusCode::OK, "the others still work");
}

// ------------------------------------------- bonus mode (Task 5b, Alex)

#[tokio::test]
async fn bonus_mode_default_is_first() {
    let s = Server::fixture();
    let id = s.event("Default", 1).await;
    let (status, body) = s
        .send(Method::GET, &format!("/api/facilitator/events/{id}"), None)
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["settings"]["bonus_mode"], "first", "{body}");
    assert_eq!(EventSettings::default().bonus_mode, BonusMode::First);
    // A row stored before the setting existed reads as `first`.
    let mut v = serde_json::to_value(EventSettings::default()).unwrap();
    v.as_object_mut().unwrap().remove("bonus_mode");
    let read = EventSettings::from_stored(&v.to_string()).unwrap();
    assert_eq!(read.bonus_mode, BonusMode::First);

    // Created as `fastest`, it says so.
    let (status, body) = s
        .send(
            Method::POST,
            "/api/facilitator/events",
            Some(json!({"title": "Fast", "module_id": "events", "tables": 1,
                        "settings": {"bonus_mode": "fastest"}})),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(body["settings"]["bonus_mode"], "fastest");
    // Only the two values are settings.
    for bad in [json!("slowest"), json!(1), json!(null), json!("First")] {
        let (status, body) = s
            .send(
                Method::POST,
                "/api/facilitator/events",
                Some(json!({"title": "Bad", "module_id": "events", "tables": 1,
                            "settings": {"bonus_mode": bad}})),
            )
            .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{bad}: {body}");
    }
}

#[tokio::test]
async fn bonus_mode_change_refused_after_lobby() {
    let s = Server::fixture();
    let id = s.event("Modes", 1).await;
    let mode = |s: &Server| s.server().events.get(&id).unwrap().settings.bonus_mode;
    let (status, body) = s
        .patch(&id, json!({"settings": {"bonus_mode": "fastest"}}))
        .await;
    assert_eq!(status, StatusCode::OK, "draft: {body}");
    assert_eq!(body["settings"]["bonus_mode"], "fastest");
    let (status, body) = s
        .patch(&id, json!({"settings": {"bonus_mode": "slowest"}}))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(mode(&s), BonusMode::Fastest);

    s.go(&id, "lobby").await;
    let (status, body) = s
        .patch(&id, json!({"settings": {"bonus_mode": "first"}}))
        .await;
    assert_eq!(status, StatusCode::OK, "lobby: {body}");
    assert_eq!(mode(&s), BonusMode::First);

    for to in ["running", "paused", "revealed", "closed"] {
        let (status, body) = s.go(&id, to).await;
        assert_eq!(status, StatusCode::OK, "{to}: {body}");
        let (status, body) = s
            .patch(&id, json!({"settings": {"bonus_mode": "fastest"}}))
            .await;
        assert_eq!(status, StatusCode::CONFLICT, "{to}: {body}");
        assert_eq!(mode(&s), BonusMode::First, "{to}");
    }

    // A stored value this binary doesn't know shows as unreadable.
    let other = s.event("Newer mode", 1).await;
    let raw = rusqlite::Connection::open(s.state.data_dir.join("progress.db")).unwrap();
    let mut v = serde_json::to_value(s.server().events.get(&other).unwrap().settings).unwrap();
    v["bonus_mode"] = json!("slowest");
    raw.execute(
        "UPDATE em_events SET settings_json = ?2 WHERE id = ?1",
        rusqlite::params![other, v.to_string()],
    )
    .unwrap();
    let (status, list) = s.send(Method::GET, "/api/facilitator/events", None).await;
    assert_eq!(status, StatusCode::OK, "{list}");
    let entry = list
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["id"] == other.as_str())
        .unwrap()
        .clone();
    assert_eq!(entry["unreadable"], true, "{entry}");
    let (status, _) = s
        .send(
            Method::GET,
            &format!("/api/facilitator/events/{other}"),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT);
}

// ------------------------------------------------- the leaderboard (Task 5)

#[path = "support/events.rs"]
mod events;

/// The leaderboard routes (Plan 2d Task 5) on the event fixture: play
/// `01-warm-up` (clues `first`, `second`, the accusation `finale`),
/// gated `03-debrief`.
mod leaderboard {
    use axum::http::{Method, StatusCode};
    use serde_json::{json, Value};
    use trainer::accounts::{unix_seconds, Clock};
    use trainer::eventmode::LogKind;
    use trainer::progress::{Event, EventKind};

    use super::events::{Ev, Server};

    const LATER: &str = "The leaderboard opens at the reveal";

    /// A check one second after the last thing that happened, so the
    /// manual clock keeps solve times and transitions apart.
    async fn check(s: &Server, cookie: &str, key: &str, answer: &str) -> Value {
        s.clock.advance(std::time::Duration::from_secs(1));
        let (status, body) = s
            .send(
                cookie,
                Method::POST,
                &format!("/api/lessons/events/{key}/check"),
                Some(json!({ "answer": answer })),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{key}: {body}");
        body
    }

    async fn member_board(s: &Server, cookie: &str) -> (StatusCode, Value) {
        s.send(cookie, Method::GET, "/api/event/leaderboard", None)
            .await
    }

    async fn fac_board(s: &Server, ev: &Ev) -> Value {
        let (status, body) = s
            .fac(
                Method::GET,
                &format!("/api/facilitator/events/{}/leaderboard", ev.id),
                None,
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        body
    }

    async fn member_status(s: &Server, cookie: &str) -> Value {
        let (status, body) = s.send(cookie, Method::GET, "/api/event/status", None).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        body
    }

    fn total_of(board: &Value, team: &str) -> i64 {
        board["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["team_id"] == team)
            .unwrap_or_else(|| panic!("no row for {team}: {board}"))["total"]
            .as_i64()
            .unwrap()
    }

    fn team_ids(board: &Value) -> Vec<String> {
        let mut ids: Vec<String> = board["rows"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["team_id"].as_str().unwrap().to_string())
            .collect();
        ids.sort();
        ids
    }

    /// A progress event as the server records one, now, on the fixture.
    fn server_event(s: &Server, learner: &str, key: &str, kind: EventKind, detail: Value) -> Event {
        Event {
            event_id: uuid::Uuid::new_v4().to_string(),
            learner_id: learner.to_string(),
            device_id: s.state.device_id.clone(),
            module_id: "events".into(),
            module_version: "0.1.0".into(),
            lesson_id: format!("events/{key}"),
            kind,
            detail,
            at: unix_seconds(s.clock.now()),
        }
    }

    #[tokio::test]
    async fn member_leaderboard_hidden_until_reveal() {
        let s = Server::new();
        let ann = s.learner("ann");
        let bob = s.learner("bob");
        let (a, b) = (s.cookie(&ann), s.cookie(&bob));
        let ev = s.event("events", 2, json!({})).await;
        s.seat_at(&ev, &[&ann], 0).await;
        s.seat_at(&ev, &[&bob], 1).await;

        s.go(&ev, "lobby").await;
        assert_eq!(
            member_board(&s, &a).await,
            (StatusCode::FORBIDDEN, json!({"error": LATER}))
        );
        assert_eq!(
            fac_board(&s, &ev).await["rows"].as_array().unwrap().len(),
            2
        );

        s.go(&ev, "running").await;
        assert_eq!(check(&s, &a, "first", "one").await["passed"], true);
        assert_eq!(check(&s, &b, "first", "one").await["passed"], true);
        assert_eq!(check(&s, &a, "finale", "three").await["passed"], true);
        for state in ["running", "paused"] {
            if state == "paused" {
                s.go(&ev, "paused").await;
            }
            let (status, body) = member_board(&s, &a).await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{state}: {body}");
            assert_eq!(body["error"], LATER);
            assert!(body.get("rows").is_none());
            let st = status_body_without_score(&s, &a).await;
            assert_eq!(st["leaderboard_visible"], false, "{state}");
            // The facilitator always sees it.
            let board = fac_board(&s, &ev).await;
            assert_eq!(total_of(&board, &ev.teams[0]), 150 + 600);
            assert_eq!(total_of(&board, &ev.teams[1]), 130);
        }

        s.clock.advance(std::time::Duration::from_secs(1));
        s.go(&ev, "revealed").await;
        for state in ["revealed", "closed"] {
            if state == "closed" {
                s.go(&ev, "closed").await;
            }
            let (status, board) = member_board(&s, &a).await;
            assert_eq!(status, StatusCode::OK, "{state}: {board}");
            assert_eq!(board["event"]["id"], ev.id.as_str());
            assert_eq!(board["rows"][0]["team_id"], ev.teams[0].as_str());
            assert_eq!(board["rows"][0]["rank"], 1);
            assert_eq!(total_of(&board, &ev.teams[1]), 130);
            assert_eq!(
                board,
                fac_board(&s, &ev).await,
                "{state}: one board for all"
            );

            let st = member_status(&s, &a).await;
            assert_eq!(st["leaderboard_visible"], true, "{state}");
            assert_eq!(st["score"], 750, "{state}: {st}");
            assert_eq!(st["rank"], 1);
            let st = member_status(&s, &b).await;
            assert_eq!(
                (st["score"].clone(), st["rank"].clone()),
                (json!(130), json!(2))
            );
        }
    }

    /// The member's status before the reveal: no score or rank.
    async fn status_body_without_score(s: &Server, cookie: &str) -> Value {
        let st = member_status(s, cookie).await;
        assert!(st.get("score").is_none(), "{st}");
        assert!(st.get("rank").is_none(), "{st}");
        st
    }

    #[tokio::test]
    async fn member_cannot_see_another_events_leaderboard() {
        let s = Server::new();
        let ann = s.learner("ann");
        let bob = s.learner("bob");
        let carol = s.learner("carol");
        let (a, b) = (s.cookie(&ann), s.cookie(&bob));
        let mine = s.event("events", 1, json!({})).await;
        s.seat_at(&mine, &[&ann], 0).await;
        s.reach(&mine, "running").await;
        let other = s.event("events", 2, json!({})).await;
        s.seat_at(&other, &[&bob], 0).await;
        s.reach(&other, "running").await;
        check(&s, &b, "first", "one").await;
        s.go(&other, "revealed").await;

        // Bob's board is visible to Bob, and nothing of it reaches Ann.
        assert_eq!(member_board(&s, &b).await.0, StatusCode::OK);
        let leaks = |body: &Value| {
            let text = body.to_string();
            std::iter::once(&other.id)
                .chain(&other.teams)
                .any(|id| text.contains(id.as_str()))
        };
        for path in [
            "/api/event/leaderboard".to_string(),
            format!("/api/event/leaderboard?event={}", other.id),
        ] {
            let (status, body) = s.send(&a, Method::GET, &path, None).await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{path}: {body}");
            assert!(!leaks(&body), "{path}: {body}");
        }

        s.go(&mine, "revealed").await;
        for path in [
            "/api/event/leaderboard".to_string(),
            format!("/api/event/leaderboard?event={}", other.id),
        ] {
            let (status, body) = s.send(&a, Method::GET, &path, None).await;
            assert_eq!(status, StatusCode::OK, "{path}: {body}");
            assert_eq!(body["event"]["id"], mine.id.as_str());
            assert_eq!(team_ids(&body), mine.teams);
            assert!(!leaks(&body), "{path}: {body}");
        }

        // Someone in no event gets nothing.
        let (status, body) = member_board(&s, &s.cookie(&carol)).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
        assert!(!leaks(&body));
    }

    #[tokio::test]
    async fn team_events_read_by_exact_id() {
        let s = Server::new();
        let ann = s.learner("ann");
        let sam = s.learner("sam");
        let ev = s.event("events", 1, json!({})).await;
        s.seat_at(&ev, &[&ann], 0).await;
        s.reach(&ev, "running").await;
        s.clock.advance(std::time::Duration::from_secs(5));
        let team = ev.team_learner(0);

        // Sam's own passes, as the server would record them, and links
        // naming the table's id both ways, written straight to the store.
        let passed =
            json!({"passed": true, "right": 1, "of": 1, "optional_met": 0, "blank": false});
        for key in ["first", "second", "finale"] {
            let e = server_event(&s, &sam.id, key, EventKind::Attempt, passed.clone());
            assert!(s.state.store.append(&e).unwrap());
        }
        for (local, server) in [(&team, &sam.id), (&sam.id, &team)] {
            let link = server_event(
                &s,
                &team,
                "",
                EventKind::LearnerLinked,
                json!({"local_id": local, "server_id": server}),
            );
            assert!(s.state.store.append(&link).unwrap());
        }
        assert_eq!(total_of(&fac_board(&s, &ev).await, &ev.teams[0]), 0);

        // The same pass under the table's own id does count.
        let e = server_event(&s, &team, "first", EventKind::Attempt, passed);
        s.state.store.append(&e).unwrap();
        assert_eq!(total_of(&fac_board(&s, &ev).await, &ev.teams[0]), 150);
    }

    #[tokio::test]
    async fn board_shows_counts_never_accusation_failures() {
        let s = Server::new();
        let ann = s.learner("ann");
        let a = s.cookie(&ann);
        let ev = s.event("events", 1, json!({})).await;
        s.seat_at(&ev, &[&ann], 0).await;
        s.reach(&ev, "running").await;
        let wrong = check(&s, &a, "finale", "not it").await;
        assert_eq!(wrong["passed"], false);
        let stored = s.events_by_id(&ev.team_learner(0));
        assert!(
            stored.iter().any(|e| e.detail.get("failures").is_some()),
            "the stored attempt has its failures"
        );
        s.clock.advance(std::time::Duration::from_secs(1));
        s.go(&ev, "revealed").await;
        for body in [
            member_board(&s, &a).await.1,
            member_status(&s, &a).await,
            fac_board(&s, &ev).await,
        ] {
            assert!(!body.to_string().contains("failures"), "{body}");
        }
        let board = member_board(&s, &a).await.1;
        assert_eq!(board["rows"][0]["wrong_answers"], 1);
        assert_eq!(board["rows"][0]["total"], 0);
    }

    #[tokio::test]
    async fn rows_this_version_cannot_read_are_skipped_and_logged_once() {
        let s = Server::new();
        let ann = s.learner("ann");
        let a = s.cookie(&ann);
        let ev = s.event("events", 1, json!({})).await;
        s.seat_at(&ev, &[&ann], 0).await;
        s.reach(&ev, "running").await;
        check(&s, &a, "first", "one").await;

        let team = ev.team_learner(0);
        let raw = rusqlite::Connection::open(s.state.data_dir.join("progress.db")).unwrap();
        for data in [r#"{"points": "lots"}"#, "not json"] {
            raw.execute(
                "INSERT INTO em_log (event_id, at, actor_user_id, kind, team_id, user_id, data_json) \
                 VALUES (?1, 0, 'fay', 'award', ?2, NULL, ?3)",
                rusqlite::params![ev.id, ev.teams[0], data],
            )
            .unwrap();
        }
        for (id, kind, detail) in [
            ("future", "a_future_kind", "{}"),
            ("garbled", "attempt", "not json"),
        ] {
            raw.execute(
                "INSERT INTO events (event_id, learner_id, device_id, module_id, module_version, \
                 lesson_id, kind, detail, at, seq) VALUES (?1, ?2, ?3, 'events', '0.1.0', \
                 'events/second', ?4, ?5, 0, (SELECT COALESCE(MAX(seq), 0) + 1 FROM events))",
                rusqlite::params![id, team, s.state.device_id, kind, detail],
            )
            .unwrap();
        }

        for _ in 0..2 {
            assert_eq!(total_of(&fac_board(&s, &ev).await, &ev.teams[0]), 150);
        }
        let skip_lines = || -> Vec<String> {
            s.log
                .lock()
                .unwrap()
                .iter()
                .filter(|l| l.starts_with("leaderboard:"))
                .cloned()
                .collect()
        };
        let line = |n: usize| {
            format!(
                "leaderboard: event {} skipped {n} rows this version can't read",
                ev.id
            )
        };
        assert_eq!(skip_lines(), vec![line(4)]);

        // The hint path reads per row too: the table still checks, and
        // its wrong answers still open the hint.
        for _ in 0..2 {
            assert_eq!(check(&s, &a, "second", "nope").await["passed"], false);
        }
        let (status, body) = s
            .send(&a, Method::POST, "/api/lessons/events/second/hint", None)
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(check(&s, &a, "second", "two").await["passed"], true);

        // A new corrupt row is logged again; an unchanged count isn't.
        raw.execute(
            "INSERT INTO em_log (event_id, at, actor_user_id, kind, team_id, user_id, data_json) \
             VALUES (?1, 0, 'fay', 'void', ?2, NULL, '{}')",
            rusqlite::params![ev.id, ev.teams[0]],
        )
        .unwrap();
        for _ in 0..2 {
            assert_eq!(total_of(&fac_board(&s, &ev).await, &ev.teams[0]), 300);
        }
        assert_eq!(skip_lines(), vec![line(4), line(5)]);
    }

    /// The fixture module again, as another version.
    fn redeploy(s: &Server, version: &str) {
        let mut events = super::events::module("tests/fixtures_events/events");
        events.version = version.to_string();
        let case = super::events::module("modules/case-0");
        s.state.modules.swap(vec![case, events], Vec::new());
    }

    #[tokio::test]
    async fn final_board_survives_a_redeploy_after_close() {
        let s = Server::new();
        let ann = s.learner("ann");
        let bob = s.learner("bob");
        let (a, b) = (s.cookie(&ann), s.cookie(&bob));
        let ev = s.event("events", 2, json!({})).await;
        s.seat_at(&ev, &[&ann], 0).await;
        s.seat_at(&ev, &[&bob], 1).await;
        s.reach(&ev, "running").await;
        check(&s, &a, "first", "one").await;
        check(&s, &b, "first", "one").await;
        s.clock.advance(std::time::Duration::from_secs(1));
        s.go(&ev, "revealed").await;
        let at_reveal = fac_board(&s, &ev).await;
        s.go(&ev, "closed").await;
        let at_close = fac_board(&s, &ev).await;
        assert_eq!(at_close["rows"], at_reveal["rows"]);

        redeploy(&s, "0.2.0");
        // Even a pass that would now count changes nothing.
        let late = server_event(
            &s,
            &ev.team_learner(1),
            "second",
            EventKind::Attempt,
            json!({"passed": true}),
        );
        s.state.store.append(&late).unwrap();
        assert_eq!(fac_board(&s, &ev).await, at_close);
        let (status, board) = member_board(&s, &a).await;
        assert_eq!(status, StatusCode::OK, "{board}");
        assert_eq!(board, at_close);
        let st = member_status(&s, &a).await;
        assert_eq!(
            (st["score"].clone(), st["rank"].clone()),
            (json!(150), json!(1)),
            "{st}"
        );
        let st = member_status(&s, &b).await;
        assert_eq!(
            (st["score"].clone(), st["rank"].clone()),
            (json!(130), json!(2)),
            "{st}"
        );
    }

    /// Kills the "no freeze at close" mutant: the close keeps the board
    /// (under its bonus mode) before anything reads it, so a redeploy
    /// straight after can't lose it.
    #[tokio::test]
    async fn bonus_mode_in_frozen_board() {
        let s = Server::new();
        let ann = s.learner("ann");
        let bob = s.learner("bob");
        let (a, b) = (s.cookie(&ann), s.cookie(&bob));
        let ev = s.event("events", 2, json!({"bonus_mode": "fastest"})).await;
        s.seat_at(&ev, &[&ann], 0).await;
        s.seat_at(&ev, &[&bob], 1).await;
        s.reach(&ev, "running").await;
        // Ann is first to both clues; Bob is faster on `second` (2 s
        // against Ann's 102 s).
        check(&s, &a, "first", "one").await;
        s.clock.advance(std::time::Duration::from_secs(100));
        check(&s, &b, "first", "one").await;
        check(&s, &a, "second", "two").await;
        check(&s, &b, "second", "two").await;
        s.clock.advance(std::time::Duration::from_secs(1));
        s.go(&ev, "revealed").await;
        s.go(&ev, "closed").await;
        redeploy(&s, "0.2.0");

        let board = fac_board(&s, &ev).await;
        assert_eq!(board["bonus_mode"], "fastest", "{board}");
        let bonus = |team: &str, key: &str| -> Option<i64> {
            board["rows"]
                .as_array()
                .unwrap()
                .iter()
                .find(|r| r["team_id"] == team)
                .unwrap()["breakdown"]
                .as_array()
                .unwrap()
                .iter()
                .find(|i| i["item"] == "clue_bonus" && i["lesson"] == key)
                .and_then(|i| i["points"].as_i64())
        };
        assert_eq!(bonus(&ev.teams[0], "first"), Some(50));
        assert_eq!(bonus(&ev.teams[1], "first"), Some(30));
        assert_eq!(bonus(&ev.teams[1], "second"), Some(50), "{board}");
        assert_eq!(bonus(&ev.teams[0], "second"), Some(30));
        let (status, member) = member_board(&s, &a).await;
        assert_eq!(status, StatusCode::OK, "{member}");
        assert_eq!(member, board);
    }

    #[tokio::test]
    async fn the_board_says_its_bonus_mode() {
        let s = Server::new();
        let ann = s.learner("ann");
        let ev = s.event("events", 1, json!({})).await;
        s.seat_at(&ev, &[&ann], 0).await;
        s.reach(&ev, "running").await;
        assert_eq!(fac_board(&s, &ev).await["bonus_mode"], "first");
    }

    #[tokio::test]
    async fn a_closed_event_without_a_final_board_keeps_one_when_it_can() {
        let s = Server::new();
        let ann = s.learner("ann");
        let kept = s.event("events", 1, json!({})).await;
        s.seat_at(&kept, &[&ann], 0).await;
        s.reach(&kept, "revealed").await;
        // Closed in the store directly: no final board was kept.
        let fay = s.fay.id.clone();
        s.server().events.close(&kept.id, &fay).unwrap();
        assert!(s.server().events.final_board(&kept.id).unwrap().is_none());
        let first = fac_board(&s, &kept).await;
        assert!(s.server().events.final_board(&kept.id).unwrap().is_some());
        redeploy(&s, "0.2.0");
        assert_eq!(fac_board(&s, &kept).await, first);

        // One closed with the module already replaced can't be scored:
        // the board says so, and the member's status still answers.
        redeploy(&s, "0.1.0");
        let carl = s.learner("carl");
        let c = s.cookie(&carl);
        let lost = s.event("events", 1, json!({})).await;
        s.seat_at(&lost, &[&carl], 0).await;
        s.reach(&lost, "revealed").await;
        redeploy(&s, "0.3.0");
        s.server().events.close(&lost.id, &fay).unwrap();
        let (status, body) = s
            .fac(
                Method::GET,
                &format!("/api/facilitator/events/{}/leaderboard", lost.id),
                None,
            )
            .await;
        assert_eq!(status, StatusCode::CONFLICT, "{body}");
        let st = member_status(&s, &c).await;
        assert_eq!(st["event"]["state"], "closed", "{st}");
        assert!(st.get("score").is_none(), "{st}");
        assert!(st["score_unavailable"].is_string(), "{st}");
    }

    #[tokio::test]
    async fn a_redeploy_during_a_live_event_refuses_members_acting() {
        let s = Server::new();
        let ann = s.learner("ann");
        let a = s.cookie(&ann);
        let ev = s.event("events", 1, json!({})).await;
        s.seat_at(&ev, &[&ann], 0).await;
        s.reach(&ev, "running").await;
        redeploy(&s, "0.2.0");
        let before = s.events_by_id(&ev.team_learner(0)).len();
        let (status, body) = s
            .send(
                &a,
                Method::POST,
                "/api/lessons/events/first/check",
                Some(json!({"answer": "one"})),
            )
            .await;
        assert_eq!(status, StatusCode::CONFLICT, "{body}");
        assert_eq!(
            body["error"],
            "This event's course changed on the server. Ask your facilitator."
        );
        let (status, _) = s
            .send(
                &a,
                Method::PUT,
                "/api/lessons/events/first/answers",
                Some(json!({"answers": ["one"]})),
            )
            .await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(s.events_by_id(&ev.team_learner(0)).len(), before);
        // Reading still works; the board says why it can't be scored.
        let (status, body) = s
            .send(&a, Method::GET, "/api/lessons/events/first", None)
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let (status, body) = s
            .fac(
                Method::GET,
                &format!("/api/facilitator/events/{}/leaderboard", ev.id),
                None,
            )
            .await;
        assert_eq!(status, StatusCode::CONFLICT, "{body}");

        // Back on the event's version, the table plays again.
        redeploy(&s, "0.1.0");
        assert_eq!(check(&s, &a, "first", "one").await["passed"], true);
    }

    /// The fixture module as another version whose warm-up chapter has a
    /// new folder name, so an event playing `01-warm-up` no longer fits it.
    fn redeploy_without_warm_up(s: &Server, version: &str) {
        let mut events = super::events::module("tests/fixtures_events/events");
        events.version = version.to_string();
        let ch = &mut events.chapters[0];
        assert_eq!(ch.dir, "01-warm-up");
        ch.dir = "01-renamed".to_string();
        for l in &mut ch.lessons {
            l.chapter_dir = "01-renamed".to_string();
        }
        let case = super::events::module("modules/case-0");
        s.state.modules.swap(vec![case, events], Vec::new());
    }

    async fn start(s: &Server, ev: &Ev, to: &str) -> (StatusCode, Value) {
        s.fac(
            Method::POST,
            &format!("/api/facilitator/events/{}/transition", ev.id),
            Some(json!({ "to": to })),
        )
        .await
    }

    /// Final review I1: a redeploy before Start is followed. In the lobby
    /// members still just wait; Start re-checks the settings against the
    /// course as loaded, takes its version (a log row and the audit line
    /// say so), and the table plays and scores.
    #[tokio::test]
    async fn a_redeploy_before_start_is_followed() {
        let s = Server::new();
        let ann = s.learner("ann");
        let a = s.cookie(&ann);
        let ev = s.event("events", 1, json!({})).await;
        s.seat_at(&ev, &[&ann], 0).await;
        s.go(&ev, "lobby").await;
        assert_eq!(
            s.server().events.get(&ev.id).unwrap().module_version,
            "0.1.0"
        );
        redeploy(&s, "0.2.0");

        // The lobby's rule, not the version's 409.
        let (status, body) = s
            .send(
                &a,
                Method::POST,
                "/api/lessons/events/first/check",
                Some(json!({"answer": "one"})),
            )
            .await;
        assert_eq!(status, StatusCode::LOCKED, "{body}");

        s.go(&ev, "running").await;
        let event = s.server().events.get(&ev.id).unwrap();
        assert_eq!(event.module_version, "0.2.0");
        let log = s.server().events.log(&ev.id).unwrap();
        let moved = log
            .iter()
            .find(|r| r.kind == LogKind::SettingsChanged)
            .expect("a log row for the new version");
        assert_eq!(
            moved.data,
            json!({"module_version": {"from": "0.1.0", "to": "0.2.0"}})
        );
        assert_eq!(moved.actor_user_id, s.fay.id);
        let want = format!(
            "facilitator: action transition_running event {} actor fay from lobby to running \
             module_version \"0.1.0\" to \"0.2.0\"",
            ev.id
        );
        assert!(s.log.lock().unwrap().contains(&want), "{want}");

        assert_eq!(check(&s, &a, "first", "one").await["passed"], true);
        assert!(total_of(&fac_board(&s, &ev).await, &ev.teams[0]) > 0);
    }

    /// A draft follows the course on the facilitator's own reads and
    /// edits too, so the console never shows a stale version.
    #[tokio::test]
    async fn a_draft_follows_the_course_on_read() {
        let s = Server::new();
        let ev = s.event("events", 1, json!({})).await;
        redeploy(&s, "0.2.0");
        let (status, body) = s
            .fac(
                Method::GET,
                &format!("/api/facilitator/events/{}", ev.id),
                None,
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["module_version"], "0.2.0", "{body}");
        assert!(body.get("course_changed").is_none(), "{body}");
        let want = format!(
            "facilitator: action follow_course event {} actor fay module_version \"0.1.0\" to \"0.2.0\"",
            ev.id
        );
        assert!(s.log.lock().unwrap().contains(&want), "{want}");

        // A settings edit validated against the new course takes it too.
        redeploy(&s, "0.3.0");
        let (status, body) = s
            .fac(
                Method::PATCH,
                &format!("/api/facilitator/events/{}", ev.id),
                Some(json!({"points": {"clue": 90}})),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["module_version"], "0.3.0", "{body}");
    }

    /// Final review I1: when the course no longer fits the event's
    /// settings, the lobby and Start are refused with a 409 naming what
    /// doesn't fit, and nothing is written. The console says so too.
    #[tokio::test]
    async fn start_refused_when_the_course_no_longer_fits() {
        let s = Server::new();
        let ann = s.learner("ann");
        let ev = s.event("events", 1, json!({})).await;
        s.seat_at(&ev, &[&ann], 0).await;
        redeploy_without_warm_up(&s, "0.2.0");

        let before = s.server().events.get(&ev.id).unwrap();
        let (status, body) = start(&s, &ev, "lobby").await;
        assert_eq!(status, StatusCode::CONFLICT, "{body}");
        let why = body["error"].as_str().unwrap().to_string();
        assert!(
            why.starts_with("The course changed on the server (version 0.1.0 to 0.2.0)"),
            "{why}"
        );
        assert!(why.contains("\"01-warm-up\""), "names the chapter: {why}");
        assert!(why.ends_with("Edit the event's settings."), "{why}");
        assert_eq!(
            s.server().events.get(&ev.id).unwrap(),
            before,
            "nothing written"
        );

        // The console's reads say the same, and write nothing.
        let (status, body) = s
            .fac(
                Method::GET,
                &format!("/api/facilitator/events/{}", ev.id),
                None,
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["course_changed"], why, "{body}");
        assert_eq!(body["module_version"], "0.1.0");
        let (status, body) = s
            .fac(
                Method::GET,
                &format!("/api/facilitator/events/{}/board", ev.id),
                None,
            )
            .await;
        assert_eq!(status, StatusCode::CONFLICT, "{body}");
        assert_eq!(body["error"], why);
        assert_eq!(s.server().events.get(&ev.id).unwrap(), before);

        // An event already in the lobby can't Start either.
        redeploy(&s, "0.1.0");
        s.go(&ev, "lobby").await;
        redeploy_without_warm_up(&s, "0.2.0");
        let (status, body) = start(&s, &ev, "running").await;
        assert_eq!(status, StatusCode::CONFLICT, "{body}");
        assert!(
            body["error"].as_str().unwrap().contains("\"01-warm-up\""),
            "{body}"
        );
        assert_eq!(
            s.server().events.get(&ev.id).unwrap().state,
            trainer::eventmode::EventState::Lobby
        );

        // Nor without the module loaded at all.
        s.state
            .modules
            .swap(vec![super::events::module("modules/case-0")], Vec::new());
        let (status, body) = start(&s, &ev, "running").await;
        assert_eq!(status, StatusCode::CONFLICT, "{body}");
        assert!(
            body["error"].as_str().unwrap().contains("isn't loaded"),
            "{body}"
        );
    }

    /// Final review I1: once running, a redeploy still refuses members,
    /// and Pause and Resume don't take the new version.
    #[tokio::test]
    async fn running_keeps_its_version_through_pause_and_resume() {
        let s = Server::new();
        let ann = s.learner("ann");
        let a = s.cookie(&ann);
        let ev = s.event("events", 1, json!({})).await;
        s.seat_at(&ev, &[&ann], 0).await;
        s.reach(&ev, "running").await;
        redeploy(&s, "0.2.0");
        s.go(&ev, "paused").await;
        s.go(&ev, "running").await;
        assert_eq!(
            s.server().events.get(&ev.id).unwrap().module_version,
            "0.1.0"
        );
        let (status, body) = s
            .send(
                &a,
                Method::POST,
                "/api/lessons/events/first/check",
                Some(json!({"answer": "one"})),
            )
            .await;
        assert_eq!(status, StatusCode::CONFLICT, "{body}");
        assert_eq!(
            body["error"],
            "This event's course changed on the server. Ask your facilitator."
        );
    }

    /// Final review M2: the list says when each live event closes itself;
    /// a revealed event left for a day is closed on the next read, with an
    /// audit line, its final board kept, and its members free.
    #[tokio::test]
    async fn a_forgotten_event_closes_itself_with_its_board() {
        let s = Server::new();
        let ann = s.learner("ann");
        let a = s.cookie(&ann);
        let ev = s.event("events", 1, json!({})).await;
        s.seat_at(&ev, &[&ann], 0).await;
        s.reach(&ev, "running").await;
        let started = unix_seconds(s.clock.now());
        check(&s, &a, "first", "one").await;
        s.go(&ev, "revealed").await;
        let revealed = unix_seconds(s.clock.now());
        let at_reveal = fac_board(&s, &ev).await;

        let (_, list) = s.fac(Method::GET, "/api/facilitator/events", None).await;
        let row = &list[0];
        assert_eq!(row["state"], "revealed", "{list}");
        assert_eq!(row["live_since"], started, "{list}");
        // A day after its last change, the reveal.
        assert_eq!(row["auto_close_at"], revealed + 24 * 3600, "{list}");

        s.clock.advance(std::time::Duration::from_secs(24 * 3600));
        let (_, list) = s.fac(Method::GET, "/api/facilitator/events", None).await;
        assert_eq!(list[0]["state"], "closed", "{list}");
        assert!(list[0]["live_since"].is_null(), "{list}");
        let want = format!(
            "event: action auto_close event {} from revealed last changed {revealed} \
             (no change for 24 h)",
            ev.id
        );
        assert!(s.log.lock().unwrap().contains(&want), "{want}");

        assert!(s.server().events.final_board(&ev.id).unwrap().is_none());
        let at_close = fac_board(&s, &ev).await;
        assert_eq!(at_close["rows"], at_reveal["rows"]);
        assert!(
            s.server().events.final_board(&ev.id).unwrap().is_some(),
            "kept"
        );
        assert_eq!(member_status(&s, &a).await["event"]["state"], "closed");

        // Ann is herself again, free for another event.
        let next = s.event("events", 1, json!({})).await;
        s.seat_at(&next, &[&ann], 0).await;
        s.go(&next, "lobby").await;
    }

    #[tokio::test]
    async fn members_of_an_aborted_event_see_it_ended_and_no_board() {
        let s = Server::new();
        let ann = s.learner("ann");
        let a = s.cookie(&ann);
        let ev = s.event("events", 1, json!({})).await;
        s.seat_at(&ev, &[&ann], 0).await;
        s.reach(&ev, "running").await;
        check(&s, &a, "first", "one").await;
        s.clock.advance(std::time::Duration::from_secs(1));
        s.go(&ev, "closed").await;
        let st = member_status(&s, &a).await;
        assert_eq!(st["event"]["state"], "closed", "{st}");
        assert_eq!(st["notice"], "This event ended.");
        assert_eq!(st["leaderboard_visible"], false);
        assert!(st.get("score").is_none(), "{st}");
        let (status, body) = member_board(&s, &a).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
        assert_eq!(body, json!({"error": "This event ended."}));
        // The facilitator still has the board, its play window shut at
        // the abort.
        assert_eq!(total_of(&fac_board(&s, &ev).await, &ev.teams[0]), 150);
    }

    // ------------------------------------------------- prizes (Task 6)

    async fn award(
        s: &Server,
        ev: &Ev,
        team: usize,
        points: i64,
        label: &str,
    ) -> (StatusCode, Value) {
        s.fac(
            Method::POST,
            &format!("/api/facilitator/events/{}/awards", ev.id),
            Some(json!({"team": ev.teams[team], "points": points, "label": label})),
        )
        .await
    }

    async fn award_ok(s: &Server, ev: &Ev, team: usize, points: i64, label: &str) -> i64 {
        let (status, body) = award(s, ev, team, points, label).await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        body["award"].as_i64().unwrap()
    }

    async fn void(s: &Server, event: &str, award: &str) -> (StatusCode, Value) {
        s.fac(
            Method::POST,
            &format!("/api/facilitator/events/{event}/awards/{award}/void"),
            None,
        )
        .await
    }

    /// The award rows in a table's breakdown, as `(label, points, seq)`.
    fn awards_in(board: &Value, team: &str) -> Vec<(String, i64, i64)> {
        board["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["team_id"] == team)
            .unwrap()["breakdown"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|i| i["item"] == "award")
            .map(|i| {
                (
                    i["label"].as_str().unwrap().to_string(),
                    i["points"].as_i64().unwrap(),
                    i["award"].as_i64().unwrap(),
                )
            })
            .collect()
    }

    /// Task 6 review M1: a void cancels only its own table's award. The
    /// void route names no table (it takes the award's), so a void naming
    /// another table can only be a row written outside it: that row,
    /// which reads, must leave the award standing.
    #[tokio::test]
    async fn a_void_through_the_routes_cancels_only_its_own_teams_award() {
        let s = Server::new();
        let ev = s.event("events", 2, json!({})).await;
        s.reach(&ev, "running").await;
        let a = award_ok(&s, &ev, 0, 70, "Kept").await;
        let b = award_ok(&s, &ev, 1, 40, "Gone").await;

        // A void row naming A's award but table B.
        let raw = rusqlite::Connection::open(s.state.data_dir.join("progress.db")).unwrap();
        raw.execute(
            "INSERT INTO em_log (event_id, at, actor_user_id, kind, team_id, user_id, data_json) \
             VALUES (?1, 0, 'fay', 'void', ?2, NULL, ?3)",
            rusqlite::params![ev.id, ev.teams[1], json!({"award": a}).to_string()],
        )
        .unwrap();
        let board = fac_board(&s, &ev).await;
        assert_eq!(total_of(&board, &ev.teams[0]), 70, "{board}");
        assert_eq!(awards_in(&board, &ev.teams[0]), [("Kept".into(), 70, a)]);
        assert_eq!(total_of(&board, &ev.teams[1]), 40);

        // The route voids B's own award, under B, and nothing of A's.
        let (status, body) = void(&s, &ev.id, &b.to_string()).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let log = s.server().events.readable_log(&ev.id).unwrap();
        let row = log
            .iter()
            .find(|r| r.seq == body["void"].as_i64().unwrap())
            .unwrap();
        assert_eq!(row.team_id.as_deref(), Some(ev.teams[1].as_str()));
        let board = fac_board(&s, &ev).await;
        assert_eq!(total_of(&board, &ev.teams[0]), 70, "{board}");
        assert_eq!(total_of(&board, &ev.teams[1]), 0);
        // A's award, with B's stray void beside it, still voids once
        // through the route.
        let (status, body) = void(&s, &ev.id, &a.to_string()).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(total_of(&fac_board(&s, &ev).await, &ev.teams[0]), 0);
    }

    #[tokio::test]
    async fn award_and_void_change_total() {
        let s = Server::new();
        let ann = s.learner("ann");
        let a = s.cookie(&ann);
        let ev = s.event("events", 2, json!({})).await;
        s.seat_at(&ev, &[&ann], 0).await;
        s.reach(&ev, "running").await;
        check(&s, &a, "first", "one").await;
        let base = total_of(&fac_board(&s, &ev).await, &ev.teams[0]);
        let other = total_of(&fac_board(&s, &ev).await, &ev.teams[1]);

        let best = award_ok(&s, &ev, 0, 75, "Best explanation").await;
        assert_eq!(total_of(&fac_board(&s, &ev).await, &ev.teams[0]), base + 75);
        // A penalty, in a paused event.
        s.go(&ev, "paused").await;
        let noise = award_ok(&s, &ev, 0, -20, "Noise").await;
        assert_ne!(best, noise);
        let board = fac_board(&s, &ev).await;
        assert_eq!(total_of(&board, &ev.teams[0]), base + 55);
        assert_eq!(
            awards_in(&board, &ev.teams[0]),
            [
                ("Best explanation".to_string(), 75, best),
                ("Noise".to_string(), -20, noise)
            ]
        );
        // Another table is untouched.
        assert_eq!(total_of(&board, &ev.teams[1]), other);

        // A void takes the award off the total and out of the breakdown;
        // the award stays in the log.
        let (status, body) = void(&s, &ev.id, &best.to_string()).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["award"], best);
        let board = fac_board(&s, &ev).await;
        assert_eq!(total_of(&board, &ev.teams[0]), base - 20);
        assert_eq!(
            awards_in(&board, &ev.teams[0]),
            [("Noise".to_string(), -20, noise)]
        );

        // And in a revealed event.
        s.clock.advance(std::time::Duration::from_secs(1));
        s.go(&ev, "revealed").await;
        award_ok(&s, &ev, 1, 1000, "Top table").await;
        award_ok(&s, &ev, 1, -1000, "Cap").await;
        assert_eq!(total_of(&fac_board(&s, &ev).await, &ev.teams[1]), other);
        let (status, _) = void(&s, &ev.id, &noise.to_string()).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(total_of(&fac_board(&s, &ev).await, &ev.teams[0]), base);

        // Every write is in the log with Fay as the actor, awards never
        // deleted, and one audit line each.
        let log = s.server().events.log(&ev.id).unwrap();
        let rows: Vec<_> = log
            .iter()
            .filter(|r| matches!(r.kind, LogKind::Award | LogKind::Void))
            .collect();
        let kinds: Vec<LogKind> = rows.iter().map(|r| r.kind).collect();
        assert_eq!(
            kinds,
            [
                LogKind::Award,
                LogKind::Award,
                LogKind::Void,
                LogKind::Award,
                LogKind::Award,
                LogKind::Void
            ]
        );
        assert!(rows.iter().all(|r| r.actor_user_id == s.fay.id));
        assert_eq!(rows[0].seq, best);
        assert_eq!(rows[2].data, json!({"award": best}));
        assert_eq!(rows[2].team_id.as_deref(), Some(ev.teams[0].as_str()));
        let lines: Vec<String> = s
            .log
            .lock()
            .unwrap()
            .iter()
            .filter(|l| l.contains("award"))
            .cloned()
            .collect();
        // Each names the table, the points and the award's `seq`, and a
        // void the award it cancels; never the label (review M3).
        let head = |a: &str| format!("facilitator: action {a} event {} actor fay", ev.id);
        let award_line = |t: usize, points: i64, seq: i64| {
            format!(
                "{} table \"Table {t}\" points {points} award {seq}",
                head("award")
            )
        };
        let void_line =
            |award: i64, void: i64| format!("{} award {award} void {void}", head("void_award"));
        let want = vec![
            award_line(1, 75, rows[0].seq),
            award_line(1, -20, rows[1].seq),
            void_line(rows[0].seq, rows[2].seq),
            award_line(2, 1000, rows[3].seq),
            award_line(2, -1000, rows[4].seq),
            void_line(rows[1].seq, rows[5].seq),
        ];
        assert_eq!(lines, want);
        for label in ["Best explanation", "Noise", "Top table", "Cap"] {
            assert!(!lines.iter().any(|l| l.contains(label)), "{label}");
        }
    }

    #[tokio::test]
    async fn award_label_is_escaped() {
        let s = Server::new();
        let ann = s.learner("ann");
        let a = s.cookie(&ann);
        let ev = s.event("events", 1, json!({})).await;
        s.seat_at(&ev, &[&ann], 0).await;
        s.reach(&ev, "running").await;
        let label = "<script>alert(1)</script>";
        award_ok(&s, &ev, 0, 5, label).await;
        // Plain text, returned as it was typed (JSON, never HTML) on both
        // boards; the page shows it with textContent.
        let fac = fac_board(&s, &ev).await;
        assert_eq!(awards_in(&fac, &ev.teams[0])[0].0, label);
        s.go(&ev, "revealed").await;
        let (status, member) = member_board(&s, &a).await;
        assert_eq!(status, StatusCode::OK, "{member}");
        assert_eq!(awards_in(&member, &ev.teams[0])[0].0, label);

        // Whitespace is trimmed; markup is not interpreted, but control
        // characters, an empty label and a long one are refused.
        let (status, body) = award(&s, &ev, 0, 1, "  padded  ").await;
        assert_eq!(status, StatusCode::CREATED);
        assert_eq!(body["label"], "padded");
        for bad in ["", "   ", "two\nlines", "bell\u{7}", &"x".repeat(61)] {
            let (status, body) = award(&s, &ev, 0, 1, bad).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{bad:?}: {body}");
        }
        let (status, _) = award(&s, &ev, 0, 1, &"é".repeat(60)).await;
        assert_eq!(status, StatusCode::CREATED);
        for points in [1001, -1001, i64::MAX] {
            let (status, body) = award(&s, &ev, 0, points, "x").await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{points}: {body}");
        }
        for points in [1000, -1000, 0] {
            let (status, body) = award(&s, &ev, 0, points, "edge").await;
            assert_eq!(status, StatusCode::CREATED, "{points}: {body}");
        }
    }

    #[tokio::test]
    async fn awards_refused_in_draft_lobby_and_closed() {
        let s = Server::new();
        let ev = s.event("events", 1, json!({})).await;
        let refused = |why: &str| format!("{why}: nothing may be written");
        let rows = |s: &Server| {
            s.server()
                .events
                .log(&ev.id)
                .unwrap()
                .iter()
                .filter(|r| matches!(r.kind, LogKind::Award | LogKind::Void))
                .count()
        };
        let (status, body) = award(&s, &ev, 0, 10, "Early").await;
        assert_eq!(status, StatusCode::CONFLICT, "draft: {body}");
        s.go(&ev, "lobby").await;
        let (status, body) = award(&s, &ev, 0, 10, "Early").await;
        assert_eq!(status, StatusCode::CONFLICT, "lobby: {body}");
        let (status, _) = void(&s, &ev.id, "1").await;
        assert_eq!(status, StatusCode::CONFLICT, "void in the lobby");
        assert_eq!(rows(&s), 0, "{}", refused("before the start"));

        s.go(&ev, "running").await;
        let kept = award_ok(&s, &ev, 0, 40, "Kept").await;
        s.go(&ev, "revealed").await;
        s.go(&ev, "closed").await;
        let before = fac_board(&s, &ev).await;
        let (status, body) = award(&s, &ev, 0, 10, "Late").await;
        assert_eq!(status, StatusCode::CONFLICT, "closed: {body}");
        let (status, body) = void(&s, &ev.id, &kept.to_string()).await;
        assert_eq!(status, StatusCode::CONFLICT, "closed void: {body}");
        assert_eq!(rows(&s), 1, "{}", refused("after the close"));
        // The frozen final board didn't move.
        assert_eq!(fac_board(&s, &ev).await, before);
        assert_eq!(total_of(&before, &ev.teams[0]), 40);
    }

    #[tokio::test]
    async fn awards_not_visible_to_members_before_reveal() {
        let s = Server::new();
        let ann = s.learner("ann");
        let a = s.cookie(&ann);
        let ev = s.event("events", 1, json!({})).await;
        s.seat_at(&ev, &[&ann], 0).await;
        s.reach(&ev, "running").await;
        // A label and points no random id or clock value can spell: the
        // label is checked as text, the points as a JSON number anywhere.
        const LABEL: &str = "PRIZE-MARKER-7f3c";
        const POINTS: i64 = 737;
        fn has_number(v: &Value, n: i64) -> bool {
            match v {
                Value::Number(x) => x.as_i64() == Some(n),
                Value::Array(a) => a.iter().any(|x| has_number(x, n)),
                Value::Object(o) => o.values().any(|x| has_number(x, n)),
                _ => false,
            }
        }
        award_ok(&s, &ev, 0, POINTS, LABEL).await;
        for state in ["running", "paused"] {
            if state == "paused" {
                s.go(&ev, "paused").await;
            }
            let st = status_body_without_score(&s, &a).await;
            let (status, board) = member_board(&s, &a).await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{state}: {board}");
            for body in [&st, &board] {
                let text = body.to_string();
                assert!(
                    !text.contains(LABEL) && !has_number(body, POINTS) && !text.contains("award"),
                    "{state}: {text}"
                );
            }
        }
        s.go(&ev, "revealed").await;
        let (status, board) = member_board(&s, &a).await;
        assert_eq!(status, StatusCode::OK, "{board}");
        assert_eq!(awards_in(&board, &ev.teams[0])[0].0, LABEL);
        assert_eq!(member_status(&s, &a).await["score"], POINTS);
    }

    #[tokio::test]
    async fn void_refuses_what_is_not_a_standing_award() {
        let s = Server::new();
        let ann = s.learner("ann");
        let ev = s.event("events", 2, json!({})).await;
        s.seat_at(&ev, &[&ann], 0).await;
        s.reach(&ev, "running").await;
        let other = s.event("events", 1, json!({})).await;
        s.reach(&other, "running").await;

        let mine = award_ok(&s, &ev, 0, 50, "Mine").await;
        let theirs = award_ok(&s, &other, 0, 90, "Theirs").await;

        // Another event's award: no such award here, and it stays.
        let (status, body) = void(&s, &ev.id, &theirs.to_string()).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
        assert_eq!(total_of(&fac_board(&s, &other).await, &other.teams[0]), 90);
        // Unknown and malformed sequence numbers; unknown event.
        for bad in ["999999", "0", "-1", "x", "1.5"] {
            let (status, body) = void(&s, &ev.id, bad).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{bad}: {body}");
        }
        let (status, _) = void(&s, "no-such-event", &mine.to_string()).await;
        assert_eq!(status, StatusCode::NOT_FOUND);

        // A row that isn't an award: the event's own creation row.
        let log = s.server().events.log(&ev.id).unwrap();
        let first = log.iter().find(|r| r.kind != LogKind::Award).unwrap();
        let (status, body) = void(&s, &ev.id, &first.seq.to_string()).await;
        assert_eq!(status, StatusCode::CONFLICT, "{body}");

        // Voiding twice, and voiding a void.
        let (status, body) = void(&s, &ev.id, &mine.to_string()).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let (status, body) = void(&s, &ev.id, &mine.to_string()).await;
        assert_eq!(status, StatusCode::CONFLICT, "{body}");
        let void_seq = body_void_seq(&s, &ev.id);
        let (status, body) = void(&s, &ev.id, &void_seq.to_string()).await;
        assert_eq!(status, StatusCode::CONFLICT, "{body}");
        assert_eq!(total_of(&fac_board(&s, &ev).await, &ev.teams[0]), 0);

        // An award for a table that isn't this event's, or unknown fields.
        let (status, body) = s
            .fac(
                Method::POST,
                &format!("/api/facilitator/events/{}/awards", ev.id),
                Some(json!({"team": other.teams[0], "points": 1, "label": "x"})),
            )
            .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
        let (status, _) = s
            .fac(
                Method::POST,
                &format!("/api/facilitator/events/{}/awards", ev.id),
                Some(json!({"team": ev.teams[0], "points": 1, "label": "x", "extra": 1})),
            )
            .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        let rows = s.server().events.log(&ev.id).unwrap();
        assert_eq!(
            rows.iter().filter(|r| r.kind == LogKind::Void).count(),
            1,
            "only the first void was written"
        );
    }

    fn body_void_seq(s: &Server, event: &str) -> i64 {
        s.server()
            .events
            .log(event)
            .unwrap()
            .iter()
            .find(|r| r.kind == LogKind::Void)
            .unwrap()
            .seq
    }
}

/// Roles are additive, so the picker offers every enabled account that has
/// a role (admins and facilitators too), for a real event as for a test one,
/// and never a disabled account.
#[tokio::test]
async fn picker_lists_every_enabled_account_with_a_role() {
    let s = Server::fixture();
    s.user("ada", &[UserRole::Admin]);
    s.user("lena", &[UserRole::Learner]);
    let off = s.user("olga", &[UserRole::Facilitator]);
    s.server().accounts.set_disabled(&off.id, true).unwrap();
    let real = s.event("Real", 1).await;
    for uri in [
        "/api/facilitator/users?q=".to_string(),
        format!("/api/facilitator/users?q=&event={real}"),
    ] {
        let (status, list) = s.send(Method::GET, &uri, None).await;
        assert_eq!(status, StatusCode::OK, "{list}");
        let mut names: Vec<&str> = list
            .as_array()
            .unwrap()
            .iter()
            .map(|u| u["username"].as_str().unwrap())
            .collect();
        names.sort();
        assert_eq!(names, ["ada", "fay", "lena"], "{uri}: {list}");
    }
}
