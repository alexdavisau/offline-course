//! Plan 2e Task 11: a paired local app gets the server's imported courses
//! and their updates only as downloaded modules (Plan 2a Task 10), so the
//! trust prompt asks before their code runs, once per version and server.
//!
//! The server is a real server role with a course store, served on an
//! ephemeral 127.0.0.1 port; its management routes are called in-process.
//! Imports are the neutral `greet` fixture course, whose first lesson is a
//! Python check.
#![cfg(feature = "local")]

#[path = "support/zips.rs"]
mod zips;

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;
use trainer::accounts::{SystemClock, User, UserRole};
use trainer::courses::vet::{Job, JobState};
use trainer::courses::CourseStore;
use trainer::progress::{EventKind, Learner};
use trainer::server::{CookieSecure, ServerConfig, ServerHooks};
use trainer::sync::client::SyncClient;
use trainer::web::auth::SESSION_COOKIE;
use trainer::web::sync_client::PROFILE_COOKIE;
use trainer::web::{app, AppState, LibrarySource, SharedModules};
use zips::*;

const HOST: &str = "192.168.1.22:8747";
const ORIGIN: &str = "http://192.168.1.22:8747";
const LOCAL_PORT: u16 = 4814;
const LOCAL_HOST: &str = "127.0.0.1:4814";
const LOCAL_ORIGIN: &str = "http://127.0.0.1:4814";
const CHECK: &str = "/api/lessons/greet/hello/check";

fn greet_zip(version: &str) -> Vec<u8> {
    zip_course("greet/", &versioned(course("greet"), version))
}

// ---------- the server ----------

struct Server {
    _tmp: tempfile::TempDir,
    state: AppState,
    /// The management routes, called in-process from the LAN.
    app: Router,
    /// Where the local app reaches it.
    url: String,
    admin: User,
}

