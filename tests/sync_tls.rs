//! Device sync over HTTPS only (Plan 2f R1). A real server role is served
//! in-process on an ephemeral 127.0.0.1 port, behind a TLS front with a
//! test-only certificate for `trainer.test` (`tests/support/tls_front.rs`),
//! as the Cloudflare tunnel fronts the server. The local sync client
//! trusts only the test CA and dials the front for `trainer.test`. No
//! assertion message prints a pairing key or a device token.

#[path = "support/tls_front.rs"]
mod tls_front;

use std::net::SocketAddr;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tls_front::{sync_ca, tls_front, TlsFront, TLS_HOST};
use tower::ServiceExt;
use trainer::accounts::{User, UserRole};
use trainer::courses::https::{Connecting, Connector, Io, TlsConnector};
use trainer::module::load_modules;
use trainer::progress::{Event, EventKind, Learner};
use trainer::server::{CookieSecure, ServerConfig};
use trainer::sync::client::{SyncClient, SyncError, PAIR_AGAIN};
use trainer::sync::http::{Client, HTTP_REFUSED, REDIRECT_REFUSED};
use trainer::web::auth::SESSION_COOKIE;
use trainer::web::sync_client::PROFILE_COOKIE;
use trainer::web::{app, AppState, LibrarySource, SharedModules};

const MODULES: &str = "tests/fixtures_sync";
const HTTPS_ORIGIN: &str = "https://trainer.test";
/// The server's LAN origin, as on the build host: configuration only, never dialled.
const LAN_ORIGIN: &str = "http://192.0.2.22:8747";
/// Plain-http addresses the client must refuse. TEST-NET-1 and `.invalid`
/// can't reach a real host even if the rule regressed (and the plain
/// connector is a counting stub anyway).
const REFUSED_HTTP: [&str; 3] = [
    "http://192.0.2.22:8747",
    "http://198.51.100.7",
    "http://trainer.invalid",
];
/// The local app's port in its Host header; nothing is bound on it.
const LOCAL_PORT: u16 = 18811;
const LOCAL_HOST: &str = "127.0.0.1:18811";
const LOCAL_ORIGIN: &str = "http://127.0.0.1:18811";
const CODE: &str = "/api/lessons/sync/01-code";

fn modules() -> Arc<SharedModules> {
    let (loaded, errors) = load_modules(Path::new(MODULES));
    assert!(errors.is_empty(), "{errors:?}");
    Arc::new(SharedModules::new(loaded, errors))
}

fn now() -> i64 {
    trainer::accounts::unix_seconds(SystemTime::now())
}

fn event(learner: &str, device: &str, kind: EventKind, lesson: &str) -> Event {
    Event {
        event_id: uuid::Uuid::new_v4().to_string(),
        learner_id: learner.to_string(),
        device_id: device.to_string(),
        module_id: "sync".into(),
        module_version: "0.1.0".into(),
        lesson_id: format!("sync/{lesson}"),
        kind,
        detail: json!({"revision": 1}),
        at: now(),
    }
}

/// The trusted connector: the test CA, `trainer.test` dialled at `front`.
fn trusted(front: &TlsFront) -> Arc<dyn Connector> {
    Arc::new(
        TlsConnector::with_roots(sync_ca())
            .unwrap()
            .resolving(TLS_HOST, front.addr),
    )
}

/// Every text a failure shows: Display, Debug and, when given, a status.
fn assert_secret_free(what: &str, texts: &[String], secrets: &[&str]) {
    for t in texts {
        for s in secrets {
            assert!(!t.contains(s), "{what}: a secret leaked");
        }
        assert!(
            !t.to_ascii_lowercase().contains("authorization"),
            "{what}: {t}"
        );
    }
}

fn error_texts(e: &SyncError) -> Vec<String> {
    vec![format!("{e}"), format!("{e:?}")]
}

// ---------- the server ----------

struct Server {
    state: AppState,
    app: Router,
    /// The plain listener the TLS front forwards to.
    backend: SocketAddr,
    _data: tempfile::TempDir,
}

fn config(data: &Path, bind: SocketAddr, origins: &[&str]) -> ServerConfig {
    ServerConfig {
        bind,
        public_origins: origins.iter().map(|o| o.parse().unwrap()).collect(),
        trusted_proxies: vec![],
        cookie_secure: CookieSecure::Auto,
        data_dir: data.to_path_buf(),
        modules_dir: Some(MODULES.into()),
        facilitator_course_scope: Default::default(),
        update_check_hours: trainer::server::DEFAULT_UPDATE_CHECK_HOURS,
        downloads_dir: None,
    }
}

