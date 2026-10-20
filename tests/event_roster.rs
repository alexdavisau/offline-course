//! The roster, seating and the team identity (Plan 2d Task 3): the
//! facilitator's roster routes, the member routes and event status, every
//! lesson route acting for the member's table, and `team:` ids refused by
//! pairing and sync (P1, P2, P10, P32, P33).
//!
//! The case modules are read in place, never changed. Answers come from
//! each lesson's shipped solution at test time, so no case text is written
//! here.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;
use trainer::accounts::{ManualClock, User, UserRole};
use trainer::module::{load_module, Module};
use trainer::progress::{Event, EventKind};
use trainer::server::{ServerConfig, ServerHooks};
use trainer::web::auth::SESSION_COOKIE;
use trainer::web::roles::LEARNER_MUTATIONS;
use trainer::web::{app, AppState, SharedModules};

const LAN: &str = "192.168.1.22:8747";
const LAN_ORIGIN: &str = "http://192.168.1.22:8747";
const SEAT_ME: &str = "Waiting for the facilitator to seat you";
const PICK_TABLE: &str = "Pick your table first";
const NOT_IN_EVENT: &str = "That isn't part of this event";
const TEAM_ID_REFUSED: &str = "team: ids belong to event tables, which only the server records";
const UNREADABLE: &str = "This event can't be opened on this server version. Ask your facilitator.";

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
        support::require_sqlite("the event roster sandbox tests");
        let scratch = tempfile::tempdir().unwrap();
        let mut cfg = SandboxConfig::new(support::runtime_dir(), scratch.path());
        cfg.dev_scratch = true;
        (Sandbox::new(cfg).unwrap(), scratch)
    })
    .0
    .clone()
}

fn repo(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(path)
}

fn module(path: &str) -> Module {
    load_module(&repo(path)).expect("module loads")
}

/// The shipped solution of a case-0 lesson, as the learner would type it.
fn solution(chapter_lesson: &str, file: &str) -> String {
    std::fs::read_to_string(repo(&format!(
        "modules/case-0/solutions/{chapter_lesson}/{file}"
    )))
    .unwrap()
    .trim()
    .to_string()
}

struct Server {
    app: Router,
    state: AppState,
    clock: Arc<ManualClock>,
    log: Arc<Mutex<Vec<String>>>,
    fay: User,
    fay_cookie: String,
    _data: tempfile::TempDir,
}

/// One event made through the facilitator's routes: its id and tables.
struct Ev {
    id: String,
    teams: Vec<String>,
}

impl Ev {
    fn team_learner(&self, i: usize) -> String {
        format!("team:{}", self.teams[i])
    }
}

impl Server {
    fn with(setup: impl FnOnce(&mut AppState)) -> Self {
        let data = tempfile::tempdir().unwrap();
        let config = ServerConfig {
            bind: "0.0.0.0:8747".parse().unwrap(),
            public_origins: vec![LAN_ORIGIN.parse().unwrap()],
            trusted_proxies: Vec::new(),
            cookie_secure: Default::default(),
            data_dir: data.path().to_path_buf(),
            modules_dir: data.path().join("modules"),
        };
        let clock = Arc::new(ManualClock::new(SystemTime::now()));
        let log = Arc::new(Mutex::new(Vec::new()));
        let sink = log.clone();
        let hooks = ServerHooks {
            clock: clock.clone(),
            log: Arc::new(move |line| sink.lock().unwrap().push(line)),
        };
        let modules = vec![
            module("modules/case-0"),
            module("tests/fixtures_events/events"),
        ];
        let shared = Arc::new(SharedModules::new(modules, Vec::new()));
        let mut state = AppState::server_with(shared, config, hooks).unwrap();
        setup(&mut state);
        let peer: std::net::SocketAddr = "192.168.1.50:50000".parse().unwrap();
        let app = app(state.clone()).layer(MockConnectInfo(peer));
        let mut s = Server {
            app,
            state,
            clock,
            log,
            fay: dummy(),
            fay_cookie: String::new(),
            _data: data,
        };
        s.fay = s.user_with("fay", &[UserRole::Facilitator]);
        s.fay_cookie = s.cookie(&s.fay);
        s
    }

    fn new() -> Self {
        Self::with(|_| {})
    }

    fn server(&self) -> &trainer::server::ServerState {
        self.state.server.as_deref().unwrap()
    }

    fn user_with(&self, username: &str, roles: &[UserRole]) -> User {
        self.server()
            .accounts
            .create_user(username, &format!("{username} display"), None, roles)
            .unwrap()
    }

    fn learner(&self, username: &str) -> User {
        self.user_with(username, &[UserRole::Learner])
    }

    fn cookie(&self, user: &User) -> String {
        let (secret, _) = self.server().sessions.create(&user.id).unwrap();
        format!("{SESSION_COOKIE}={secret}")
    }

    async fn send_as(
        &self,
        cookie: Option<&str>,
        method: Method,
        path: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        send(&self.app, cookie, method, path, body).await
    }

    async fn fac(&self, method: Method, path: &str, body: Option<Value>) -> (StatusCode, Value) {
        let cookie = self.fay_cookie.clone();
        self.send_as(Some(&cookie), method, path, body).await
    }

