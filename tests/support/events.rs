//! The test server the event tests share (Plan 2d): a server-role app on
//! a scratch data directory and a manual clock, with a facilitator, and
//! helpers to make, seat and walk events. Used by `tests/event_roster.rs`,
//! `tests/event_gate.rs` and `tests/event_test_mode.rs`, among others.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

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
use trainer::web::{app, AppState, SharedModules};

pub const LAN: &str = "192.168.1.22:8747";
pub const LAN_ORIGIN: &str = "http://192.168.1.22:8747";

/// The sandbox these tests share, on an ordinary folder.
#[cfg(feature = "sandbox")]
pub fn shared_sandbox() -> Arc<trainer::sandbox::Sandbox> {
    use std::sync::OnceLock;
    use trainer::sandbox::{Sandbox, SandboxConfig};
    static S: OnceLock<(Arc<Sandbox>, tempfile::TempDir)> = OnceLock::new();
    S.get_or_init(|| {
        crate::support::require_sqlite("the event sandbox tests");
        let scratch = tempfile::tempdir().unwrap();
        let mut cfg = SandboxConfig::new(crate::support::runtime_dir(), scratch.path());
        cfg.dev_scratch = true;
        (Sandbox::new(cfg).unwrap(), scratch)
    })
    .0
    .clone()
}

pub fn repo(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(path)
}

pub fn module(path: &str) -> Module {
    load_module(&repo(path)).expect("module loads")
}

pub struct Server {
    pub app: Router,
    pub state: AppState,
    pub clock: Arc<ManualClock>,
    pub log: Arc<Mutex<Vec<String>>>,
    pub fay: User,
    pub fay_cookie: String,
    _data: tempfile::TempDir,
}

/// One event made through the facilitator's routes: its id and tables.
pub struct Ev {
    pub id: String,
    pub teams: Vec<String>,
}

impl Ev {
    pub fn team_learner(&self, i: usize) -> String {
        format!("team:{}", self.teams[i])
    }
}

impl Server {
    pub fn with(setup: impl FnOnce(&mut AppState)) -> Self {
        let modules = vec![
            module("modules/case-0"),
            module("tests/fixtures_events/events"),
        ];
        Self::with_modules(modules, setup)
    }