impl Server {
    /// A server whose public origins are `https://trainer.test` and the
    /// LAN address, as on the build host.
    async fn start() -> Self {
        Self::with_origins(&[HTTPS_ORIGIN, LAN_ORIGIN]).await
    }

    async fn with_origins(origins: &[&str]) -> Self {
        let data = tempfile::tempdir().unwrap();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let backend = listener.local_addr().unwrap();
        let state = AppState::server(modules(), config(data.path(), backend, origins)).unwrap();
        let service = app(state.clone()).into_make_service_with_connect_info::<SocketAddr>();
        tokio::spawn(async move {
            axum::serve(listener, service).await.unwrap();
        });
        Server {
            app: app(state.clone()),
            state,
            backend,
            _data: data,
        }
    }

    fn server(&self) -> &trainer::server::ServerState {
        self.state.server.as_deref().unwrap()
    }

    fn user(&self, name: &str) -> User {
        self.server()
            .accounts
            .create_user(name, name, None, &[UserRole::Learner])
            .unwrap()
    }

    fn key(&self, user: &User) -> String {
        self.server().devices.new_pairing_key(&user.id).unwrap().0
    }

    fn devices(&self, user: &User) -> Vec<trainer::accounts::devices::Device> {
        self.server().devices.list(&user.id).unwrap()
    }

    fn event_ids(&self, user: &User) -> Vec<String> {
        self.state
            .store
            .events_for(&user.id)
            .unwrap()
            .into_iter()
            .map(|e| e.event_id)
            .collect()
    }

    /// The account page's "Make a pairing key", in-process, as a browser
    /// at `origin` (`host` is its Host header).
    async fn pairing_key_route(&self, user: &User, host: &str, origin: &str) -> Value {
        let (secret, _) = self.server().sessions.create(&user.id).unwrap();
        let req = Request::builder()
            .method("POST")
            .uri("/api/account/pairing-keys")
            .header("host", host)
            .header("origin", origin)
            .header("cookie", format!("{SESSION_COOKIE}={secret}"))
            .body(Body::empty())
            .unwrap();
        let res = self.app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        serde_json::from_slice(&bytes).unwrap()
    }
}

// ---------- a local app ----------

struct Local {
    app: Router,
    state: AppState,
    data: tempfile::TempDir,
    /// Plain-TCP connections the sync client asked for: its plain
    /// connector refuses them all, so no test can dial a real host.
    plain_asked: Arc<AtomicUsize>,
}

impl Local {
    /// A local app with the `sync` module in its modules folder, whose
    /// sync client reaches `https://` origins through `connector`.
    fn new(connector: Arc<dyn Connector>) -> Self {
        Self::build(modules(), connector, tempfile::tempdir().unwrap())
    }

    /// A local app with an empty modules folder plus its own downloads.
    fn with_downloads(connector: Arc<dyn Connector>) -> Self {
        let data = tempfile::tempdir().unwrap();
        let dev = data.path().join("dev-modules");
        std::fs::create_dir_all(&dev).unwrap();
        let (modules, _) = SharedModules::library(LibrarySource::Local {
            modules_dir: dev,
            data_dir: Some(data.path().to_path_buf()),
        });
        Self::build(Arc::new(modules), connector, data)
    }

    fn build(
        modules: Arc<SharedModules>,
        connector: Arc<dyn Connector>,
        data: tempfile::TempDir,
    ) -> Self {
        let mut state = AppState::local(modules, data.path(), LOCAL_PORT, None).unwrap();
        let client = SyncClient::open(
            &data.path().join("progress.db"),
            state.store.clone(),
            state.workspace.clone(),
            state.modules.clone(),
            &state.device_id,
        )
        .unwrap();
        let plain_asked = Arc::new(AtomicUsize::new(0));
        let http = Client::new()
            .with_connector(connector)
            .with_plain_connector(Arc::new(Refusing(plain_asked.clone())));
        state.sync = Some(Arc::new(client.with_http(http)));
        Local {
            app: app(state.clone()),
            state,
            data,
            plain_asked,
        }
    }

    fn client(&self) -> &Arc<SyncClient> {
        self.state.sync.as_ref().unwrap()
    }