impl Server {
    async fn start() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let data = tmp.path().join("data");
        let bundled = tmp.path().join("bundled");
        std::fs::create_dir_all(&data).unwrap();
        std::fs::create_dir_all(&bundled).unwrap();
        let store =
            Arc::new(CourseStore::open(&data.join("progress.db"), Arc::new(SystemClock)).unwrap());
        let (modules, _) = SharedModules::library(LibrarySource::Server {
            modules_dir: Some(bundled.clone()),
            data_dir: data.clone(),
            courses: store,
        });
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let config = ServerConfig {
            bind: addr,
            public_origins: vec![ORIGIN.parse().unwrap()],
            trusted_proxies: vec![],
            cookie_secure: CookieSecure::Auto,
            data_dir: data,
            modules_dir: Some(bundled),
            facilitator_course_scope: Default::default(),
            update_check_hours: trainer::server::DEFAULT_UPDATE_CHECK_HOURS,
            downloads_dir: None,
        };
        let hooks = ServerHooks {
            clock: Arc::new(SystemClock),
            log: Arc::new(|_| {}),
            ..ServerHooks::default()
        };
        let state = AppState::server_with(Arc::new(modules), config, hooks).unwrap();
        let service = app(state.clone()).into_make_service_with_connect_info::<SocketAddr>();
        tokio::spawn(async move { axum::serve(listener, service).await.unwrap() });
        let peer: SocketAddr = "192.168.1.50:50000".parse().unwrap();
        let admin = state
            .server
            .as_ref()
            .unwrap()
            .accounts
            .create_user("ada", "Ada", None, &[UserRole::Admin])
            .unwrap();
        Server {
            _tmp: tmp,
            app: app(state.clone()).layer(MockConnectInfo(peer)),
            state,
            url: format!("http://127.0.0.1:{}", addr.port()),
            admin,
        }
    }

    fn server(&self) -> &trainer::server::ServerState {
        self.state.server.as_deref().unwrap()
    }

    fn learner(&self, name: &str) -> User {
        self.server()
            .accounts
            .create_user(name, name, None, &[UserRole::Learner])
            .unwrap()
    }

    async fn manage(
        &self,
        method: Method,
        path: &str,
        content_type: &str,
        body: Vec<u8>,
    ) -> (StatusCode, Value) {
        let (secret, _) = self.server().sessions.create(&self.admin.id).unwrap();
        let req = Request::builder()
            .method(method)
            .uri(path)
            .header("host", HOST)
            .header("origin", ORIGIN)
            .header("cookie", format!("{SESSION_COOKIE}={secret}"))
            .header("content-type", content_type)
            .body(Body::from(body))
            .unwrap();
        let res = self.app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    /// Uploads `greet` at `version`, which installs it and makes it active.
    async fn import(&self, version: &str) {
        let (status, body) = self
            .manage(
                Method::POST,
                "/api/manage/courses/upload",
                "application/zip",
                greet_zip(version),
            )
            .await;
        assert_eq!(status, StatusCode::ACCEPTED, "{body}");
        let job: Job = self
            .server()
            .jobs
            .wait(body["job"].as_str().unwrap())
            .await
            .unwrap();
        assert_eq!(job.state, JobState::Done, "{job:#?}");
        assert_eq!(self.loaded().as_deref(), Some(version), "{job:#?}");
    }

    async fn activate(&self, version: &str) {
        let (status, body) = self
            .manage(
                Method::POST,
                "/api/manage/courses/greet/activate",
                "application/json",
                json!({ "version": version }).to_string().into_bytes(),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(self.loaded().as_deref(), Some(version));
    }

    async fn remove(&self) {
        let (status, body) = self
            .manage(
                Method::DELETE,
                "/api/manage/courses/greet",
                "application/json",
                Vec::new(),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(self.loaded(), None);
    }

    /// The version of `greet` the server has loaded.
    fn loaded(&self) -> Option<String> {
        self.state
            .modules
            .snapshot()
            .modules
            .iter()
            .find(|m| m.id == "greet")
            .map(|m| m.version.clone())
    }

    /// What `user`'s paired device gets from the server directly:
    /// `GET /api/sync/modules` and the bundle route for `version`.
    async fn device_view(&self, local: &Local, version: &str) -> (Vec<String>, StatusCode) {
        let st = local
            .client()
            .sync_store()
            .state(&local.who.id)
            .unwrap()
            .unwrap();
        let auth = trainer::sync::http::Auth::Bearer(st.device_token);
        let http = trainer::sync::http::Client::new().with_max_response(64 << 20);
        let (status, list) = http
            .request(
                hyper::Method::GET,
                &format!("{}/api/sync/modules", self.url),
                Some(&auth),
                None,
            )
            .await
            .unwrap();
        assert_eq!(status, StatusCode::OK, "{list}");
        let listed = list
            .as_array()
            .unwrap()
            .iter()
            .map(|m| format!("{}@{}", m["id"].as_str().unwrap(), m["version"]))
            .collect();
        let (bundle, _) = http
            .request(
                hyper::Method::GET,
                &format!("{}/api/sync/modules/greet/{version}", self.url),
                Some(&auth),
                None,
            )
            .await
            .unwrap();
        (listed, bundle)
    }
}

// ---------- the local app ----------

struct Local {
    app: Router,
    state: AppState,
    data: tempfile::TempDir,
    who: Learner,
}

impl Local {
    /// A local app with an empty modules folder and its own downloads, as
    /// `trainer local` runs it, paired to `server` as `user`.
    async fn paired(server: &Server, user: &User) -> Self {
        let data = tempfile::tempdir().unwrap();
        let dev = data.path().join("dev-modules");
        std::fs::create_dir_all(&dev).unwrap();
        let (modules, _) = SharedModules::library(LibrarySource::Local {
            modules_dir: dev,
            data_dir: Some(data.path().to_path_buf()),
        });
        let state = AppState::local(Arc::new(modules), data.path(), LOCAL_PORT, None).unwrap();
        let who = state.store.create_learner("Alex").unwrap();
        let local = Local {
            app: app(state.clone()),
            state,
            data,
            who,
        };
        let key = server.server().devices.new_pairing_key(&user.id).unwrap().0;
        local
            .client()
            .pair(&server.url, &key, &local.who, "test device")
            .await
            .unwrap();
        local
    }

    fn client(&self) -> &Arc<SyncClient> {
        self.state.sync.as_ref().unwrap()
    }

    async fn sync(&self) {
        self.client().sync_once(&self.who.id).await.unwrap();
    }

    async fn send(&self, method: &str, path: &str) -> (StatusCode, Value) {
        self.send_json(method, path, None).await
    }

    async fn send_json(
        &self,
        method: &str,
        path: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let req = Request::builder()
            .method(method)
            .uri(path)
            .header("host", LOCAL_HOST)
            .header("origin", LOCAL_ORIGIN)
            .header("cookie", format!("{PROFILE_COOKIE}={}", self.who.id));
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

    /// The library page's cards: `(id@version, remote)`.
    async fn cards(&self) -> Vec<(String, bool)> {
        let (status, v) = self.send("GET", "/api/modules").await;
        assert_eq!(status, StatusCode::OK, "{v}");
        v.as_array()
            .unwrap()
            .iter()
            .map(|m| {
                (
                    format!("{}@{}", m["id"].as_str().unwrap(), m["version"]),
                    m["remote"] == json!(true),
                )
            })
            .collect()
    }

    async fn download(&self, version: &str) -> (StatusCode, Value) {
        self.send(
            "POST",
            &format!("/api/sync-client/download/greet/{version}"),
        )
        .await
    }

    async fn check(&self) -> (StatusCode, Value) {
        self.send("POST", CHECK).await
    }

    async fn trust(&self, version: &str) -> (StatusCode, Value) {
        self.send("POST", &format!("/api/modules/greet/{version}/trust"))
            .await
    }

    fn downloaded(&self, version: &str) -> PathBuf {
        self.data.path().join(format!("modules/greet@{version}"))
    }

    fn attempts(&self) -> usize {
        self.state
            .store
            .events_for(&self.who.id)
            .unwrap()
            .iter()
            .filter(|e| e.kind == EventKind::Attempt && e.module_id == "greet")
            .count()
    }
}

/// The check asked for trust in `greet@version` from `server`, and ran
/// nothing.
fn asks(status: StatusCode, v: &Value, version: &str, server: &Server) {
    assert_eq!(status, StatusCode::CONFLICT, "{v}");
    assert_eq!(
        v["needs_trust"],
        json!({"id": "greet", "version": version, "title": "Greetings",
               "origin": server.url}),
        "{v}"
    );
}

/// The check ran: a verdict, not a question. The starter doesn't pass.
fn ran(status: StatusCode, v: &Value) {
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["passed"], json!(false), "{v}");
}

// ---------- tests ----------

/// Import, update and rollback on the server, as a paired local app sees
/// them: each new version is offered, downloads and asks for trust again;
/// a rollback leaves the higher version in place and offers nothing.
#[tokio::test(flavor = "multi_thread")]
async fn imported_course_and_its_update_reach_a_paired_local_app() {
    let server = Server::start().await;
    let sam = server.learner("sam");
    server.import("0.1.0").await;
    let local = Local::paired(&server, &sam).await;
    local.sync().await;

    // An imported course appears as a remote card and downloads.
    assert_eq!(local.cards().await, [("greet@\"0.1.0\"".into(), true)]);
    let (status, v) = local.download("0.1.0").await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert!(local.downloaded("0.1.0").join("module.toml").is_file());
    assert_eq!(local.cards().await, [("greet@\"0.1.0\"".into(), false)]);

    // Its first Python check asks for trust, once.
    let (status, v) = local.check().await;
    asks(status, &v, "0.1.0", &server);
    assert_eq!(local.attempts(), 0, "nothing ran before trust");
    let (status, v) = local.trust("0.1.0").await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let (status, v) = local.check().await;
    ran(status, &v);
    let (status, v) = local.check().await;
    ran(status, &v);
    assert_eq!(local.attempts(), 2);

    // The server activates 0.2.0: offered beside the copy here.
    server.import("0.2.0").await;
    local.sync().await;
    assert_eq!(
        local.cards().await,
        [
            ("greet@\"0.1.0\"".into(), false),
            ("greet@\"0.2.0\"".into(), true)
        ]
    );
    let (status, v) = local.download("0.2.0").await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(local.cards().await, [("greet@\"0.2.0\"".into(), false)]);
    // The new version asks again; trusting 0.1.0 was for 0.1.0 only.
    let (status, v) = local.check().await;
    asks(status, &v, "0.2.0", &server);
    assert_eq!(local.attempts(), 2);
    let (status, v) = local.trust("0.2.0").await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let (status, v) = local.check().await;
    ran(status, &v);

    // A rollback to 0.1.0 on the server: the local app keeps 0.2.0 and
    // isn't offered 0.1.0 (a known limit: it offers only higher versions).
    server.activate("0.1.0").await;
    local.sync().await;
    assert_eq!(
        server.device_view(&local, "0.1.0").await,
        (vec!["greet@\"0.1.0\"".to_string()], StatusCode::OK)
    );
    assert_eq!(local.cards().await, [("greet@\"0.2.0\"".into(), false)]);
    let (status, v) = local.download("0.1.0").await;
    assert_eq!(status, StatusCode::CONFLICT, "{v}");
    let (status, v) = local.check().await;
    ran(status, &v);
    assert!(local.downloaded("0.2.0").join("module.toml").is_file());
}

/// A course removed on the server stops being offered and its bundle is
/// 404, but the copy on the computer, its trust and its progress stay: the
/// library shows it as an ordinary downloaded course, and it still checks.
#[tokio::test(flavor = "multi_thread")]
async fn removed_course_stops_being_offered_and_the_local_copy_stays() {
    let server = Server::start().await;
    let sam = server.learner("sam");
    server.import("0.1.0").await;
    let local = Local::paired(&server, &sam).await;
    local.sync().await;
    assert_eq!(local.download("0.1.0").await.0, StatusCode::OK);
    assert_eq!(local.trust("0.1.0").await.0, StatusCode::OK);
    ran_check(&local).await;

    server.remove().await;
    local.sync().await;
    assert_eq!(
        server.device_view(&local, "0.1.0").await,
        (vec![], StatusCode::NOT_FOUND)
    );
    assert_eq!(local.cards().await, [("greet@\"0.1.0\"".into(), false)]);
    assert!(local.downloaded("0.1.0").join("module.toml").is_file());
    ran_check(&local).await;
    assert_eq!(local.attempts(), 2, "progress kept");
    let (status, v) = local.send("GET", "/api/lessons/greet/hello").await;
    assert_eq!(status, StatusCode::OK, "{v}");
}

async fn ran_check(local: &Local) {
    let (status, v) = local.check().await;
    ran(status, &v);
}

/// Visibility (Plan 2e Task 7) hides a course from the paired user: it is
/// no longer listed for their device and its bundle is 404, while the copy
/// already on the computer stays (a known limit). Pins both sides of the
/// `offered` seam in `src/web/sync.rs`: the list and the bundle.
#[tokio::test(flavor = "multi_thread")]
async fn hidden_course_stops_being_offered_and_the_local_copy_stays() {
    let server = Server::start().await;
    let sam = server.learner("sam");
    let kim = server.learner("kim");
    server.import("0.1.0").await;
    let local = Local::paired(&server, &sam).await;
    let other = Local::paired(&server, &kim).await;
    local.sync().await;
    assert_eq!(local.download("0.1.0").await.0, StatusCode::OK);

    hide_from(&server, &sam).await;
    local.sync().await;
    other.sync().await;
    assert_eq!(
        server.device_view(&local, "0.1.0").await,
        (vec![], StatusCode::NOT_FOUND)
    );
    assert_eq!(
        server.device_view(&other, "0.1.0").await,
        (vec!["greet@\"0.1.0\"".to_string()], StatusCode::OK),
        "still offered to someone it isn't hidden from"
    );
    assert_eq!(local.cards().await, [("greet@\"0.1.0\"".into(), false)]);
    assert!(local.downloaded("0.1.0").join("module.toml").is_file());
}

/// Hides `greet` from `user` alone.
async fn hide_from(server: &Server, user: &User) {
    let (status, body) = server
        .manage(
            Method::PUT,
            "/api/manage/courses/greet/visibility",
            "application/json",
            json!({"mode": "except", "targets": [{"user": user.id}]})
                .to_string()
                .into_bytes(),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["visibility"]["mode"], "except", "{body}");
}

/// Plan 10 Task 8 (Review Focus 1): the practice OS chosen in a paired
/// local app survives a round trip through a server that an older app
/// also saves to. The older app's save (only the keys it knows) merges on
/// the server, and whatever the server sends back, to an app of any
/// version, merges here: nothing a newer app stored is dropped.
#[tokio::test(flavor = "multi_thread")]
async fn practice_os_survives_an_older_apps_save_and_a_sync() {
    let server = Server::start().await;
    let sam = server.learner("sam");
    let local = Local::paired(&server, &sam).await;
    let (status, v) = local
        .send_json(
            "PUT",
            "/api/prefs",
            Some(json!({"practice_os": "windows", "other_computer": true})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    local.sync().await;
    let (on_server, _) = server.server().prefs.get(&sam.id).unwrap().unwrap();
    assert_eq!(on_server.practice_os.as_deref(), Some("windows"));
    assert!(on_server.other_computer);

    // An older app saves later, with only the keys it knows.
    let later = trainer::accounts::unix_seconds(std::time::SystemTime::now()) + 5;
    server
        .server()
        .prefs
        .set(
            &sam.id,
            &json!({"game": false, "editor_font_px": 18, "reduced_motion": null}),
            later,
        )
        .unwrap();
    let (on_server, _) = server.server().prefs.get(&sam.id).unwrap().unwrap();
    assert_eq!(on_server.practice_os.as_deref(), Some("windows"));
    assert_eq!(on_server.editor_font_px, Some(18));

    // This app takes the newer save and keeps its own choice.
    local.sync().await;
    let (_, got) = local.send("GET", "/api/prefs").await;
    assert_eq!(got["editor_font_px"], 18);
    assert_eq!(got["game"], false);
    assert_eq!(got["practice_os"], "windows");
    assert_eq!(got["other_computer"], true);
}