    pub fn with_modules(modules: Vec<Module>, setup: impl FnOnce(&mut AppState)) -> Self {
        let data = tempfile::tempdir().unwrap();
        let config = ServerConfig {
            bind: "0.0.0.0:8747".parse().unwrap(),
            public_origins: vec![LAN_ORIGIN.parse().unwrap()],
            trusted_proxies: Vec::new(),
            cookie_secure: Default::default(),
            data_dir: data.path().to_path_buf(),
            modules_dir: Some(data.path().join("modules")),
            facilitator_course_scope: Default::default(),
            update_check_hours: trainer::server::DEFAULT_UPDATE_CHECK_HOURS,
            downloads_dir: None,
        };
        let clock = Arc::new(ManualClock::new(SystemTime::now()));
        let log = Arc::new(Mutex::new(Vec::new()));
        let sink = log.clone();
        let hooks = ServerHooks {
            clock: clock.clone(),
            log: Arc::new(move |line| sink.lock().unwrap().push(line)),
            ..ServerHooks::default()
        };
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

    pub fn new() -> Self {
        Self::with(|_| {})
    }

    pub fn server(&self) -> &trainer::server::ServerState {
        self.state.server.as_deref().unwrap()
    }

    pub fn user_with(&self, username: &str, roles: &[UserRole]) -> User {
        self.server()
            .accounts
            .create_user(username, &format!("{username} display"), None, roles)
            .unwrap()
    }

    pub fn learner(&self, username: &str) -> User {
        self.user_with(username, &[UserRole::Learner])
    }

    pub fn cookie(&self, user: &User) -> String {
        let (secret, _) = self.server().sessions.create(&user.id).unwrap();
        format!("{SESSION_COOKIE}={secret}")
    }

    pub async fn send_as(
        &self,
        cookie: Option<&str>,
        method: Method,
        path: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        send(&self.app, cookie, method, path, body).await
    }

    /// [`Server::send_as`] with a session.
    pub async fn send(
        &self,
        cookie: &str,
        method: Method,
        path: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        send(&self.app, Some(cookie), method, path, body).await
    }

    pub async fn fac(
        &self,
        method: Method,
        path: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let cookie = self.fay_cookie.clone();
        self.send_as(Some(&cookie), method, path, body).await
    }

    /// A draft event on `module` with `tables` tables and `settings` laid
    /// over the defaults.
    pub async fn event(&self, module: &str, tables: usize, settings: Value) -> Ev {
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

    pub async fn add(&self, ev: &Ev, body: Value) -> Value {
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

    pub async fn seat(&self, ev: &Ev, user: &User, team: Value) -> (StatusCode, Value) {
        self.fac(
            Method::PATCH,
            &format!("/api/facilitator/events/{}/members/{}", ev.id, user.id),
            Some(json!({ "team": team })),
        )
        .await
    }

    pub async fn go(&self, ev: &Ev, to: &str) {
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
    pub async fn running_case(&self, members: &[&User]) -> Ev {
        let ev = self.event("case-0", 2, json!({})).await;
        let ids: Vec<&str> = members.iter().map(|u| u.id.as_str()).collect();
        self.add(&ev, json!({"user_ids": ids, "team": ev.teams[0]}))
            .await;
        self.go(&ev, "lobby").await;
        self.go(&ev, "running").await;
        ev
    }

    pub fn events_of(&self, learner: &str) -> Vec<Event> {
        self.state.store.events_for(learner).unwrap()
    }

    pub fn file_of(&self, learner: &str, key: &str, name: &str) -> Option<String> {
        let set = self.state.modules.snapshot();
        let m = set.modules.iter().find(|m| m.id == "case-0").unwrap();
        let l = m.lesson(key).unwrap();
        self.server()
            .files
            .get(learner, "case-0", key, i64::from(l.revision), name)
            .unwrap()
            .map(|f| f.content)
    }

    /// Every event under `learner`, read by that exact id.
    pub fn events_by_id(&self, learner: &str) -> Vec<Event> {
        self.state
            .store
            .events_after(&[learner.to_string()], 0, 100_000)
            .unwrap()
            .events
    }

    /// `users` added to the event at table `table`.
    pub async fn seat_at(&self, ev: &Ev, users: &[&User], table: usize) {
        let ids: Vec<&str> = users.iter().map(|u| u.id.as_str()).collect();
        self.add(ev, json!({"user_ids": ids, "team": ev.teams[table]}))
            .await;
    }

    /// Walks a fresh event to `state` (`lobby` … `closed`).
    pub async fn reach(&self, ev: &Ev, state: &str) {
        let path: &[&str] = match state {
            "lobby" => &["lobby"],
            "running" => &["lobby", "running"],
            "paused" => &["lobby", "running", "paused"],
            "revealed" => &["lobby", "running", "revealed"],
            "closed" => &["lobby", "running", "revealed", "closed"],
            other => panic!("no state {other}"),
        };
        for to in path {
            self.go(ev, to).await;
        }
    }

    /// A case-0 event (play `02-without-sql`, gated `03-case-closed`, with
    /// `settings` over the defaults) with `members` at its first table, in
    /// `state`.
    pub async fn case_event(&self, members: &[&User], settings: Value, state: &str) -> Ev {
        let ev = self.event("case-0", 2, settings).await;
        self.seat_at(&ev, members, 0).await;
        self.reach(&ev, state).await;
        ev
    }

    /// The scratch `progress.db`, for a test that reads rows no route
    /// shows (Plan 2d.1: a deleted event's log rows).
    pub fn db_path(&self) -> PathBuf {
        self._data.path().join("progress.db")
    }

    pub fn clock_now(&self) -> SystemTime {
        use trainer::accounts::Clock;
        self.clock.now()
    }
}

pub fn dummy() -> User {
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

pub async fn send(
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

pub fn kinds(events: &[Event], key: &str) -> Vec<EventKind> {
    events
        .iter()
        .filter(|e| e.lesson_id.ends_with(&format!("/{key}")))
        .map(|e| e.kind)
        .collect()
}