    fn profile(&self, name: &str) -> Learner {
        self.state.store.create_learner(name).unwrap()
    }

    fn record(&self, who: &Learner, kind: EventKind, lesson: &str) -> Event {
        let e = event(&who.id, &self.state.device_id, kind, lesson);
        assert!(self.state.store.append(&e).unwrap());
        e
    }

    fn event_ids(&self, who: &Learner) -> Vec<String> {
        self.state
            .store
            .events_for(&who.id)
            .unwrap()
            .into_iter()
            .map(|e| e.event_id)
            .collect()
    }

    fn read_work(&self, who: &Learner, name: &str) -> Option<String> {
        let p = self
            .data
            .path()
            .join("work")
            .join(&who.id)
            .join("sync")
            .join("01-code")
            .join(name);
        std::fs::read_to_string(p).ok()
    }

    async fn send(
        &self,
        method: &str,
        path: &str,
        who: &Learner,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let req = Request::builder()
            .method(method)
            .uri(path)
            .header("host", LOCAL_HOST)
            .header("origin", LOCAL_ORIGIN)
            .header("cookie", format!("{PROFILE_COOKIE}={}", who.id));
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

    async fn status(&self, who: &Learner) -> Value {
        let (status, v) = self.send("GET", "/api/sync-client/status", who, None).await;
        assert_eq!(status, StatusCode::OK, "{v}");
        v
    }
}

/// A listener that only counts the connections it accepts.
async fn counting_listener() -> (SocketAddr, Arc<AtomicUsize>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let count = Arc::new(AtomicUsize::new(0));
    let c = count.clone();
    tokio::spawn(async move {
        while let Ok((s, _)) = listener.accept().await {
            c.fetch_add(1, Ordering::SeqCst);
            drop(s);
        }
    });
    (addr, count)
}

/// A connector that records every host it is asked for and dials `addr`.
struct Recording {
    addr: SocketAddr,
    asked: Arc<AtomicUsize>,
}

impl Connector for Recording {
    fn connect(&self, _host: &str, _port: u16) -> Connecting {
        self.asked.fetch_add(1, Ordering::SeqCst);
        let addr = self.addr;
        Box::pin(async move {
            let s = tokio::net::TcpStream::connect(addr).await?;
            Ok(Box::new(s) as Box<dyn Io>)
        })
    }
}

/// A plain connector that counts and refuses every connection.
struct Refusing(Arc<AtomicUsize>);

impl Connector for Refusing {
    fn connect(&self, _host: &str, _port: u16) -> Connecting {
        self.0.fetch_add(1, Ordering::SeqCst);
        Box::pin(async {
            Err(std::io::Error::new(
                std::io::ErrorKind::ConnectionRefused,
                "plain TCP is refused in these tests",
            ))
        })
    }