    /// A draft event on `module` with `tables` tables and `settings` laid
    /// over the defaults.
    async fn event(&self, module: &str, tables: usize, settings: Value) -> Ev {
        let (status, body) = self
            .fac(
                Method::POST,
                "/api/facilitator/events",
                Some(
                    json!({"title": format!("Event on {module}"), "module_id": module,
                            "tables": tables, "settings": settings}),
                ),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        Ev {
            id: body["id"].as_str().unwrap().to_string(),
            teams: body["teams"]
                .as_array()
                .unwrap()
                .iter()
                .map(|t| t["id"].as_str().unwrap().to_string())
                .collect(),
        }
    }

    async fn add(&self, ev: &Ev, body: Value) -> Value {
        let (status, body) = self
            .fac(
                Method::POST,
                &format!("/api/facilitator/events/{}/members", ev.id),
                Some(body),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        body
    }

    async fn seat(&self, ev: &Ev, user: &User, team: Value) -> (StatusCode, Value) {
        self.fac(
            Method::PATCH,
            &format!("/api/facilitator/events/{}/members/{}", ev.id, user.id),
            Some(json!({ "team": team })),
        )
        .await
    }

    async fn go(&self, ev: &Ev, to: &str) {
        let (status, body) = self
            .fac(
                Method::POST,
                &format!("/api/facilitator/events/{}/transition", ev.id),
                Some(json!({ "to": to })),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{to}: {body}");
    }

    /// A running case-0 event (play `02-without-sql`) with `members`
    /// seated at its first table.
    async fn running_case(&self, members: &[&User]) -> Ev {
        let ev = self.event("case-0", 2, json!({})).await;
        let ids: Vec<&str> = members.iter().map(|u| u.id.as_str()).collect();
        self.add(&ev, json!({"user_ids": ids, "team": ev.teams[0]}))
            .await;
        self.go(&ev, "lobby").await;
        self.go(&ev, "running").await;
        ev
    }

    fn events_of(&self, learner: &str) -> Vec<Event> {
        self.state.store.events_for(learner).unwrap()
    }

    fn file_of(&self, learner: &str, key: &str, name: &str) -> Option<String> {
        let set = self.state.modules.snapshot();
        let m = set.modules.iter().find(|m| m.id == "case-0").unwrap();
        let l = m.lesson(key).unwrap();
        self.server()
            .files
            .get(learner, "case-0", key, i64::from(l.revision), name)
            .unwrap()
            .map(|f| f.content)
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

async fn send(
    app: &Router,
    cookie: Option<&str>,
    method: Method,
    path: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut req = Request::builder()
        .method(method)
        .uri(path)
        .header("host", LAN)
        .header("origin", LAN_ORIGIN);
    if let Some(c) = cookie {
        req = req.header("cookie", c);
    }
    let req = match body {
        Some(b) => req
            .header("content-type", "application/json")
            .body(Body::from(b.to_string())),
        None => req.body(Body::empty()),
    }
    .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

fn lesson(key: &str) -> String {
    format!("/api/lessons/case-0/{key}")
}

async fn check(s: &Server, cookie: &str, key: &str, answer: &str) -> (StatusCode, Value) {
    s.send_as(
        Some(cookie),
        Method::POST,
        &format!("{}/check", lesson(key)),
        Some(json!({ "answer": answer })),
    )
    .await
}

fn kinds(events: &[Event], key: &str) -> Vec<EventKind> {
    events
        .iter()
        .filter(|e| e.lesson_id.ends_with(&format!("/{key}")))
        .map(|e| e.kind)
        .collect()
}

fn usernames(v: &Value) -> Vec<String> {
    let mut out: Vec<String> = v
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["username"].as_str().unwrap().to_string())
        .collect();
    out.sort();
    out
}

/// The done flags of `/api/modules/case-0`, by lesson key.
async fn done_flags(s: &Server, cookie: &str) -> Vec<(String, bool)> {
    let (status, body) = s
        .send_as(Some(cookie), Method::GET, "/api/modules/case-0", None)
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body["chapters"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|c| c["lessons"].as_array().unwrap().clone())
        .map(|l| (l["key"].as_str().unwrap().to_string(), l["done"] == true))
        .collect()
}

fn is_done(flags: &[(String, bool)], key: &str) -> bool {
    flags.iter().any(|(k, d)| k == key && *d)
}

// ---------------------------------------------------------- facilitator

#[tokio::test]
async fn facilitator_adds_by_id_and_by_pasted_usernames() {
    let s = Server::new();
    let sam = s.learner("sam");
    let kim = s.learner("kim");
    let lee = s.learner("lee");
    s.user_with("ada", &[UserRole::Admin]);
    let other = s.event("events", 1, json!({})).await;
    s.add(&other, json!({"user_ids": [lee.id]})).await;
    s.go(&other, "lobby").await;

    let ev = s.event("case-0", 2, json!({})).await;
    let body = s
        .add(
            &ev,
            json!({"user_ids": [kim.id], "usernames": ["sam", "ghost", "lee", "ada", "SAM"],
                   "team": ev.teams[1]}),
        )
        .await;
    assert_eq!(usernames(&body["added"]), ["kim", "sam"], "{body}");
    let refused = body["refused"].as_array().unwrap();
    let reason = |name: &str| {
        refused
            .iter()
            .find(|r| r["username"] == name)
            .unwrap_or_else(|| panic!("{name} not refused: {body}"))["reason"]
            .as_str()
            .unwrap()
            .to_string()
    };
    assert!(reason("ghost").contains("No such user"), "{body}");
    assert!(
        reason("lee").contains("already in the live event"),
        "{body}"
    );
    assert!(reason("ada").contains("isn't a learner account"), "{body}");
    assert_eq!(refused.len(), 3, "{body}");

    let (_, detail) = s
        .fac(
            Method::GET,
            &format!("/api/facilitator/events/{}", ev.id),
            None,
        )
        .await;
    let roster = detail["roster"].as_array().unwrap();
    assert_eq!(roster.len(), 2);
    assert!(roster.iter().all(|r| r["team_id"] == ev.teams[1].as_str()));
    assert!(roster.iter().any(|r| r["user_id"] == sam.id.as_str()));

    // Adding them again changes nothing and refuses nobody.
    let again = s.add(&ev, json!({"usernames": ["sam"]})).await;
    assert_eq!(again["added"], json!([]), "{again}");
    assert_eq!(again["refused"], json!([]), "{again}");
    assert_eq!(usernames(&again["already"]), ["sam"]);

    // The request as a whole: nobody named, an unknown table or event.
    let path = format!("/api/facilitator/events/{}/members", ev.id);
    let (status, _) = s.fac(Method::POST, &path, Some(json!({}))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = s
        .fac(
            Method::POST,
            &path,
            Some(json!({"usernames": ["kim"], "team": "nope"})),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = s
        .fac(
            Method::POST,
            "/api/facilitator/events/nope/members",
            Some(json!({"usernames": ["kim"]})),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Seat, move, unseat and remove.
    let (status, row) = s.seat(&ev, &sam, json!(ev.teams[0])).await;
    assert_eq!(status, StatusCode::OK, "{row}");
    assert_eq!(row["team_id"], ev.teams[0].as_str());
    let (status, row) = s.seat(&ev, &sam, Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{row}");
    assert_eq!(row["team_id"], Value::Null);
    let (status, _) = s
        .fac(
            Method::PATCH,
            &format!("/api/facilitator/events/{}/members/{}", ev.id, sam.id),
            Some(json!({})),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "the team must be given");
    let (status, _) = s.seat(&ev, &sam, json!("nope")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let member = format!("/api/facilitator/events/{}/members/{}", ev.id, sam.id);
    let (status, _) = s.fac(Method::DELETE, &member, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = s.fac(Method::DELETE, &member, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let lines = s.log.lock().unwrap().clone();
    for action in ["add_members", "seat", "remove_member"] {
        assert!(
            lines
                .iter()
                .any(|l| l == &format!("facilitator: action {action} event {} actor fay", ev.id)),
            "{action}: {lines:?}"
        );
    }
}

#[tokio::test]
async fn user_picker_returns_learners_only_and_no_secrets() {
    let s = Server::new();
    let sam = s.learner("sam");
    s.user_with("ada", &[UserRole::Admin]);
    s.user_with("both", &[UserRole::Learner, UserRole::Admin]);
    let off = s.learner("offline");
    s.server().accounts.set_disabled(&off.id, true).unwrap();
    let pw = s
        .server()
        .accounts
        .create_user(
            "pat",
            "Patricia",
            Some("correct horse battery staple"),
            &[UserRole::Learner],
        )
        .unwrap();
    s.cookie(&pw);
    let ev = s.event("events", 1, json!({})).await;
    s.add(&ev, json!({"user_ids": [sam.id]})).await;
    s.go(&ev, "lobby").await;

    let (status, list) = s.fac(Method::GET, "/api/facilitator/users", None).await;
    assert_eq!(status, StatusCode::OK, "{list}");
    assert_eq!(usernames(&list), ["both", "pat", "sam"]);
    for row in list.as_array().unwrap() {
        let mut keys: Vec<&str> = row
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        keys.sort();
        let expected: &[&str] = if row["username"] == "sam" {
            &["display_name", "id", "live_event", "username"]
        } else {
            &["display_name", "id", "username"]
        };
        assert_eq!(keys, expected, "{row}");
    }
    let text = list.to_string();
    for secret in ["argon2", "password", "hash", "session", "roles", "admin"] {
        assert!(!text.contains(secret), "{secret} in {text}");
    }
    let sam_row = list
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["username"] == "sam")
        .unwrap();
    assert_eq!(sam_row["live_event"]["id"], ev.id.as_str());

    // `q` matches the username or the display name, in any case.
    let (_, list) = s
        .fac(Method::GET, "/api/facilitator/users?q=PATRI", None)
        .await;
    assert_eq!(usernames(&list), ["pat"]);
    let (_, list) = s
        .fac(Method::GET, "/api/facilitator/users?q=sa", None)
        .await;
    assert_eq!(usernames(&list), ["sam"]);

    // At most 50.
    for i in 0..55 {
        s.learner(&format!("crowd{i:02}"));
    }
    let (_, list) = s
        .fac(Method::GET, "/api/facilitator/users?q=crowd", None)
        .await;
    assert_eq!(list.as_array().unwrap().len(), 50);

    // Learners can't use the picker.
    let cookie = s.cookie(&sam);
    let (status, _) = s
        .send_as(Some(&cookie), Method::GET, "/api/facilitator/users", None)
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

// -------------------------------------------------------------- seating

#[tokio::test]
async fn assigned_mode_member_waits_until_seated() {
    let s = Server::new();
    let sam = s.learner("sam");
    let cookie = s.cookie(&sam);
    let ev = s.event("case-0", 2, json!({})).await;
    s.add(&ev, json!({"usernames": ["sam"]})).await;
    s.go(&ev, "lobby").await;
    s.go(&ev, "running").await;

    let key = "fresh-but-frozen-no-sql";
    let (status, body) = s
        .send_as(Some(&cookie), Method::GET, &lesson(key), None)
        .await;
    assert_eq!(status, StatusCode::LOCKED, "{body}");
    assert_eq!(body["error"], SEAT_ME);
    let (status, body) = check(&s, &cookie, key, "x").await;
    assert_eq!(status, StatusCode::LOCKED, "{body}");
    assert_eq!(body["error"], SEAT_ME);
    assert!(s.events_of(&sam.id).is_empty(), "nothing recorded");

    let (_, status_body) = s
        .send_as(Some(&cookie), Method::GET, "/api/event/status", None)
        .await;
    assert_eq!(status_body["team"], Value::Null);
    assert_eq!(status_body["can_choose_team"], false);

    let (status, _) = s.seat(&ev, &sam, json!(ev.teams[0])).await;
    assert_eq!(status, StatusCode::OK);
    let (status, body) = s
        .send_as(Some(&cookie), Method::GET, &lesson(key), None)
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = check(&s, &cookie, key, "x").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        kinds(&s.events_of(&ev.team_learner(0)), key),
        [EventKind::Attempt]
    );
}

#[tokio::test]
async fn self_select_member_picks_and_switches_in_lobby() {
    let s = Server::new();
    let sam = s.learner("sam");
    let cookie = s.cookie(&sam);
    let ev = s
        .event("case-0", 3, json!({"team_mode": "self_select"}))
        .await;
    s.add(&ev, json!({"usernames": ["sam"]})).await;
    s.go(&ev, "lobby").await;

    let (status, st) = s
        .send_as(Some(&cookie), Method::GET, "/api/event/status", None)
        .await;
    assert_eq!(status, StatusCode::OK, "{st}");
    assert_eq!(st["event"]["id"], ev.id.as_str());
    assert_eq!(st["event"]["state"], "lobby");
    assert_eq!(st["event"]["team_mode"], "self_select");
    assert_eq!(st["can_choose_team"], true);
    assert_eq!(st["team"], Value::Null);
    let tables: Vec<&str> = st["tables"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        tables,
        ev.teams.iter().map(String::as_str).collect::<Vec<_>>()
    );
    assert_eq!(st["tables"][0]["name"], "Table 1");

    let key = "fresh-but-frozen-no-sql";
    let (status, body) = s
        .send_as(Some(&cookie), Method::GET, &lesson(key), None)
        .await;
    assert_eq!(status, StatusCode::LOCKED, "{body}");
    assert_eq!(body["error"], PICK_TABLE);

    let pick = |team: &str| {
        s.send_as(
            Some(&cookie),
            Method::POST,
            "/api/event/team",
            Some(json!({ "team": team })),
        )
    };
    let (status, body) = pick(&ev.teams[0]).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["team"]["id"], ev.teams[0].as_str());
    let (status, body) = pick(&ev.teams[2]).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (_, st) = s
        .send_as(Some(&cookie), Method::GET, "/api/event/status", None)
        .await;
    assert_eq!(st["team"]["id"], ev.teams[2].as_str());
    assert_eq!(st["team"]["name"], "Table 3");
    assert_eq!(st["team"]["members"], json!(["sam display"]));
    let (status, _) = pick("nope").await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // A table of another event isn't this event's.
    let other = s
        .event("events", 1, json!({"team_mode": "self_select"}))
        .await;
    let (status, _) = pick(&other.teams[0]).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn self_select_switch_locked_once_running() {
    let s = Server::new();
    let sam = s.learner("sam");
    let cookie = s.cookie(&sam);
    let ev = s
        .event("case-0", 2, json!({"team_mode": "self_select"}))
        .await;
    s.add(&ev, json!({"usernames": ["sam"]})).await;
    s.go(&ev, "lobby").await;
    let pick = |team: &str| {
        s.send_as(
            Some(&cookie),
            Method::POST,
            "/api/event/team",
            Some(json!({ "team": team })),
        )
    };
    assert_eq!(pick(&ev.teams[0]).await.0, StatusCode::OK);
    s.go(&ev, "running").await;
    let (status, body) = pick(&ev.teams[1]).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert!(body["error"].as_str().unwrap().contains("fixed"), "{body}");
    let (_, st) = s
        .send_as(Some(&cookie), Method::GET, "/api/event/status", None)
        .await;
    assert_eq!(st["team"]["id"], ev.teams[0].as_str());
    assert_eq!(st["can_choose_team"], false);

    // Assigned mode never lets a member choose.
    let kim = s.learner("kim");
    let kim_cookie = s.cookie(&kim);
    let assigned = s.event("events", 2, json!({})).await;
    s.add(&assigned, json!({"usernames": ["kim"]})).await;
    s.go(&assigned, "lobby").await;
    let (status, body) = s
        .send_as(
            Some(&kim_cookie),
            Method::POST,
            "/api/event/team",
            Some(json!({ "team": assigned.teams[0] })),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    let (_, st) = s
        .send_as(Some(&kim_cookie), Method::GET, "/api/event/status", None)
        .await;
    assert_eq!(st["can_choose_team"], false);
    assert_eq!(st["tables"], json!([]));
}

// ------------------------------------------------------- team identity

#[tokio::test]
async fn event_progress_recorded_under_team_identity() {
    let s = Server::new();
    let (ann, bob) = (s.learner("ann"), s.learner("bob"));
    let (a, b) = (s.cookie(&ann), s.cookie(&bob));
    let ev = s.running_case(&[&ann, &bob]).await;

    let key = "fresh-but-frozen-no-sql";
    assert!(!is_done(&done_flags(&s, &b).await, key));
    let answer = solution("02-without-sql/02-fresh-but-frozen", "answer.txt");
    let (status, body) = check(&s, &a, key, &answer).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["passed"], true, "{body}");

    // Bob, on his own session, sees the table's pass.
    assert!(is_done(&done_flags(&s, &b).await, key));
    let (_, l) = s.send_as(Some(&b), Method::GET, &lesson(key), None).await;
    let strip = l["chapter"]["lessons"].as_array().unwrap();
    assert!(
        strip.iter().any(|x| x["key"] == key && x["done"] == true),
        "{l}"
    );
    // And the draft: the table's, not Ann's.
    let (_, file) = s
        .send_as(
            Some(&b),
            Method::GET,
            &format!("{}/files/answer.txt", lesson(key)),
            None,
        )
        .await;
    assert_eq!(file["content"], answer.as_str());

    let team = s.events_of(&ev.team_learner(0));
    assert_eq!(kinds(&team, key), [EventKind::Attempt, EventKind::Passed]);
    for e in &team {
        assert_eq!(e.detail["actor_user_id"], ann.id.as_str(), "{e:?}");
        assert_eq!(e.device_id, s.state.device_id);
    }
    assert!(s.events_of(&ann.id).is_empty());
    assert!(s.events_of(&bob.id).is_empty());
    assert_eq!(s.file_of(&ann.id, key, "answer.txt"), None);

    // The library counts the table's progress for the event's module.
    let (_, list) = s.send_as(Some(&b), Method::GET, "/api/modules", None).await;
    let case = list
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["id"] == "case-0")
        .unwrap();
    assert_eq!(case["done"], 1, "{case}");
    // The member's own progress summary stays their own.
    let (_, progress) = s
        .send_as(Some(&b), Method::GET, "/api/progress", None)
        .await;
    assert!(!progress.to_string().contains(key), "{progress}");
}

/// Every lesson route in `LEARNER_MUTATIONS`, plus the file and answers
/// reads, driven as a member: each acts on the table's work and records
/// under the table's id, never the member's own (Risks: "the substitution
/// misses a handler").
#[tokio::test]
async fn every_lesson_route_acts_for_the_team() {
    let s = Server::new();
    let (ann, bob) = (s.learner("ann"), s.learner("bob"));
    let (a, b) = (s.cookie(&ann), s.cookie(&bob));
    let ev = s.running_case(&[&ann, &bob]).await;
    let team = ev.team_learner(0);
    let mut covered: Vec<(Method, &str)> = Vec::new();

    let key = "fresh-but-frozen-no-sql";
    let file = format!("{}/files/answer.txt", lesson(key));
    // PUT files: the table's draft.
    let (status, saved) = s
        .send_as(
            Some(&a),
            Method::PUT,
            &file,
            Some(json!({"content": "ann's"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(
        s.file_of(&team, key, "answer.txt").as_deref(),
        Some("ann's")
    );
    assert_eq!(s.file_of(&ann.id, key, "answer.txt"), None);
    covered.push((Method::PUT, "/api/lessons/{id}/{key}/files/{*name}"));
    // A stale save by Bob keeps Ann's as the table's `.conflict` copy.
    let (status, body) = s
        .send_as(
            Some(&b),
            Method::PUT,
            &file,
            Some(json!({"content": "bob's"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["conflict"], "answer.txt.conflict", "{body}");
    // GET files: Ann reads the table's copies.
    let (status, got) = s.send_as(Some(&a), Method::GET, &file, None).await;
    assert_eq!(status, StatusCode::OK, "{got}");
    assert_eq!(got["content"], "bob's");
    // DELETE files: dismisses the table's `.conflict`.
    let conflict = format!("{}/files/answer.txt.conflict", lesson(key));
    let (status, body) = s.send_as(Some(&a), Method::DELETE, &conflict, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    assert_eq!(s.file_of(&team, key, "answer.txt.conflict"), None);
    covered.push((Method::DELETE, "/api/lessons/{id}/{key}/files/{*name}"));

    // check
    let (status, body) = check(&s, &a, key, "wrong").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    covered.push((Method::POST, "/api/lessons/{id}/{key}/check"));
    // hint: Ann's wrong answer is the table's, so Bob's hint counts it;
    // his own second one opens it (two by default, Task 4).
    let hint = format!("{}/hint", lesson(key));
    let (status, body) = s.send_as(Some(&b), Method::POST, &hint, None).await;
    assert_eq!(status, StatusCode::LOCKED, "{body}");
    assert_eq!(
        body["error"],
        "The hint opens after 2 wrong answers (1 so far)"
    );
    let (status, _) = check(&s, &b, key, "wrong too").await;
    assert_eq!(status, StatusCode::OK);
    let (status, body) = s.send_as(Some(&b), Method::POST, &hint, None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body["hint_html"].is_string(), "{body}");
    covered.push((Method::POST, "/api/lessons/{id}/{key}/hint"));
    // solution: Show answer is off for members (Task 4).
    let (status, body) = s
        .send_as(
            Some(&b),
            Method::POST,
            &format!("{}/solution", lesson(key)),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    covered.push((Method::POST, "/api/lessons/{id}/{key}/solution"));
    // reset: the table's draft goes back to its starter.
    assert!(s.file_of(&team, key, "answer.txt").is_some());
    let (status, _) = s
        .send_as(
            Some(&a),
            Method::POST,
            &format!("{}/reset", lesson(key)),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        matches!(
            s.file_of(&team, key, "answer.txt").as_deref(),
            None | Some("")
        ),
        "the table's draft is reset"
    );
    covered.push((Method::POST, "/api/lessons/{id}/{key}/reset"));
    // preview-check never runs on the server.
    let (status, _) = s
        .send_as(
            Some(&a),
            Method::POST,
            &format!("{}/preview-check", lesson(key)),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT);
    covered.push((Method::POST, "/api/lessons/{id}/{key}/preview-check"));

    // answers: the accusation's boxes are the table's.
    let acc = "accusation-no-sql";
    let answers = format!("{}/answers", lesson(acc));
    let (status, body) = s
        .send_as(
            Some(&a),
            Method::PUT,
            &answers,
            Some(json!({"answers": ["one", "two"]})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    covered.push((Method::PUT, "/api/lessons/{id}/{key}/answers"));
    let (status, got) = s.send_as(Some(&b), Method::GET, &answers, None).await;
    assert_eq!(status, StatusCode::OK, "{got}");
    assert_eq!(got["answers"], json!(["one", "two"]));
    assert!(s.file_of(&team, acc, "answers.toml").is_some());
    assert_eq!(s.file_of(&ann.id, acc, "answers.toml"), None);
    // An answers check reads the table's saved boxes.
    let (status, body) = s
        .send_as(
            Some(&b),
            Method::POST,
            &format!("{}/check", lesson(acc)),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    // Every progress event is the table's, and says who acted.
    let events = s.events_of(&team);
    assert_eq!(
        kinds(&events, key),
        [EventKind::Attempt, EventKind::Attempt, EventKind::Hinted]
    );
    assert_eq!(kinds(&events, acc), [EventKind::Attempt]);
    let actors: Vec<&str> = events
        .iter()
        .map(|e| e.detail["actor_user_id"].as_str().unwrap())
        .collect();
    assert_eq!(actors, [ann.id.as_str(), &bob.id, &bob.id, &bob.id]);
    assert!(s.events_of(&ann.id).is_empty());
    assert!(s.events_of(&bob.id).is_empty());

    // The test covers every lesson route the inventory lists. Run reads
    // work only with the sandbox: its identity is pinned by
    // `run_reads_the_tables_files`, which only that build has.
    let run = (Method::POST, "/api/lessons/{id}/{key}/run");
    for row in LEARNER_MUTATIONS
        .iter()
        .filter(|(_, p)| p.starts_with("/api/lessons/"))
        .filter(|row| **row != run)
    {
        assert!(covered.contains(row), "not driven as a member: {row:?}");
    }
}

#[tokio::test]
async fn practice_progress_untouched_by_event() {
    let s = Server::new();
    let sam = s.learner("sam");
    let cookie = s.cookie(&sam);
    let practised = "fresh-but-frozen-no-sql";
    let answer = solution("02-without-sql/02-fresh-but-frozen", "answer.txt");
    let (_, body) = check(&s, &cookie, practised, &answer).await;
    assert_eq!(body["passed"], true, "{body}");
    assert!(is_done(&done_flags(&s, &cookie).await, practised));
    let own_before = s.events_of(&sam.id).len();

    let ev = s.running_case(&[&sam]).await;
    // The event doesn't show the practice pass.
    assert!(!is_done(&done_flags(&s, &cookie).await, practised));
    let (_, l) = s
        .send_as(Some(&cookie), Method::GET, &lesson(practised), None)
        .await;
    assert!(l["chapter"]["lessons"]
        .as_array()
        .unwrap()
        .iter()
        .all(|x| x["done"] == false));
    let (_, file) = s
        .send_as(
            Some(&cookie),
            Method::GET,
            &format!("{}/files/answer.txt", lesson(practised)),
            None,
        )
        .await;
    assert_ne!(
        file["content"],
        answer.as_str(),
        "the practice draft stays out"
    );

    let event_key = "counted-twice-no-sql";
    let event_answer = solution("02-without-sql/03-counted-twice", "answer.txt");
    let (_, body) = check(&s, &cookie, event_key, &event_answer).await;
    assert_eq!(body["passed"], true, "{body}");
    assert_eq!(s.events_of(&sam.id).len(), own_before, "practice untouched");
    assert!(s.events_of(&ev.team_learner(0)).len() >= 2);

    s.go(&ev, "closed").await;
    let flags = done_flags(&s, &cookie).await;
    assert!(is_done(&flags, practised), "the practice pass is back");
    assert!(!is_done(&flags, event_key), "the event's pass isn't theirs");
}

#[tokio::test]
async fn removed_member_cannot_act_for_team() {
    let s = Server::new();
    let (ann, bob) = (s.learner("ann"), s.learner("bob"));
    let (a, b) = (s.cookie(&ann), s.cookie(&bob));
    let ev = s.running_case(&[&ann, &bob]).await;
    let key = "fresh-but-frozen-no-sql";

    let (status, _) = s
        .fac(
            Method::DELETE,
            &format!("/api/facilitator/events/{}/members/{}", ev.id, ann.id),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = check(&s, &a, key, "wrong").await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        s.events_of(&ev.team_learner(0)).is_empty(),
        "nothing for Table 1"
    );
    assert_eq!(kinds(&s.events_of(&ann.id), key), [EventKind::Attempt]);
    let (_, st) = s
        .send_as(Some(&a), Method::GET, "/api/event/status", None)
        .await;
    assert_eq!(st["event"], Value::Null, "{st}");

    // Bob moves to Table 2 and acts for it only.
    let (status, _) = s.seat(&ev, &bob, json!(ev.teams[1])).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = check(&s, &b, key, "wrong").await;
    assert_eq!(status, StatusCode::OK);
    assert!(s.events_of(&ev.team_learner(0)).is_empty());
    assert_eq!(
        kinds(&s.events_of(&ev.team_learner(1)), key),
        [EventKind::Attempt]
    );
    assert!(s.events_of(&bob.id).is_empty());
}

#[tokio::test]
async fn member_sees_only_event_chapters() {
    let s = Server::new();
    let sam = s.learner("sam");
    let cookie = s.cookie(&sam);
    let ev = s.running_case(&[&sam]).await;

    let (status, m) = s
        .send_as(Some(&cookie), Method::GET, "/api/modules/case-0", None)
        .await;
    assert_eq!(status, StatusCode::OK, "{m}");
    let chapters = m["chapters"].as_array().unwrap();
    let keys = |c: &Value| -> Vec<String> {
        c["lessons"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| l["key"].as_str().unwrap().to_string())
            .collect()
    };
    assert_eq!(chapters.len(), 3, "{m}");
    assert_eq!(keys(&chapters[0]), ["reading-lineage"]);
    assert_eq!(keys(&chapters[1]).len(), 6);
    assert_eq!(keys(&chapters[2]), ["five-decisions"]);
    assert_eq!(chapters[2]["lessons"][0]["locked"], true);
    assert_eq!(chapters[1]["lessons"][0]["locked"], false);

    // Outside the scope: 403 on GET and on every acting route.
    for key in ["upstream", "accusation", "counted-twice"] {
        let (status, body) = s
            .send_as(Some(&cookie), Method::GET, &lesson(key), None)
            .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{key}: {body}");
        assert_eq!(body["error"], NOT_IN_EVENT);
        for (method, route, body) in [
            (Method::POST, "check", None),
            (Method::POST, "hint", None),
            (Method::POST, "solution", None),
            (Method::POST, "reset", None),
            (Method::POST, "run", None),
            (Method::GET, "files/query.sql", None),
            (
                Method::PUT,
                "files/query.sql",
                Some(json!({"content": "x"})),
            ),
        ] {
            let (status, b) = s
                .send_as(
                    Some(&cookie),
                    method.clone(),
                    &format!("{}/{route}", lesson(key)),
                    body,
                )
                .await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{key} {method} {route}: {b}");
        }
    }
    assert!(s.events_of(&ev.team_learner(0)).is_empty());
    assert!(s.events_of(&sam.id).is_empty());
    // Lesson 1 of `01-the-case` is in scope through `builds_on` (P5); its
    // chapter strip names only in-scope lessons (P32).
    let (status, l) = s
        .send_as(Some(&cookie), Method::GET, &lesson("reading-lineage"), None)
        .await;
    assert_eq!(status, StatusCode::OK, "{l}");
    let strip: Vec<&str> = l["chapter"]["lessons"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x["key"].as_str().unwrap())
        .collect();
    assert_eq!(strip, ["reading-lineage"]);

    // After the reveal, the debrief's `builds_on` names only in-scope lessons.
    s.go(&ev, "revealed").await;
    let (status, l) = s
        .send_as(Some(&cookie), Method::GET, &lesson("five-decisions"), None)
        .await;
    assert_eq!(status, StatusCode::OK, "{l}");
    let built: Vec<&str> = l["builds_on"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x["key"].as_str().unwrap())
        .collect();
    assert!(built.contains(&"reading-lineage"), "{built:?}");
    assert!(built.contains(&"accusation-no-sql"), "{built:?}");
    assert!(!built.contains(&"upstream"), "{built:?}");
    assert!(!built.contains(&"accusation"), "{built:?}");

    // Another module behaves as practice.
    let (status, m) = s
        .send_as(Some(&cookie), Method::GET, "/api/modules/events", None)
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(m["chapters"].as_array().unwrap().len(), 3);
    let (status, body) = s
        .send_as(
            Some(&cookie),
            Method::POST,
            "/api/lessons/events/review/check",
            Some(json!({"answer": "five"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["passed"], true);
    assert_eq!(
        kinds(&s.events_of(&sam.id), "review"),
        [EventKind::Attempt, EventKind::Passed]
    );

    // Non-members see the whole module.
    let kim = s.cookie(&s.learner("kim"));
    let (status, _) = s
        .send_as(Some(&kim), Method::GET, &lesson("upstream"), None)
        .await;
    assert_eq!(status, StatusCode::OK);
    let (_, m) = s
        .send_as(Some(&kim), Method::GET, "/api/modules/case-0", None)
        .await;
    assert_eq!(m["chapters"][0]["lessons"].as_array().unwrap().len(), 7);
}

#[tokio::test]
async fn push_cannot_write_team_identity() {
    let s = Server::new();
    let sam = s.learner("sam");
    let cookie = s.cookie(&sam);
    let ev = s.running_case(&[&sam]).await;
    let team = ev.team_learner(0);
    let answer = solution("02-without-sql/02-fresh-but-frozen", "answer.txt");
    let (_, body) = check(&s, &cookie, "fresh-but-frozen-no-sql", &answer).await;
    assert_eq!(body["passed"], true);
    let team_events = s.events_of(&team).len();

    let key = || async {
        let (status, v) = s
            .send_as(
                Some(&cookie),
                Method::POST,
                "/api/account/pairing-keys",
                None,
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{v}");
        v["key"].as_str().unwrap().to_string()
    };
    let pair = |key: String, local: String| {
        let app = s.app.clone();
        async move {
            let req = Request::builder()
                .method("POST")
                .uri("/api/sync/pair")
                .header("host", LAN)
                .header("authorization", format!("Pairing {key}"))
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"device_id": "install-1", "device_name": "Laptop",
                           "local_learner_id": local})
                    .to_string(),
                ))
                .unwrap();
            let res = app.oneshot(req).await.unwrap();
            let status = res.status();
            let bytes = res.into_body().collect().await.unwrap().to_bytes();
            (
                status,
                serde_json::from_slice::<Value>(&bytes).unwrap_or(Value::Null),
            )
        }
    };

    // A pairing can't name the table's id as its local learner.
    let (status, body) = pair(key().await, team.clone()).await;
    // The pair-level guard, before any link is claimed.
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body["error"], TEAM_ID_REFUSED);
    assert_eq!(s.state.store.link_owner(&team).unwrap(), None);
    // `claim_link` refuses one outright.
    assert!(!s.state.store.claim_link(&team, &sam.id).unwrap());
    assert_eq!(s.state.store.link_owner(&team).unwrap(), None);

    let (status, body) = pair(key().await, "laptop-sam".to_string()).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let token = body["device_token"].as_str().unwrap().to_string();
    let call = |method: &'static str, path: String, body: Option<Value>| {
        let app = s.app.clone();
        let token = token.clone();
        async move {
            let req = Request::builder()
                .method(method)
                .uri(path)
                .header("host", LAN)
                .header("authorization", format!("Bearer {token}"));
            let req = match body {
                Some(b) => req
                    .header("content-type", "application/json")
                    .body(Body::from(b.to_string())),
                None => req.body(Body::empty()),
            }
            .unwrap();
            let res = app.oneshot(req).await.unwrap();
            let status = res.status();
            let bytes = res.into_body().collect().await.unwrap().to_bytes();
            (status, serde_json::from_slice::<Value>(&bytes).unwrap())
        }
    };
    let at = trainer::accounts::unix_seconds(SystemTime::now()) - 60;
    let event = |id: &str, learner: &str, kind: &str, detail: Value| {
        json!({"event_id": id, "learner_id": learner, "device_id": "mac",
               "module_id": "case-0", "module_version": "0.1.0",
               "lesson_id": "case-0/fresh-but-frozen-no-sql", "kind": kind,
               "detail": detail, "at": at})
    };
    let (status, body) = call(
        "POST",
        "/api/sync/push".into(),
        Some(json!({"events": [
            event("e-team", &team, "passed", json!({"revision": 1})),
            event("l-team-local", &team, "learner_linked",
                  json!({"local_id": team, "server_id": sam.id})),
            event("l-team-own", "laptop-sam", "learner_linked",
                  json!({"local_id": team, "server_id": sam.id})),
            event("l-team-server", "laptop-sam", "learner_linked",
                  json!({"local_id": "laptop-sam", "server_id": team})),
            event("l-own", "laptop-sam", "learner_linked",
                  json!({"local_id": "laptop-sam", "server_id": sam.id})),
            event("e-own", "laptop-sam", "attempt", json!({"passed": false})),
        ]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let rejected: Vec<&str> = body["rejected"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["event_id"].as_str().unwrap())
        .collect();
    assert_eq!(
        rejected,
        ["e-team", "l-team-local", "l-team-own", "l-team-server"],
        "{body}"
    );
    // Each for the `team:` rule itself, not an older rule that happens to
    // catch it.
    for r in body["rejected"].as_array().unwrap() {
        assert_eq!(r["reason"], TEAM_ID_REFUSED, "{r}");
    }
    assert_eq!(
        body["accepted"], 2,
        "the device's own link and event: {body}"
    );
    assert_eq!(
        s.events_of(&team).len(),
        team_events,
        "nothing under the table"
    );
    assert_eq!(s.state.store.link_owner(&team).unwrap(), None);

    // The identity set never holds the table's id, and pull never returns
    // the table's events.
    let ids = s.state.store.identity_set(&sam.id).unwrap();
    assert_eq!(ids, [sam.id.as_str(), "laptop-sam"]);
    let (status, pulled) = call("GET", "/api/sync/pull".into(), None).await;
    assert_eq!(status, StatusCode::OK, "{pulled}");
    assert!(pulled["events"]
        .as_array()
        .unwrap()
        .iter()
        .all(|e| !e["learner_id"].as_str().unwrap().starts_with("team:")));
    assert!(!pulled.to_string().contains(&team), "{pulled}");

    // Even a link written past sync never joins the table's id to a set.
    s.state
        .store
        .append(&Event {
            event_id: "raw-link".into(),
            learner_id: sam.id.clone(),
            device_id: "mac".into(),
            module_id: "case-0".into(),
            module_version: "0.1.0".into(),
            lesson_id: "case-0/x".into(),
            kind: EventKind::LearnerLinked,
            detail: json!({"local_id": team, "server_id": sam.id}),
            at,
        })
        .unwrap();
    assert_eq!(
        s.state.store.identity_set(&sam.id).unwrap(),
        [sam.id.as_str(), "laptop-sam"]
    );
}

#[tokio::test]
async fn quota_and_prefs_follow_the_person() {
    let s = Server::new();
    let (ann, bob) = (s.learner("ann"), s.learner("bob"));
    let (a, b) = (s.cookie(&ann), s.cookie(&bob));
    s.running_case(&[&ann, &bob]).await;
    let (status, _) = s
        .send_as(
            Some(&a),
            Method::PUT,
            "/api/prefs",
            Some(json!({"game": false})),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let key = "fresh-but-frozen-no-sql";
    let (_, body) = check(&s, &a, key, "wrong").await;
    assert!(
        body.get("xp_awarded").is_none(),
        "Ann's game is off: {body}"
    );
    let (_, l) = s.send_as(Some(&a), Method::GET, &lesson(key), None).await;
    assert_eq!(l["xp"], Value::Null);
    let (_, body) = check(&s, &b, key, "wrong").await;
    assert!(body.get("xp_awarded").is_some(), "Bob's game is on: {body}");
    let (_, l) = s.send_as(Some(&b), Method::GET, &lesson(key), None).await;
    assert_ne!(l["xp"], Value::Null);
    // Neither member's preferences are the table's.
    assert!(s.server().prefs.get(&ann.id).unwrap().is_some());
    assert!(s
        .server()
        .prefs
        .get(&format!("team:{}", "x"))
        .unwrap()
        .is_none());
}

/// The quota half (P10): the sandbox's per-user quota and run log follow
/// the person, so one member's runs never use up the table's.
#[cfg(feature = "sandbox")]
#[tokio::test]
async fn sandbox_quota_follows_the_person() {
    let s = Server::with(|st| st.sandbox = Some(shared_sandbox()));
    let (ann, bob) = (s.learner("ann"), s.learner("bob"));
    let (a, b) = (s.cookie(&ann), s.cookie(&bob));
    let ev = s
        .event("case-0", 1, json!({"play_chapters": ["01-the-case"]}))
        .await;
    s.add(
        &ev,
        json!({"user_ids": [ann.id, bob.id], "team": ev.teams[0]}),
    )
    .await;
    s.go(&ev, "lobby").await;
    s.go(&ev, "running").await;
    let key = "upstream";
    let (status, body) = s
        .send_as(
            Some(&a),
            Method::PUT,
            &format!("{}/files/query.sql", lesson(key)),
            Some(json!({"content": solution("01-the-case/02-upstream", "query.sql")})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let check_path = format!("{}/check", lesson(key));

    // Both at once: neither is "still going" for the other's run.
    let (ra, rb) = tokio::join!(
        s.send_as(Some(&a), Method::POST, &check_path, None),
        s.send_as(Some(&b), Method::POST, &check_path, None),
    );
    for (who, (status, body)) in [("ann", ra), ("bob", rb)] {
        assert_ne!(status, StatusCode::TOO_MANY_REQUESTS, "{who}: {body}");
        assert_eq!(status, StatusCode::OK, "{who}: {body}");
    }
    // Ann uses up her bucket (the clock stands still, so nothing refills);
    // Bob's is untouched.
    let mut refused = false;
    for _ in 0..12 {
        let (status, _) = s.send_as(Some(&a), Method::POST, &check_path, None).await;
        if status == StatusCode::TOO_MANY_REQUESTS {
            refused = true;
            break;
        }
    }
    assert!(refused, "Ann's quota ran out");
    let (status, body) = s.send_as(Some(&b), Method::POST, &check_path, None).await;
    assert_eq!(status, StatusCode::OK, "Bob's own quota: {body}");
    // Run as a member works under the member's own quota (which file it
    // reads is pinned by `run_reads_the_tables_files`).
    let (status, body) = s
        .send_as(
            Some(&b),
            Method::POST,
            &format!("{}/run", lesson(key)),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    // The run log names people, never the table.
    let lines = s.log.lock().unwrap().clone();
    assert!(lines.iter().any(|l| l.contains(&ann.id)), "{lines:?}");
    assert!(lines.iter().any(|l| l.contains(&bob.id)), "{lines:?}");
    assert!(lines.iter().all(|l| !l.contains("team:")), "{lines:?}");
    // The passes are the table's.
    let team = s.events_of(&ev.team_learner(0));
    assert!(kinds(&team, key).contains(&EventKind::Passed));
    assert!(s.events_of(&ann.id).is_empty());
}

/// Run as a member reads the table's working copy, never the member's own
/// practice copy of the same file, and their own again once the event
/// closes (Task 3 review I1).
#[cfg(feature = "sandbox")]
#[tokio::test]
async fn run_reads_the_tables_files() {
    let s = Server::with(|st| st.sandbox = Some(shared_sandbox()));
    let (ann, bob) = (s.learner("ann"), s.learner("bob"));
    let (a, b) = (s.cookie(&ann), s.cookie(&bob));
    let key = "upstream";
    let file = format!("{}/files/query.sql", lesson(key));
    let run = format!("{}/run", lesson(key));
    // Bob's own practice copy, before the event.
    let (status, body) = s
        .send_as(
            Some(&b),
            Method::PUT,
            &file,
            Some(json!({"content": "SELECT 'own-practice' AS marker;"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, out) = s.send_as(Some(&b), Method::POST, &run, None).await;
    assert_eq!(status, StatusCode::OK, "{out}");
    assert!(out.to_string().contains("own-practice"), "{out}");

    let ev = s
        .event("case-0", 1, json!({"play_chapters": ["01-the-case"]}))
        .await;
    s.add(
        &ev,
        json!({"user_ids": [ann.id, bob.id], "team": ev.teams[0]}),
    )
    .await;
    s.go(&ev, "lobby").await;
    s.go(&ev, "running").await;
    let (status, body) = s
        .send_as(
            Some(&a),
            Method::PUT,
            &file,
            Some(json!({"content": "SELECT 'table-run' AS marker;"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        s.file_of(&bob.id, key, "query.sql").as_deref(),
        Some("SELECT 'own-practice' AS marker;"),
        "Bob's own copy is unchanged"
    );

    let (status, out) = s.send_as(Some(&b), Method::POST, &run, None).await;
    assert_eq!(status, StatusCode::OK, "{out}");
    let text = out.to_string();
    assert!(
        text.contains("table-run"),
        "Run reads the table's file: {text}"
    );
    assert!(!text.contains("own-practice"), "never Bob's own: {text}");

    s.go(&ev, "closed").await;
    let (status, out) = s.send_as(Some(&b), Method::POST, &run, None).await;
    assert_eq!(status, StatusCode::OK, "{out}");
    let text = out.to_string();
    assert!(text.contains("own-practice"), "his own again: {text}");
    assert!(!text.contains("table-run"), "{text}");
}

// ---------------------------------------------------------- event status

#[tokio::test]
async fn member_cannot_see_another_event() {
    let s = Server::new();
    let sam = s.learner("sam");
    let kim = s.learner("kim");
    let cookie = s.cookie(&sam);
    let a = s.running_case(&[&sam]).await;
    let b = s.event("events", 2, json!({})).await;
    s.add(&b, json!({"user_ids": [kim.id], "team": b.teams[0]}))
        .await;
    s.go(&b, "lobby").await;
    let (_, b_detail) = s
        .fac(
            Method::GET,
            &format!("/api/facilitator/events/{}", b.id),
            None,
        )
        .await;
    let b_title = b_detail["title"].as_str().unwrap().to_string();

    let (status, st) = s
        .send_as(Some(&cookie), Method::GET, "/api/event/status", None)
        .await;
    assert_eq!(status, StatusCode::OK, "{st}");
    assert_eq!(st["event"]["id"], a.id.as_str());
    assert_eq!(st["event"]["state"], "running");
    assert_eq!(st["team"]["id"], a.teams[0].as_str());
    assert_eq!(st["team"]["members"], json!(["sam display"]));
    assert_eq!(st["leaderboard_visible"], false);
    assert!(
        st.get("score").is_none() && st.get("rank").is_none(),
        "{st}"
    );
    assert!(st["event"]["elapsed"].is_i64(), "{st}");
    assert_eq!(st["event"]["duration_min"], 20);
    let text = st.to_string();
    for leak in [&b.id, &b.teams[0], &b.teams[1], &b_title, &kim.id] {
        assert!(!text.contains(leak.as_str()), "{leak} in {text}");
    }
    let (_, me) = s.send_as(Some(&cookie), Method::GET, "/api/me", None).await;
    assert_eq!(me["event"]["id"], a.id.as_str());
    assert_eq!(me["event"]["team"]["id"], a.teams[0].as_str());
    assert!(!me.to_string().contains(&b.id));
    // A table of another event can't be picked.
    let (status, _) = s
        .send_as(
            Some(&cookie),
            Method::POST,
            "/api/event/team",
            Some(json!({"team": b.teams[0]})),
        )
        .await;
    assert_ne!(status, StatusCode::OK);
    // Elapsed counts running time only, by the server's clock.
    s.clock.advance(Duration::from_secs(90));
    let (_, st) = s
        .send_as(Some(&cookie), Method::GET, "/api/event/status", None)
        .await;
    assert_eq!(st["event"]["elapsed"], 90, "{st}");
}

#[tokio::test]
async fn non_member_gets_no_event() {
    let s = Server::new();
    let sam = s.learner("sam");
    let cookie = s.cookie(&sam);
    // A draft roster isn't a live event.
    let ev = s.event("case-0", 1, json!({})).await;
    s.add(&ev, json!({"user_ids": [sam.id], "team": ev.teams[0]}))
        .await;

    let (status, st) = s
        .send_as(Some(&cookie), Method::GET, "/api/event/status", None)
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(st, json!({"event": null}));
    let (status, _) = s
        .send_as(
            Some(&cookie),
            Method::POST,
            "/api/event/team",
            Some(json!({"team": ev.teams[0]})),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (_, me) = s.send_as(Some(&cookie), Method::GET, "/api/me", None).await;
    assert!(me.get("event").is_none(), "{me}");
    // The draft's module is still practice for them.
    let (_, body) = check(&s, &cookie, "fresh-but-frozen-no-sql", "x").await;
    assert!(body.get("passed").is_some());
    assert_eq!(s.events_of(&sam.id).len(), 1);
    // Status needs a session.
    let (status, _) = s
        .send_as(None, Method::GET, "/api/event/status", None)
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = s
        .send_as(
            None,
            Method::POST,
            "/api/event/team",
            Some(json!({"team": "x"})),
        )
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn close_returns_members_to_their_own_progress() {
    let s = Server::new();
    let sam = s.learner("sam");
    let cookie = s.cookie(&sam);
    let ev = s.running_case(&[&sam]).await;
    let key = "fresh-but-frozen-no-sql";
    check(&s, &cookie, key, "wrong").await;
    let team_before = s.events_of(&ev.team_learner(0)).len();
    assert_eq!(team_before, 1);
    s.go(&ev, "revealed").await;
    s.go(&ev, "closed").await;

    let (status, _) = s
        .send_as(
            Some(&cookie),
            Method::PUT,
            &format!("{}/files/answer.txt", lesson(key)),
            Some(json!({"content": "mine"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    check(&s, &cookie, key, "wrong again").await;
    assert_eq!(
        s.file_of(&sam.id, key, "answer.txt").as_deref(),
        Some("wrong again")
    );
    assert_eq!(kinds(&s.events_of(&sam.id), key), [EventKind::Attempt]);
    assert_eq!(s.events_of(&ev.team_learner(0)).len(), team_before);
    // Any chapter is theirs again.
    let (status, _) = s
        .send_as(Some(&cookie), Method::GET, &lesson("upstream"), None)
        .await;
    assert_eq!(status, StatusCode::OK);

    // Status keeps the closed event, with its board, for 7 days.
    let (_, st) = s
        .send_as(Some(&cookie), Method::GET, "/api/event/status", None)
        .await;
    assert_eq!(st["event"]["id"], ev.id.as_str(), "{st}");
    assert_eq!(st["event"]["state"], "closed");
    assert_eq!(st["leaderboard_visible"], true);
    assert_eq!(st["can_choose_team"], false);
    assert_eq!(st["team"]["id"], ev.teams[0].as_str());
    let (_, me) = s.send_as(Some(&cookie), Method::GET, "/api/me", None).await;
    assert!(me.get("event").is_none(), "a closed event isn't live: {me}");
    s.clock.advance(Duration::from_secs(8 * 86_400));
    let (_, st) = s
        .send_as(Some(&cookie), Method::GET, "/api/event/status", None)
        .await;
    assert_eq!(st, json!({"event": null}));
}

/// A member whose live event this binary can't read (a newer version's
/// row) is told so, and never falls back to acting as themselves on the
/// event's module (Task 2 carry).
#[tokio::test]
async fn unreadable_live_event_refuses_its_module() {
    let s = Server::new();
    let sam = s.learner("sam");
    let cookie = s.cookie(&sam);
    let ev = s.running_case(&[&sam]).await;
    let raw = rusqlite::Connection::open(s.state.data_dir.join("progress.db")).unwrap();
    let mut v = serde_json::to_value(s.server().events.get(&ev.id).unwrap().settings).unwrap();
    v["team_mode"] = json!("random");
    raw.execute(
        "UPDATE em_events SET settings_json = ?2 WHERE id = ?1",
        rusqlite::params![ev.id, v.to_string()],
    )
    .unwrap();

    let key = "fresh-but-frozen-no-sql";
    for (method, path, body) in [
        (Method::GET, "/api/event/status".to_string(), None),
        (
            Method::POST,
            "/api/event/team".to_string(),
            Some(json!({"team": ev.teams[0]})),
        ),
        (Method::GET, "/api/modules/case-0".to_string(), None),
        (Method::GET, lesson(key), None),
        (
            Method::GET,
            format!("{}/files/answer.txt", lesson(key)),
            None,
        ),
        (
            Method::PUT,
            format!("{}/files/answer.txt", lesson(key)),
            Some(json!({"content": "x"})),
        ),
        (
            Method::POST,
            format!("{}/check", lesson(key)),
            Some(json!({"answer": "x"})),
        ),
        (Method::POST, format!("{}/hint", lesson(key)), None),
        (Method::POST, format!("{}/solution", lesson(key)), None),
        (Method::POST, format!("{}/reset", lesson(key)), None),
        (Method::POST, format!("{}/run", lesson(key)), None),
        (
            Method::DELETE,
            format!("{}/files/answer.txt.conflict", lesson(key)),
            None,
        ),
        (
            Method::GET,
            format!("{}/answers", lesson("accusation-no-sql")),
            None,
        ),
        (
            Method::PUT,
            format!("{}/answers", lesson("accusation-no-sql")),
            Some(json!({"answers": ["x"]})),
        ),
    ] {
        let (status, b) = s.send_as(Some(&cookie), method.clone(), &path, body).await;
        assert_eq!(status, StatusCode::CONFLICT, "{method} {path}: {b}");
        assert_eq!(b["error"], UNREADABLE, "{method} {path}");
    }
    assert!(
        s.events_of(&sam.id).is_empty(),
        "no fallback to their own id"
    );
    assert_eq!(s.file_of(&sam.id, key, "answer.txt"), None);
    assert_eq!(
        s.file_of(&sam.id, "accusation-no-sql", "answers.toml"),
        None
    );

    // The library and other modules still work.
    let (status, list) = s
        .send_as(Some(&cookie), Method::GET, "/api/modules", None)
        .await;
    assert_eq!(status, StatusCode::OK, "{list}");
    let (status, _) = s
        .send_as(
            Some(&cookie),
            Method::GET,
            "/api/lessons/events/first",
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let (status, me) = s.send_as(Some(&cookie), Method::GET, "/api/me", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(me["event"]["id"], ev.id.as_str());
    assert_eq!(me["event"]["unreadable"], true);
    // The picker still lists them.
    let (status, users) = s
        .fac(Method::GET, "/api/facilitator/users?q=sam", None)
        .await;
    assert_eq!(status, StatusCode::OK, "{users}");
    assert_eq!(users[0]["live_event"]["id"], ev.id.as_str());
}

#[tokio::test]
async fn event_routes_not_mounted_in_local_role() {
    let data = tempfile::tempdir().unwrap();
    let shared = Arc::new(SharedModules::new(
        vec![module("tests/fixtures_events/events")],
        Vec::new(),
    ));
    let state = AppState::local(shared, data.path(), 4800).unwrap();
    let peer: std::net::SocketAddr = "127.0.0.1:50000".parse().unwrap();
    let app = app(state).layer(MockConnectInfo(peer));
    for (method, path, body) in [
        (Method::GET, "/api/event/status", None),
        (Method::POST, "/api/event/team", Some(json!({"team": "x"}))),
        (Method::GET, "/api/facilitator/users", None),
    ] {
        let mut req = Request::builder()
            .method(method.clone())
            .uri(path)
            .header("host", "127.0.0.1:4800")
            .header("origin", "http://127.0.0.1:4800");
        let req = match body {
            Some(b) => {
                req = req.header("content-type", "application/json");
                req.body(Body::from(b.to_string()))
            }
            None => req.body(Body::empty()),
        }
        .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let body: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        assert_eq!(status, StatusCode::NOT_FOUND, "{method} {path}");
        assert_eq!(body["error"], "no such endpoint", "{method} {path}");
    }
}