    fn default_port(&self) -> u16 {
        80
    }
}

// ---------- the scenarios (each also checked for secrets) ----------

/// An untrusted certificate: the production trust store doesn't know the
/// test CA. Returns the error and whether the server got a request.
async fn untrusted(server: &Server, user: &User) -> (SyncError, usize, String) {
    let front = tls_front(server.backend).await;
    let local = Local::new(Arc::new(
        TlsConnector::webpki().resolving(TLS_HOST, front.addr),
    ));
    let me = local.profile("Alex");
    let key = server.key(user);
    let e = local
        .client()
        .pair(HTTPS_ORIGIN, &key, &me, "test device")
        .await
        .unwrap_err();
    (e, front.forwarded(), key)
}

/// A trusted certificate for another name: `other.test` is dialled at the
/// front, which serves `trainer.test`.
async fn wrong_host(server: &Server, user: &User) -> (SyncError, usize, String) {
    let front = tls_front(server.backend).await;
    let local = Local::new(Arc::new(
        TlsConnector::with_roots(sync_ca())
            .unwrap()
            .resolving("other.test", front.addr),
    ));
    let me = local.profile("Alex");
    let key = server.key(user);
    let e = local
        .client()
        .pair("https://other.test", &key, &me, "test device")
        .await
        .unwrap_err();
    (e, front.forwarded(), key)
}

/// A stub behind the TLS front answering every request with a 301 to the
/// plain-http address. Returns the error and the requests the stub saw.
async fn redirected() -> (SyncError, usize) {
    use axum::routing::any;
    let hits = Arc::new(AtomicUsize::new(0));
    let seen = hits.clone();
    let router = Router::new().fallback(any(move || {
        let seen = seen.clone();
        async move {
            seen.fetch_add(1, Ordering::SeqCst);
            (
                StatusCode::MOVED_PERMANENTLY,
                [("location", "http://trainer.test/api/sync/pair")],
                "",
            )
        }
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let backend = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, router).await.unwrap();
    });
    let front = tls_front(backend).await;
    let local = Local::new(trusted(&front));
    let me = local.profile("Alex");
    let e = local
        .client()
        .pair(HTTPS_ORIGIN, "ABCDE-FGHJK", &me, "test device")
        .await
        .unwrap_err();
    (e, hits.load(Ordering::SeqCst))
}

/// A pairing stored before R1 with a LAN `http://` address and a token.
fn seed_http_pairing(local: &Local, who: &Learner, token: &str) {
    assert!(local
        .client()
        .sync_store()
        .add(&who.id, "http://192.0.2.1:8747", "u-old", "Alex", token)
        .unwrap());
}

// ---------- tests ----------

#[tokio::test(flavor = "multi_thread")]
async fn pair_push_pull_modules_download_unpair_over_tls() {
    let server = Server::start().await;
    let alex = server.user("alex");
    let front = tls_front(server.backend).await;

    // Pair the laptop through the https origin.
    let laptop = Local::new(trusted(&front));
    let me = laptop.profile("Alex");
    let info = laptop
        .client()
        .pair(HTTPS_ORIGIN, &server.key(&alex), &me, "laptop")
        .await
        .unwrap();
    assert_eq!(info.server_url, HTTPS_ORIGIN);
    let st = laptop.client().sync_store().state(&me.id).unwrap().unwrap();
    assert_eq!(st.server_url, "https://trainer.test");

    // Push one event and one file.
    let mine = laptop.record(&me, EventKind::Passed, "02-answer");
    let (status, v) = laptop
        .send(
            "PUT",
            &format!("{CODE}/files/main.py"),
            &me,
            Some(json!({"content": "print(\"over tls\")\n"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let report = laptop.client().sync_once(&me.id).await.unwrap();
    assert!(report.pushed_events >= 1, "{report:?}");
    assert_eq!(report.pushed_files, 1, "{report:?}");
    assert!(server.event_ids(&alex).contains(&mine.event_id));
    assert_eq!(laptop.status(&me).await["state"], "online");

    // A second computer, with no modules of its own, pulls them.
    let desk = Local::with_downloads(trusted(&front));
    let her = desk.profile("Alex at the desk");
    desk.client()
        .pair(HTTPS_ORIGIN, &server.key(&alex), &her, "desk")
        .await
        .unwrap();
    desk.client().sync_once(&her.id).await.unwrap();
    assert!(desk.event_ids(&her).contains(&mine.event_id));

    // The module list came over TLS; download one.
    let offered = desk.client().offered(&her.id);
    assert!(
        offered
            .iter()
            .any(|m| m.id == "sync" && m.version == "0.1.0"),
        "{offered:?}"
    );
    let path = desk
        .client()
        .download(&her.id, "sync", "0.1.0")
        .await
        .unwrap();
    assert!(path.join("module.toml").exists());
    // The file that waited for its module is in place.
    assert_eq!(
        desk.read_work(&her, "main.py").as_deref(),
        Some("print(\"over tls\")\n")
    );

    // Unpair the laptop: the server hears and revokes it.
    assert!(laptop.client().unpair(&me.id).await.unwrap());
    let devices = server.devices(&alex);
    let gone = devices
        .iter()
        .find(|d| d.client_device_id == laptop.state.device_id)
        .unwrap();
    assert!(gone.revoked, "{devices:?}");
    assert!(front.forwarded() > 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn untrusted_certificate_refused() {
    let server = Server::start().await;
    let alex = server.user("alex");
    let (e, forwarded, key) = untrusted(&server, &alex).await;
    assert!(e.is_offline(), "{e}");
    assert_eq!(forwarded, 0, "no HTTP request reached the server");
    // The key was never spent.
    assert!(server.server().devices.consume_key(&key).unwrap().is_some());
    assert!(server.devices(&alex).is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn wrong_hostname_refused() {
    let server = Server::start().await;
    let alex = server.user("alex");
    let (e, forwarded, key) = wrong_host(&server, &alex).await;
    assert!(e.is_offline(), "{e}");
    assert_eq!(forwarded, 0, "no HTTP request reached the server");
    assert!(server.server().devices.consume_key(&key).unwrap().is_some());
    assert!(server.devices(&alex).is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn http_lan_address_refused_before_connecting() {
    let (addr, accepted) = counting_listener().await;
    let asked = Arc::new(AtomicUsize::new(0));
    let local = Local::new(Arc::new(Recording {
        addr,
        asked: asked.clone(),
    }));
    let me = local.profile("Alex");
    for url in REFUSED_HTTP {
        let started = Instant::now();
        match local
            .client()
            .pair(url, "ABCDE-FGHJK", &me, "test device")
            .await
        {
            Err(SyncError::BadUrl(m)) => assert_eq!(m, HTTP_REFUSED, "{url}"),
            other => panic!("{url}: {other:?}"),
        }
        assert!(started.elapsed() < Duration::from_millis(500), "{url}");
    }
    // Through the local app's route too.
    let (status, v) = local
        .send(
            "POST",
            "/api/sync-client/pair",
            &me,
            Some(json!({"server_url": REFUSED_HTTP[0], "key": "ABCDE-FGHJK"})),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(v["error"], HTTP_REFUSED);
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(accepted.load(Ordering::SeqCst), 0);
    assert_eq!(asked.load(Ordering::SeqCst), 0);
    assert_eq!(local.plain_asked.load(Ordering::SeqCst), 0);
    assert_eq!(local.status(&me).await["state"], "unpaired");
}

#[tokio::test(flavor = "multi_thread")]
async fn redirect_refused_not_followed() {
    let (e, hits) = redirected().await;
    match &e {
        SyncError::Refused(_, m) => assert_eq!(m, REDIRECT_REFUSED),
        other => panic!("{other:?}"),
    }
    assert_eq!(e.to_string(), REDIRECT_REFUSED);
    assert_eq!(hits, 1, "the redirect was not followed");
}

#[tokio::test(flavor = "multi_thread")]
async fn https_pairing_cannot_be_repointed_to_http() {
    let server = Server::start().await;
    let alex = server.user("alex");
    let front = tls_front(server.backend).await;
    let local = Local::new(trusted(&front));
    let me = local.profile("Alex");
    local
        .client()
        .pair(HTTPS_ORIGIN, &server.key(&alex), &me, "laptop")
        .await
        .unwrap();
    let loopback = format!("http://127.0.0.1:{}", server.backend.port());
    match local
        .client()
        .pair(&loopback, &server.key(&alex), &me, "laptop")
        .await
    {
        Err(SyncError::AlreadyPaired) => {}
        other => panic!("{other:?}"),
    }
    let status = local.status(&me).await;
    assert_eq!(status["server_url"], HTTPS_ORIGIN, "{status}");
    assert_eq!(server.devices(&alex).len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn stored_http_pairing_needs_repair_and_sends_nothing() {
    let (addr, accepted) = counting_listener().await;
    let asked = Arc::new(AtomicUsize::new(0));
    let local = Local::new(Arc::new(Recording {
        addr,
        asked: asked.clone(),
    }));
    let me = local.profile("Alex");
    let kept = local.record(&me, EventKind::Passed, "02-answer");
    let token = "tok-old-lan-secret";
    seed_http_pairing(&local, &me, token);

    let status = local.status(&me).await;
    assert_eq!(status["state"], "repair", "{status}");
    assert_eq!(status["error"], PAIR_AGAIN);
    assert_eq!(status["server_url"], "http://192.0.2.1:8747");

    let started = Instant::now();
    let e = local.client().sync_once(&me.id).await.unwrap_err();
    assert!(started.elapsed() < Duration::from_secs(1));
    match &e {
        SyncError::Refused(_, m) => assert_eq!(m, PAIR_AGAIN),
        other => panic!("{other:?}"),
    }
    // "Sync now" answers the repair status, not an error.
    let (code, v) = local.send("POST", "/api/sync-client/now", &me, None).await;
    assert_eq!(code, StatusCode::OK, "{v}");
    assert_eq!(v["state"], "repair");
    // Downloading is refused the same way.
    let started = Instant::now();
    let e = local
        .client()
        .download(&me.id, "other", "1.0.0")
        .await
        .unwrap_err();
    assert!(started.elapsed() < Duration::from_secs(1));
    assert!(e.to_string().contains(PAIR_AGAIN), "{e}");
    // The library's Download button reads the route's error: "pair again".
    let (code, v) = local
        .send("POST", "/api/sync-client/download/other/1.0.0", &me, None)
        .await;
    assert_eq!(code, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert_eq!(v["error"], PAIR_AGAIN);

    let started = Instant::now();
    assert!(!local.client().unpair(&me.id).await.unwrap());
    assert!(started.elapsed() < Duration::from_secs(1));
    assert!(local.client().sync_store().state(&me.id).unwrap().is_none());
    assert!(local.event_ids(&me).contains(&kept.event_id));
    assert_eq!(local.status(&me).await["state"], "unpaired");
    assert_eq!(accepted.load(Ordering::SeqCst), 0);
    assert_eq!(asked.load(Ordering::SeqCst), 0);
    assert_eq!(local.plain_asked.load(Ordering::SeqCst), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn pair_url_prefers_https() {
    // The LAN address is listed first; https still wins.
    let server = Server::with_origins(&[LAN_ORIGIN, HTTPS_ORIGIN]).await;
    let alex = server.user("alex");
    let v = server
        .pairing_key_route(&alex, "192.0.2.22:8747", LAN_ORIGIN)
        .await;
    assert_eq!(v["pair_url"], HTTPS_ORIGIN, "{}", v["pair_url"]);

    // http only: the loopback origin (development), never the LAN one.
    let server = Server::with_origins(&[LAN_ORIGIN, "http://127.0.0.1:18812"]).await;
    let alex = server.user("alex");
    let v = server
        .pairing_key_route(&alex, "192.0.2.22:8747", LAN_ORIGIN)
        .await;
    assert_eq!(v["pair_url"], "http://127.0.0.1:18812", "{}", v["pair_url"]);

    // LAN http only: nothing a computer could pair with.
    let server = Server::with_origins(&[LAN_ORIGIN]).await;
    let alex = server.user("alex");
    let v = server
        .pairing_key_route(&alex, "192.0.2.22:8747", LAN_ORIGIN)
        .await;
    assert!(v["pair_url"].is_null(), "{}", v["pair_url"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn errors_and_status_never_carry_secrets() {
    let server = Server::start().await;
    let alex = server.user("alex");

    let (e, _, key) = untrusted(&server, &alex).await;
    assert_secret_free("untrusted", &error_texts(&e), &[&key]);
    let (e, _, key) = wrong_host(&server, &alex).await;
    assert_secret_free("wrong host", &error_texts(&e), &[&key]);
    let (e, _) = redirected().await;
    assert_secret_free("redirect", &error_texts(&e), &["ABCDE-FGHJK"]);

    let local = Local::new(Arc::new(TlsConnector::webpki()));
    let me = local.profile("Alex");
    let e = local
        .client()
        .pair(REFUSED_HTTP[0], "ABCDE-FGHJK", &me, "test device")
        .await
        .unwrap_err();
    assert_secret_free("lan http", &error_texts(&e), &["ABCDE-FGHJK"]);

    let token = "tok-old-lan-secret";
    seed_http_pairing(&local, &me, token);
    let status = local.status(&me).await.to_string();
    let e = local.client().sync_once(&me.id).await.unwrap_err();
    let after = local.status(&me).await.to_string();
    let mut texts = error_texts(&e);
    texts.extend([status, after]);
    assert_secret_free("repair", &texts, &[token]);
    let d = local
        .client()
        .download(&me.id, "other", "1.0.0")
        .await
        .unwrap_err();
    assert_secret_free(
        "repair download",
        &[format!("{d}"), format!("{d:?}")],
        &[token],
    );

    // A paired https status, and its sync's failure once the front is gone.
    let front = tls_front(server.backend).await;
    let local = Local::new(trusted(&front));
    let me = local.profile("Alex");
    let key = server.key(&alex);
    local
        .client()
        .pair(HTTPS_ORIGIN, &key, &me, "laptop")
        .await
        .unwrap();
    let token = local
        .client()
        .sync_store()
        .state(&me.id)
        .unwrap()
        .unwrap()
        .device_token;
    let status = local.status(&me).await.to_string();
    let st = format!(
        "{:?}",
        local.client().sync_store().state(&me.id).unwrap().unwrap()
    );
    assert_secret_free("paired status", &[status, st], &[&token, &key]);
}
