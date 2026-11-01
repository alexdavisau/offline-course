//! The local sync client against a real server role, served in-process on
//! an ephemeral 127.0.0.1 port (design §3.4, §3.11). Each local app is an
//! `AppState::local` in its own temp dir. No assertion message prints a
//! pairing key or a device token.

use std::collections::BTreeSet;
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;
use trainer::accounts::prefs::Prefs;
use trainer::accounts::{User, UserRole};
use trainer::module::load_modules;
use trainer::progress::{Event, EventKind, Learner};
use trainer::server::{CookieSecure, ServerConfig};
use trainer::sync::client::{SyncClient, SyncError, CLOCK_MESSAGE};
use trainer::sync::http::{Auth, Client, HttpError, HTTP_REFUSED};
use trainer::web::sync_client::PROFILE_COOKIE;
use trainer::web::{app, AppState, LibrarySource, SharedModules};

const MODULES: &str = "tests/fixtures_sync";
const STORY_FIXTURE: &str = "tests/fixtures_story/basic";
const LOCAL_PORT: u16 = 4812;
const LOCAL_HOST: &str = "127.0.0.1:4812";
const LOCAL_ORIGIN: &str = "http://127.0.0.1:4812";
const CODE: &str = "/api/lessons/sync/01-code";

fn modules_in(dir: &str) -> Arc<SharedModules> {
    let (loaded, errors) = load_modules(Path::new(dir));
    assert!(errors.is_empty(), "{errors:?}");
    Arc::new(SharedModules::new(loaded, errors))
}

fn now() -> i64 {
    trainer::accounts::unix_seconds(SystemTime::now())
}

fn event(learner: &str, device: &str, kind: EventKind, lesson: &str) -> Event {
    let detail = match kind {
        EventKind::Attempt => json!({"passed": false, "failures": ["not yet"]}),
        _ => json!({"revision": 1}),
    };
    Event {
        event_id: uuid::Uuid::new_v4().to_string(),
        learner_id: learner.to_string(),
        device_id: device.to_string(),
        module_id: "sync".into(),
        module_version: "0.1.0".into(),
        lesson_id: format!("sync/{lesson}"),
        kind,
        detail,
        at: now(),
    }
}

fn ids(events: &[Event]) -> BTreeSet<String> {
    events.iter().map(|e| e.event_id.clone()).collect()
}

// ---------- the server ----------

struct Server {
    state: AppState,
    port: u16,
    url: String,
    task: Option<tokio::task::JoinHandle<()>>,
    data: tempfile::TempDir,
}

fn serve(state: AppState, listener: tokio::net::TcpListener) -> tokio::task::JoinHandle<()> {
    let service = app(state).into_make_service_with_connect_info::<SocketAddr>();
    tokio::spawn(async move {
        axum::serve(listener, service).await.unwrap();
    })
}

impl Server {
    async fn start() -> Self {
        Self::start_in(MODULES).await
    }

    /// A server whose modules folder is `dir`.
    async fn start_in(dir: &str) -> Self {
        let data = tempfile::tempdir().unwrap();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let config = ServerConfig {
            bind: addr,
            public_origins: vec!["http://192.168.1.22:8747".parse().unwrap()],
            trusted_proxies: vec![],
            cookie_secure: CookieSecure::Auto,
            data_dir: data.path().to_path_buf(),
            modules_dir: Some(dir.into()),
            facilitator_course_scope: Default::default(),
            update_check_hours: trainer::server::DEFAULT_UPDATE_CHECK_HOURS,
            downloads_dir: None,
        };
        let state = AppState::server(modules_in(dir), config).unwrap();
        let task = Some(serve(state.clone(), listener));
        Server {
            state,
            port: addr.port(),
            url: format!("http://127.0.0.1:{}", addr.port()),
            task,
            data,
        }
    }

    /// Stops answering: the port is closed until [`restart`](Self::restart).
    async fn stop(&mut self) {
        if let Some(t) = self.task.take() {
            t.abort();
            let _ = t.await;
        }
    }

    /// Answers again on the same port. Another test can bind the port while
    /// this server is stopped, so binding is retried for up to 2 s.
    async fn restart(&mut self) {
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(2);
        let listener = loop {
            match tokio::net::TcpListener::bind(("127.0.0.1", self.port)).await {
                Ok(l) => break l,
                Err(_) if tokio::time::Instant::now() < deadline => {
                    tokio::time::sleep(std::time::Duration::from_millis(50)).await
                }
                Err(e) => panic!("port {} taken by another test: {e}", self.port),
            }
        };
        self.task = Some(serve(self.state.clone(), listener));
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

    /// An event recorded in the server's own pages (as the iPhone does).
    fn record(&self, user: &User, kind: EventKind, lesson: &str) -> Event {
        let e = event(&user.id, &self.state.device_id, kind, lesson);
        assert!(self.state.store.append(&e).unwrap());
        e
    }

    fn event_ids(&self, user: &User) -> BTreeSet<String> {
        ids(&self.state.store.events_for(&user.id).unwrap())
    }
}

// ---------- a local app ----------

struct Local {
    app: Router,
    state: AppState,
    data: tempfile::TempDir,
}

impl Local {
    fn new() -> Self {
        Self::new_in(MODULES)
    }

    /// A local app whose modules folder is `dir`.
    fn new_in(dir: &str) -> Self {
        let data = tempfile::tempdir().unwrap();
        let state = AppState::local(modules_in(dir), data.path(), LOCAL_PORT, None).unwrap();
        Local {
            app: app(state.clone()),
            state,
            data,
        }
    }

    /// A local app whose library is an empty modules folder plus its own
    /// downloads (`{data}/modules`), as `trainer local` runs it.
    fn with_downloads() -> Self {
        let data = tempfile::tempdir().unwrap();
        let dev = data.path().join("dev-modules");
        std::fs::create_dir_all(&dev).unwrap();
        let (modules, _) = SharedModules::library(LibrarySource::Local {
            modules_dir: dev,
            data_dir: Some(data.path().to_path_buf()),
        });
        let state = AppState::local(Arc::new(modules), data.path(), LOCAL_PORT, None).unwrap();
        Local {
            app: app(state.clone()),
            state,
            data,
        }
    }

    fn client(&self) -> &Arc<SyncClient> {
        self.state.sync.as_ref().unwrap()
    }

    fn profile(&self, name: &str) -> Learner {
        self.state.store.create_learner(name).unwrap()
    }

    async fn pair(&self, server: &Server, user: &User, who: &Learner) {
        self.client()
            .pair(&server.url, &server.key(user), who, "test device")
            .await
            .unwrap();
    }

    async fn sync(&self, who: &Learner) -> trainer::sync::client::SyncReport {
        self.client().sync_once(&who.id).await.unwrap()
    }

    fn record(&self, who: &Learner, kind: EventKind, lesson: &str) -> Event {
        let e = event(&who.id, &self.state.device_id, kind, lesson);
        assert!(self.state.store.append(&e).unwrap());
        e
    }

    fn event_ids(&self, who: &Learner) -> BTreeSet<String> {
        ids(&self.state.store.events_for(&who.id).unwrap())
    }

    fn work_file(&self, who: &Learner, name: &str) -> std::path::PathBuf {
        self.data
            .path()
            .join("work")
            .join(&who.id)
            .join("sync")
            .join("01-code")
            .join(name)
    }

    fn read_work(&self, who: &Learner, name: &str) -> Option<String> {
        std::fs::read_to_string(self.work_file(who, name)).ok()
    }

    /// A request as the local frontend sends it (`origin`), or without an
    /// Origin header, for the profile `cookie` names.
    async fn send(
        &self,
        method: &str,
        path: &str,
        profile: Option<&Learner>,
        origin: bool,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let mut req = Request::builder()
            .method(method)
            .uri(path)
            .header("host", LOCAL_HOST);
        if origin {
            req = req.header("origin", LOCAL_ORIGIN);
        }
        if let Some(p) = profile {
            req = req.header("cookie", format!("{PROFILE_COOKIE}={}", p.id));
        }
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

    async fn save(&self, who: &Learner, name: &str, content: &str) {
        let (status, v) = self
            .send(
                "PUT",
                &format!("{CODE}/files/{name}"),
                Some(who),
                true,
                Some(json!({ "content": content })),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{v}");
    }

    /// Back-dates (or forward-dates) a working file's modification time.
    fn touch(&self, who: &Learner, name: &str, at: SystemTime) {
        std::fs::File::options()
            .write(true)
            .open(self.work_file(who, name))
            .unwrap()
            .set_modified(at)
            .unwrap();
    }
}

// ---------- tests ----------

#[tokio::test(flavor = "multi_thread")]
async fn pair_then_round_trip_events_both_ways() {
    let server = Server::start().await;
    let alex = server.user("alex");
    let local = Local::new();
    let me = local.profile("Alex");

    let (status, v) = local
        .send(
            "POST",
            "/api/sync-client/pair",
            None,
            true,
            Some(json!({"server_url": server.url, "key": server.key(&alex)})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["state"], "online", "{v}");
    assert_eq!(v["user"], "alex");
    assert_eq!(v["server_url"], server.url);
    assert!(v.get("device_token").is_none() && !v.to_string().contains("token"));

    let mine = local.record(&me, EventKind::Passed, "02-answer");
    let theirs = server.record(&alex, EventKind::Hinted, "01-code");
    let (status, v) = local
        .send("POST", "/api/sync-client/now", None, true, None)
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["state"], "online", "{v}");
    assert_eq!(v["queued"], 0, "{v}");
    assert!(v["last_ok_at"].as_i64().is_some(), "{v}");

    assert!(server.event_ids(&alex).contains(&mine.event_id));
    assert!(local.event_ids(&me).contains(&theirs.event_id));
    // The link event went up too: both sides now see one learner.
    assert_eq!(server.event_ids(&alex), local.event_ids(&me));
    let (_, status) = local
        .send("GET", "/api/sync-client/status", None, false, None)
        .await;
    assert_eq!(status["state"], "online");
}

/// A small seeded generator, so a failing run can be replayed.
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

const KINDS: [EventKind; 4] = [
    EventKind::Passed,
    EventKind::Attempt,
    EventKind::Hinted,
    EventKind::Revealed,
];

fn random_events(rng: &mut Rng, mut record: impl FnMut(EventKind, &str) -> Event) -> Vec<Event> {
    (0..rng.below(6) + 1)
        .map(|_| {
            let kind = KINDS[rng.below(4) as usize];
            let lesson = ["01-code", "02-answer"][rng.below(2) as usize];
            record(kind, lesson)
        })
        .collect()
}

/// One device's sync, with a fault injected in place of a clean finish:
/// the push cursor lost after the push (a crash before it was saved), the
/// pull cursors lost (the next pull delivers everything again), or the
/// whole sync delivered twice.
async fn sync_with_fault(local: &Local, who: &Learner, fault: u64) {
    let store = local.client().sync_store();
    let before = store.state(&who.id).unwrap().unwrap();
    local.sync(who).await;
    match fault {
        1 => store.set_pushed_seq(&who.id, before.pushed_seq).unwrap(),
        2 => store
            .set_cursors(&who.id, before.events_after, before.files_after)
            .unwrap(),
        3 => {
            local.sync(who).await;
        }
        _ => {}
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn two_devices_offline_round_trip_no_lost_events() {
    for seed in 1..=50u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut server = Server::start().await;
        let alex = server.user("alex");
        let (a, b) = (Local::new(), Local::new());
        let (pa, pb) = (a.profile("Alex"), b.profile("Alex on the laptop"));
        a.pair(&server, &alex, &pa).await;
        b.pair(&server, &alex, &pb).await;
        let mut written = BTreeSet::new();
        for e in a.state.store.events_for(&pa.id).unwrap() {
            written.insert(e.event_id);
        }
        for e in b.state.store.events_for(&pb.id).unwrap() {
            written.insert(e.event_id);
        }
        a.sync(&pa).await;
        b.sync(&pb).await;

        // Offline: everyone records; the devices can't reach the server.
        server.stop().await;
        for e in random_events(&mut rng, |k, l| a.record(&pa, k, l)) {
            written.insert(e.event_id);
        }
        for e in random_events(&mut rng, |k, l| b.record(&pb, k, l)) {
            written.insert(e.event_id);
        }
        for e in random_events(&mut rng, |k, l| server.record(&alex, k, l)) {
            written.insert(e.event_id);
        }
        match a.client().sync_once(&pa.id).await {
            Err(e) => assert!(e.is_offline(), "seed {seed}: {e}"),
            Ok(r) => panic!("seed {seed}: synced with the server stopped: {r:?}"),
        }
        let (_, status) = a
            .send("GET", "/api/sync-client/status", None, false, None)
            .await;
        assert_eq!(status["state"], "offline", "seed {seed}");
        assert!(status["queued"].as_u64().unwrap() > 0, "seed {seed}");

        // Back online, in a random order, with faults and duplicates.
        server.restart().await;
        for _ in 0..rng.below(6) + 2 {
            let fault = rng.below(4);
            if rng.below(2) == 0 {
                sync_with_fault(&a, &pa, fault).await;
            } else {
                sync_with_fault(&b, &pb, fault).await;
            }
        }
        // Settle: each side's last news reaches the other.
        a.sync(&pa).await;
        b.sync(&pb).await;
        a.sync(&pa).await;

        let on_server = server.event_ids(&alex);
        assert_eq!(on_server, written, "seed {seed}: server");
        assert_eq!(a.event_ids(&pa), written, "seed {seed}: device A");
        assert_eq!(b.event_ids(&pb), written, "seed {seed}: device B");
        // Stored once each: `event_id` is the key, and the counts agree.
        for (n, label) in [
            (
                server.state.store.events_for(&alex.id).unwrap().len(),
                "server",
            ),
            (a.state.store.events_for(&pa.id).unwrap().len(), "A"),
            (b.state.store.events_for(&pb.id).unwrap().len(), "B"),
        ] {
            assert_eq!(n, written.len(), "seed {seed}: {label} has duplicates");
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn concurrent_edits_keep_both_as_conflict() {
    let server = Server::start().await;
    let alex = server.user("alex");
    let (a, b) = (Local::new(), Local::new());
    let (pa, pb) = (a.profile("Alex"), b.profile("Alex"));
    a.pair(&server, &alex, &pa).await;
    b.pair(&server, &alex, &pb).await;

    // Both start from the same synced base.
    a.save(&pa, "main.py", "print(\"base\")\n").await;
    a.sync(&pa).await;
    b.sync(&pb).await;
    assert_eq!(b.read_work(&pb, "main.py").unwrap(), "print(\"base\")\n");

    // A edits first, B later; neither has seen the other's edit.
    a.save(&pa, "main.py", "print(\"from A\")\n").await;
    a.touch(&pa, "main.py", SystemTime::now() - Duration::from_secs(60));
    b.save(&pb, "main.py", "print(\"from B\")\n").await;

    a.sync(&pa).await;
    let report = b.sync(&pb).await;
    assert_eq!(report.conflicts, 1, "{report:?}");
    a.sync(&pa).await;

    for (local, who, label) in [(&a, &pa, "A"), (&b, &pb, "B")] {
        assert_eq!(
            local.read_work(who, "main.py").as_deref(),
            Some("print(\"from B\")\n"),
            "{label}: the later edit holds the name"
        );
        assert_eq!(
            local.read_work(who, "main.py.conflict").as_deref(),
            Some("print(\"from A\")\n"),
            "{label}: the other is kept"
        );
        let (status, lesson) = local.send("GET", CODE, Some(who), false, None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(lesson["conflicts"], json!(["main.py"]), "{label}");
        // The page can read the copy ("Use it").
        let (status, f) = local
            .send(
                "GET",
                &format!("{CODE}/files/main.py.conflict"),
                Some(who),
                false,
                None,
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{label}: {f}");
        assert_eq!(f["content"], "print(\"from A\")\n");
        // A `.conflict` copy is never saved through the file route.
        let (status, _) = local
            .send(
                "PUT",
                &format!("{CODE}/files/main.py.conflict"),
                Some(who),
                true,
                Some(json!({"content": "x"})),
            )
            .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{label}");
    }

    // Dismissed on the server: the tombstone removes A's copy too.
    assert!(server
        .server()
        .files
        .delete(&alex.id, "sync", "01-code", 1, "main.py.conflict")
        .unwrap());
    a.sync(&pa).await;
    assert_eq!(a.read_work(&pa, "main.py.conflict"), None);
    let (_, lesson) = a.send("GET", CODE, Some(&pa), false, None).await;
    assert_eq!(lesson["conflicts"], json!([]));
}

#[tokio::test(flavor = "multi_thread")]
async fn prefs_last_writer_wins() {
    let server = Server::start().await;
    let alex = server.user("alex");
    let local = Local::new();
    let me = local.profile("Alex");
    local.pair(&server, &alex, &me).await;

    // A newer local save reaches the server.
    let (status, v) = local
        .send(
            "PUT",
            "/api/prefs",
            None,
            true,
            Some(json!({"editor_font_px": 16})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    local.sync(&me).await;
    let (on_server, _) = server.server().prefs.get(&alex.id).unwrap().unwrap();
    assert_eq!(on_server.editor_font_px, Some(16));

    // A newer server save reaches the local app.
    let newer = Prefs {
        editor_font_px: Some(20),
        game: Some(false),
        ..Prefs::default()
    };
    server
        .server()
        .prefs
        .set(&alex.id, &serde_json::to_value(&newer).unwrap(), now() + 2)
        .unwrap();
    local.sync(&me).await;
    let (status, got) = local.send("GET", "/api/prefs", None, false, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(got["editor_font_px"], 20);
    assert_eq!(got["game"], false);
    // Both sides read the same after the round, and nothing went back.
    local.sync(&me).await;
    let (on_server, _) = server.server().prefs.get(&alex.id).unwrap().unwrap();
    assert_eq!(serde_json::to_value(&on_server).unwrap(), got);
    // The local game layer follows the synced preference.
    let (_, progress) = local.send("GET", "/api/progress", None, false, None).await;
    assert_eq!(progress["game"], false);

    // A local save older than the server's loses: both end on the newer.
    let (status, _) = local
        .send(
            "PUT",
            "/api/prefs",
            None,
            true,
            Some(json!({"editor_font_px": 12})),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    local.sync(&me).await;
    let (_, got) = local.send("GET", "/api/prefs", None, false, None).await;
    let (on_server, _) = server.server().prefs.get(&alex.id).unwrap().unwrap();
    assert_eq!(on_server.editor_font_px, Some(20));
    assert_eq!(got["editor_font_px"], 20);
}

#[tokio::test(flavor = "multi_thread")]
async fn unpair_keeps_local_data() {
    let server = Server::start().await;
    let alex = server.user("alex");
    let local = Local::new();
    let me = local.profile("Alex");
    local.pair(&server, &alex, &me).await;
    local.record(&me, EventKind::Passed, "02-answer");
    local.save(&me, "main.py", "print(\"mine\")\n").await;
    local.sync(&me).await;
    let token = local
        .client()
        .sync_store()
        .state(&me.id)
        .unwrap()
        .unwrap()
        .device_token;
    let events = local.event_ids(&me);

    let (status, v) = local
        .send("POST", "/api/sync-client/unpair", None, true, None)
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["server_told"], true);
    assert_eq!(v["state"], "unpaired");
    assert!(local.client().sync_store().state(&me.id).unwrap().is_none());

    // Everything stays here.
    assert_eq!(local.event_ids(&me), events);
    assert_eq!(
        local.read_work(&me, "main.py").as_deref(),
        Some("print(\"mine\")\n")
    );
    // The server revoked the device.
    let (status, _) = Client::new()
        .request(
            hyper::Method::GET,
            &format!("{}/api/sync/pull", server.url),
            Some(&Auth::Bearer(token)),
            None,
        )
        .await
        .unwrap();
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    // Unpaired, "Sync now" has nothing to do.
    let (status, _) = local
        .send("POST", "/api/sync-client/now", None, true, None)
        .await;
    assert_eq!(status, StatusCode::CONFLICT);
}

#[tokio::test(flavor = "multi_thread")]
async fn lan_http_url_refused_with_reason() {
    let local = Local::new();
    local.profile("Alex");
    // TEST-NET-1 and `.invalid`: nothing real is reachable even if the
    // scheme rule regressed.
    for url in ["http://192.0.2.22:8747", "http://trainer.invalid"] {
        let (status, v) = local
            .send(
                "POST",
                "/api/sync-client/pair",
                None,
                true,
                Some(json!({"server_url": url, "key": "ABCD-EFGH"})),
            )
            .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{url}");
        assert_eq!(v["error"], HTTP_REFUSED, "{url}");
        assert!(!v.to_string().contains("ABCD-EFGH"), "{v}");
    }
    let (_, status) = local
        .send("GET", "/api/sync-client/status", None, false, None)
        .await;
    assert_eq!(status["state"], "unpaired");
    match Client::new()
        .request(
            hyper::Method::GET,
            "http://192.0.2.22:8747/healthz",
            None,
            None,
        )
        .await
    {
        Err(HttpError::BadUrl(m)) => assert_eq!(m, HTTP_REFUSED),
        other => panic!("{other:?}"),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn profiles_switch_identity() {
    let server = Server::start().await;
    let alex = server.user("alex");
    let local = Local::new();
    let p1 = local.profile("Alex");
    // A second profile, through the route: it is created and chosen.
    let (status, v) = local
        .send(
            "POST",
            "/api/learner",
            Some(&p1),
            true,
            Some(json!({"name": "Sam"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let p2 = Learner {
        id: v["id"].as_str().unwrap().into(),
        name: "Sam".into(),
    };

    let (status, v) = local
        .send(
            "POST",
            "/api/sync-client/pair",
            Some(&p1),
            true,
            Some(json!({"server_url": server.url, "key": server.key(&alex)})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");

    // Each profile does its own work.
    let check = |answer: &str| Some(json!({ "answer": answer }));
    let path = "/api/lessons/sync/02-answer/check";
    let (status, v) = local
        .send("POST", path, Some(&p1), true, check("hello"))
        .await;
    assert_eq!(
        (status, &v["passed"]),
        (StatusCode::OK, &json!(true)),
        "{v}"
    );
    let (status, v) = local
        .send("POST", path, Some(&p2), true, check("nope"))
        .await;
    assert_eq!(
        (status, &v["passed"]),
        (StatusCode::OK, &json!(false)),
        "{v}"
    );
    let (_, g1) = local
        .send("GET", "/api/progress", Some(&p1), false, None)
        .await;
    let (_, g2) = local
        .send("GET", "/api/progress", Some(&p2), false, None)
        .await;
    assert!(g1["xp"].as_u64().unwrap() > 0, "{g1}");
    assert_eq!(g2["xp"], 0, "{g2}");

    let (_, profiles) = local
        .send("GET", "/api/profiles", Some(&p2), false, None)
        .await;
    let rows = profiles.as_array().unwrap();
    assert_eq!(rows.len(), 2);
    let row = |id: &str| rows.iter().find(|r| r["id"] == id).unwrap().clone();
    assert_eq!(
        (
            row(&p1.id)["paired"].clone(),
            row(&p1.id)["current"].clone()
        ),
        (json!(true), json!(false))
    );
    assert_eq!(
        (
            row(&p2.id)["paired"].clone(),
            row(&p2.id)["current"].clone()
        ),
        (json!(false), json!(true))
    );

    // Only the paired profile syncs, and only its events leave.
    let (status, _) = local
        .send("POST", "/api/sync-client/now", Some(&p2), true, None)
        .await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, v) = local
        .send("POST", "/api/sync-client/now", Some(&p1), true, None)
        .await;
    assert_eq!(
        (status, &v["state"]),
        (StatusCode::OK, &json!("online")),
        "{v}"
    );
    let on_server = server.state.store.events_for(&alex.id).unwrap();
    assert!(on_server.iter().any(|e| e.learner_id == p1.id));
    assert!(on_server.iter().all(|e| e.learner_id != p2.id));
    assert_eq!(ids(&on_server), local.event_ids(&p1));

    // Switching profiles: the cookie is set, HttpOnly and SameSite=Strict.
    let req = Request::post(format!("/api/profiles/{}/use", p1.id))
        .header("host", LOCAL_HOST)
        .header("origin", LOCAL_ORIGIN)
        .body(Body::empty())
        .unwrap();
    let res = local.app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let cookie = res.headers()["set-cookie"].to_str().unwrap().to_string();
    assert_eq!(
        cookie,
        format!(
            "{PROFILE_COOKIE}={}; HttpOnly; SameSite=Strict; Path=/",
            p1.id
        )
    );
    let (status, _) = local
        .send("POST", "/api/profiles/nobody/use", None, true, None)
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test(flavor = "multi_thread")]
async fn local_identity_set_includes_pulled_server_id() {
    let server = Server::start().await;
    let alex = server.user("alex");
    let local = Local::new();
    let me = local.profile("Alex");
    local.pair(&server, &alex, &me).await;
    // Passed on the iPhone, under the account's id.
    server.record(&alex, EventKind::Passed, "02-answer");
    local.sync(&me).await;

    let (status, progress) = local.send("GET", "/api/progress", None, false, None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(progress["xp"].as_u64().unwrap() > 0, "{progress}");
    let (_, module) = local
        .send("GET", "/api/modules/sync", None, false, None)
        .await;
    let lessons = &module["chapters"][0]["lessons"];
    let done = lessons
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["key"] == "02-answer")
        .unwrap();
    assert_eq!(done["done"], true, "{module}");
}

#[tokio::test(flavor = "multi_thread")]
async fn sync_client_routes_need_origin() {
    let local = Local::new();
    let me = local.profile("Alex");
    for path in [
        "/api/sync-client/now".to_string(),
        "/api/sync-client/pair".to_string(),
        "/api/sync-client/unpair".to_string(),
        format!("/api/profiles/{}/use", me.id),
    ] {
        let (status, _) = local.send("POST", &path, None, false, None).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{path}");
    }
    // The local app never mounts the server's device API.
    let (status, _) = local.send("GET", "/api/sync/pull", None, false, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test(flavor = "multi_thread")]
async fn sync_audit_digests_match_after_round_trip() {
    let server = Server::start().await;
    let alex = server.user("alex");
    let (a, b) = (Local::new(), Local::new());
    let (pa, pb) = (a.profile("Alex"), b.profile("Alex"));
    a.pair(&server, &alex, &pa).await;
    b.pair(&server, &alex, &pb).await;
    a.record(&pa, EventKind::Passed, "01-code");
    b.record(&pb, EventKind::Attempt, "02-answer");
    server.record(&alex, EventKind::Hinted, "02-answer");
    a.sync(&pa).await;
    b.sync(&pb).await;
    a.sync(&pa).await;

    let on_server = trainer::sync::audit(server.data.path(), &alex.id).unwrap();
    let on_a = trainer::sync::audit(a.data.path(), &pa.id).unwrap();
    let on_b = trainer::sync::audit(b.data.path(), &pb.id).unwrap();
    assert_eq!(on_server.events, 5, "two links and three events");
    assert_eq!(on_a, on_server);
    assert_eq!(on_b, on_server);

    // The command prints the same, from either role's data directory.
    for (dir, id) in [(server.data.path(), &alex.id), (a.data.path(), &pa.id)] {
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_trainer"))
            .args(["sync-audit", "--data-dir"])
            .arg(dir)
            .args(["--learner", id])
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(
            String::from_utf8(out.stdout).unwrap(),
            format!("events: 5\nsha256: {}\n", on_server.sha256)
        );
    }
    // A missing data directory is an error, and nothing is created.
    let missing = a.data.path().join("nope");
    assert!(trainer::sync::audit(&missing, &pa.id).is_err());
    assert!(!missing.exists());
}

/// A pull page over the client's response cap is asked for again with a
/// smaller `limit`, until it fits.
#[tokio::test(flavor = "multi_thread")]
async fn oversized_pull_asks_for_fewer() {
    let server = Server::start().await;
    let alex = server.user("alex");
    let (a, b) = (Local::new(), Local::new());
    let (pa, pb) = (a.profile("Alex"), b.profile("Alex"));
    a.pair(&server, &alex, &pa).await;
    b.pair(&server, &alex, &pb).await;
    let filler = "x".repeat(16_000);
    let big: Vec<Event> = (0..300)
        .map(|i| {
            let mut e = event(&pa.id, &a.state.device_id, EventKind::Attempt, "02-answer");
            e.detail = json!({"passed": false, "failures": [format!("{i}{filler}")]});
            e
        })
        .collect();
    a.state.store.append_all(&big).unwrap();
    assert_eq!(a.sync(&pa).await.pushed_events, 301);

    // About 5 MB of events, read through a 1 MB cap.
    let small = SyncClient::open(
        &b.data.path().join("progress.db"),
        b.state.store.clone(),
        b.state.workspace.clone(),
        b.state.modules.clone(),
        &b.state.device_id,
    )
    .unwrap()
    .with_http(Client::new().with_max_response(1024 * 1024));
    let report = small.sync_once(&pb.id).await.unwrap();
    assert!(report.pulled_events >= 301, "{report:?}");
    assert_eq!(b.event_ids(&pb), server.event_ids(&alex));
}

/// What the stub device API saw.
#[derive(Default)]
struct Seen {
    pushes: Vec<(usize, usize, StatusCode)>,
}

/// A stand-in for the server's device API that refuses a push of more
/// than ten events with 413, and any push holding `answer.txt` with 422,
/// recording each push's size and answer.
async fn stub_server() -> (String, Arc<std::sync::Mutex<Seen>>) {
    use axum::routing::{get, post};
    let seen = Arc::new(std::sync::Mutex::new(Seen::default()));
    let log = seen.clone();
    let push = move |axum::Json(body): axum::Json<Value>| {
        let log = log.clone();
        async move {
            let events = body["events"].as_array().map_or(0, Vec::len);
            let files = body["files"].as_array().cloned().unwrap_or_default();
            let status = if events > 10 {
                StatusCode::PAYLOAD_TOO_LARGE
            } else if files.iter().any(|f| f["name"] == "answer.txt") {
                StatusCode::UNPROCESSABLE_ENTITY
            } else {
                StatusCode::OK
            };
            log.lock()
                .unwrap()
                .pushes
                .push((events, files.len(), status));
            let outcomes: Vec<Value> = (1..=files.len())
                .map(|i| json!({"outcome": "stored", "seq": i}))
                .collect();
            let body = match status {
                StatusCode::OK => json!({
                    "accepted": events, "duplicate": 0, "rejected": [],
                    "files": outcomes, "prefs": null,
                }),
                StatusCode::UNPROCESSABLE_ENTITY => {
                    json!({"error": "answer.txt isn't a file the lesson keeps"})
                }
                _ => json!({"error": "too large"}),
            };
            (status, axum::Json(body))
        }
    };
    let pull = || async {
        axum::Json(json!({
            "events": [], "events_next": 0, "files": [], "files_next": 0,
            "prefs": null, "more": false,
        }))
    };
    let pair = || async {
        axum::Json(
            json!({"device_token": "stub-token", "user": {"id": "u-stub", "display_name": "Stub"}}),
        )
    };
    let router = Router::new()
        .route("/api/sync/pair", post(pair))
        .route("/api/sync/push", post(push))
        .route("/api/sync/pull", get(pull));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    (url, seen)
}

/// A 413 halves the event batch until it fits, then carries on; a file
/// refused even on its own is skipped with the server's reason while the
/// rest go up. No request is retried as it was.
#[tokio::test(flavor = "multi_thread")]
async fn refused_batches_shrink_without_looping() {
    let (url, seen) = stub_server().await;
    let local = Local::new();
    let me = local.profile("Alex");
    local
        .client()
        .pair(&url, "STUB-KEY", &me, "test device")
        .await
        .unwrap();
    for _ in 0..24 {
        local.record(&me, EventKind::Attempt, "02-answer");
    }
    local.save(&me, "main.py", "print(\"mine\")\n").await;
    let (status, _) = local
        .send(
            "POST",
            "/api/lessons/sync/02-answer/check",
            None,
            true,
            Some(json!({"answer": "nope"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK);

    let report = local.sync(&me).await;
    // 26 attempts and the link went up. Each 413 halves what was sent:
    // 26, then 13, then 6s fit.
    assert_eq!(report.pushed_events, 26, "{report:?}");
    let pushes = seen.lock().unwrap().pushes.clone();
    let event_pushes: Vec<_> = pushes.iter().filter(|p| p.0 > 0).collect();
    let refused: Vec<usize> = event_pushes
        .iter()
        .filter(|p| p.2 == StatusCode::PAYLOAD_TOO_LARGE)
        .map(|p| p.0)
        .collect();
    assert_eq!(refused, vec![26, 13], "{pushes:?}");
    assert!(event_pushes
        .iter()
        .filter(|p| p.2 == StatusCode::OK)
        .all(|p| p.0 <= 6));
    // Files: both together (422), then each alone; answer.txt is skipped.
    let file_pushes: Vec<(usize, StatusCode)> = pushes
        .iter()
        .filter(|p| p.1 > 0)
        .map(|p| (p.1, p.2))
        .collect();
    assert_eq!(file_pushes.len(), 3, "{pushes:?}");
    assert_eq!(file_pushes[0], (2, StatusCode::UNPROCESSABLE_ENTITY));
    assert_eq!(report.pushed_files, 1, "{report:?}");
    assert_eq!(report.skipped.len(), 1, "{report:?}");
    assert!(report.skipped[0].contains("answer.txt isn't a file the lesson keeps"));
    // The skip is reported to the learner, and the next sync sends only it.
    let (_, status) = local
        .send("GET", "/api/sync-client/status", None, false, None)
        .await;
    assert_eq!(status["state"], "error");
    assert!(status["error"].as_str().unwrap().contains("answer.txt"));
    let before = seen.lock().unwrap().pushes.len();
    local.sync(&me).await;
    let again: Vec<_> = seen.lock().unwrap().pushes[before..].to_vec();
    assert_eq!(again, vec![(0, 1, StatusCode::UNPROCESSABLE_ENTITY)]);
}

/// A device clock the server refuses stops the sync with a message for
/// the learner, and the refused event is held back, not skipped.
#[tokio::test(flavor = "multi_thread")]
async fn clock_refusal_reaches_the_learner() {
    let server = Server::start().await;
    let alex = server.user("alex");
    let local = Local::new();
    let me = local.profile("Alex");
    local.pair(&server, &alex, &me).await;
    local.sync(&me).await;
    let mut ahead = event(
        &me.id,
        &local.state.device_id,
        EventKind::Passed,
        "02-answer",
    );
    ahead.at = now() + 3600;
    local.state.store.append(&ahead).unwrap();

    match local.client().sync_once(&me.id).await {
        Err(SyncError::Clock) => {}
        other => panic!("{other:?}"),
    }
    let (_, status) = local
        .send("GET", "/api/sync-client/status", None, false, None)
        .await;
    assert_eq!(status["state"], "error");
    assert_eq!(status["error"], CLOCK_MESSAGE);
    assert_eq!(
        status["queued"], 1,
        "held back, to go once the clock is right"
    );
    assert!(!server.event_ids(&alex).contains(&ahead.event_id));
}

// ---------- review round 1 ----------

async fn answer_check(local: &Local, who: &Learner, text: &str) {
    let (status, v) = local
        .send(
            "POST",
            "/api/lessons/sync/02-answer/check",
            Some(who),
            true,
            Some(json!({ "answer": text })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
}

async fn save_boxes(local: &Local, who: &Learner, one: &str) {
    let (status, v) = local
        .send(
            "PUT",
            "/api/lessons/sync/03-boxes/answers",
            Some(who),
            true,
            Some(json!({ "answers": [one, "two"] })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
}

/// A `.conflict` copy of `answer.txt` or `answers.toml` is listed, read and
/// dismissed locally like any other, and the dismissal reaches the server
/// and the other device as a tombstone.
#[tokio::test(flavor = "multi_thread")]
async fn answer_conflict_copies_are_listed_read_and_dismissed() {
    let server = Server::start().await;
    let alex = server.user("alex");
    let (a, b) = (Local::new(), Local::new());
    let (pa, pb) = (a.profile("Alex"), b.profile("Alex"));
    a.pair(&server, &alex, &pa).await;
    b.pair(&server, &alex, &pb).await;
    let answer = "/api/lessons/sync/02-answer";
    let boxes = "/api/lessons/sync/03-boxes";
    // The same synced base on both sides.
    answer_check(&a, &pa, "base").await;
    save_boxes(&a, &pa, "base").await;
    a.sync(&pa).await;
    b.sync(&pb).await;
    // A first, B later; neither has seen the other's.
    answer_check(&a, &pa, "from A").await;
    save_boxes(&a, &pa, "from A").await;
    let lesson_dir = |local: &Local, who: &Learner, key: &str| {
        local
            .data
            .path()
            .join("work")
            .join(&who.id)
            .join("sync")
            .join(key)
    };
    let back = SystemTime::now() - Duration::from_secs(60);
    for (key, name) in [("02-answer", "answer.txt"), ("03-boxes", "answers.toml")] {
        std::fs::File::options()
            .write(true)
            .open(lesson_dir(&a, &pa, key).join(name))
            .unwrap()
            .set_modified(back)
            .unwrap();
    }
    answer_check(&b, &pb, "from B").await;
    save_boxes(&b, &pb, "from B").await;
    a.sync(&pa).await;
    assert_eq!(b.sync(&pb).await.conflicts, 2);
    a.sync(&pa).await;

    for (local, who) in [(&a, &pa), (&b, &pb)] {
        let (_, l) = local.send("GET", answer, Some(who), false, None).await;
        assert_eq!(l["conflicts"], json!(["answer.txt"]));
        let (_, l) = local.send("GET", boxes, Some(who), false, None).await;
        assert_eq!(l["conflicts"], json!(["answers.toml"]));
        let (status, f) = local
            .send(
                "GET",
                &format!("{answer}/files/answer.txt.conflict"),
                Some(who),
                false,
                None,
            )
            .await;
        assert_eq!(
            (status, f["content"].as_str()),
            (StatusCode::OK, Some("from A"))
        );
        let (status, f) = local
            .send(
                "GET",
                &format!("{boxes}/files/answers.toml.conflict"),
                Some(who),
                false,
                None,
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{f}");
        assert_eq!(f["answers"], json!(["from A", "two"]), "parsed for Use it");
    }

    // Dismissed on A: gone there, then on the server, then on B.
    for path in [
        format!("{answer}/files/answer.txt.conflict"),
        format!("{boxes}/files/answers.toml.conflict"),
    ] {
        let (status, _) = a.send("DELETE", &path, Some(&pa), true, None).await;
        assert_eq!(status, StatusCode::NO_CONTENT, "{path}");
    }
    a.sync(&pa).await;
    let files = &server.server().files;
    assert!(files
        .get(&alex.id, "sync", "02-answer", 1, "answer.txt.conflict")
        .unwrap()
        .is_none());
    assert!(files
        .get(&alex.id, "sync", "03-boxes", 1, "answers.toml.conflict")
        .unwrap()
        .is_none());
    b.sync(&pb).await;
    for key in ["02-answer", "03-boxes"] {
        let (_, l) = b
            .send(
                "GET",
                &format!("/api/lessons/sync/{key}"),
                Some(&pb),
                false,
                None,
            )
            .await;
        assert_eq!(l["conflicts"], json!([]), "{key}");
    }
}

/// A local Reset reaches the server: files it removed go up as deletions,
/// files it restored go up as their starter text.
#[tokio::test(flavor = "multi_thread")]
async fn local_reset_reaches_the_server() {
    let server = Server::start().await;
    let alex = server.user("alex");
    let local = Local::new();
    let me = local.profile("Alex");
    local.pair(&server, &alex, &me).await;
    local.save(&me, "main.py", "print(\"mine\")\n").await;
    let (status, _) = local
        .send(
            "POST",
            "/api/lessons/sync/02-answer/check",
            None,
            true,
            Some(json!({"answer": "nope"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    local.sync(&me).await;
    let files = &server.server().files;
    assert!(files
        .get(&alex.id, "sync", "02-answer", 1, "answer.txt")
        .unwrap()
        .is_some());

    for key in ["01-code", "02-answer"] {
        let (status, _) = local
            .send(
                "POST",
                &format!("/api/lessons/sync/{key}/reset"),
                None,
                true,
                None,
            )
            .await;
        assert_eq!(status, StatusCode::OK);
    }
    let report = local.sync(&me).await;
    assert_eq!(report.pushed_files, 2, "{report:?}");
    assert!(files
        .get(&alex.id, "sync", "02-answer", 1, "answer.txt")
        .unwrap()
        .is_none());
    let main = files
        .get(&alex.id, "sync", "01-code", 1, "main.py")
        .unwrap()
        .unwrap();
    assert_eq!(main.content, "print(\"hello\")\n", "the starter");
    // Nothing more to send.
    assert_eq!(local.sync(&me).await.pushed_files, 0);
}

/// Files for a module this computer doesn't have wait, and are written when
/// the module arrives.
#[tokio::test(flavor = "multi_thread")]
async fn files_for_missing_modules_wait_for_the_module() {
    let server = Server::start().await;
    let alex = server.user("alex");
    let data = tempfile::tempdir().unwrap();
    let empty = tempfile::tempdir().unwrap();
    let (none, errors) = load_modules(empty.path());
    let modules = Arc::new(SharedModules::new(none, errors));
    let state = AppState::local(modules.clone(), data.path(), LOCAL_PORT, None).unwrap();
    let client = state.sync.clone().unwrap();
    let me = state.store.create_learner("Alex").unwrap();
    client
        .pair(&server.url, &server.key(&alex), &me, "laptop")
        .await
        .unwrap();
    server
        .server()
        .files
        .save(
            &alex.id,
            "sync",
            "01-code",
            1,
            "main.py",
            "print(\"phone\")\n",
            None,
        )
        .unwrap();
    client.sync_once(&me.id).await.unwrap();
    let path = data
        .path()
        .join(format!("work/{}/sync/01-code/main.py", me.id));
    assert!(!path.exists());
    assert_eq!(client.sync_store().pending(&me.id).unwrap().len(), 1);

    let (loaded, errors) = load_modules(Path::new(MODULES));
    modules.swap(loaded, errors);
    client.modules_changed().await.unwrap();
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "print(\"phone\")\n"
    );
    assert!(client.sync_store().pending(&me.id).unwrap().is_empty());
}

/// What a scripted device API saw.
#[derive(Default)]
struct Script {
    pulls: usize,
    pushed_learners: Vec<String>,
}

/// A device API whose pull answers come from `pull(n, query)` (n counts
/// from 1) after `delay`; pushes are accepted and their learners noted.
async fn scripted_server(
    pull: impl Fn(usize, &str) -> Value + Send + Sync + 'static,
    delay: Duration,
) -> (String, Arc<std::sync::Mutex<Script>>) {
    use axum::routing::{get, post};
    let log = Arc::new(std::sync::Mutex::new(Script::default()));
    let pull = Arc::new(pull);
    let (pull_log, push_log) = (log.clone(), log.clone());
    let router = Router::new()
        .route(
            "/api/sync/pair",
            post(|| async {
                axum::Json(json!({"device_token": "t", "user": {"id": "u-x", "display_name": "X"}}))
            }),
        )
        .route(
            "/api/sync/unpair",
            post(|| async { StatusCode::NO_CONTENT }),
        )
        .route(
            "/api/sync/push",
            post(move |axum::Json(body): axum::Json<Value>| {
                let log = push_log.clone();
                async move {
                    let events = body["events"].as_array().cloned().unwrap_or_default();
                    let files = body["files"].as_array().map_or(0, Vec::len);
                    log.lock().unwrap().pushed_learners.extend(
                        events
                            .iter()
                            .map(|e| e["learner_id"].as_str().unwrap().to_string()),
                    );
                    let outcomes: Vec<Value> = (1..=files)
                        .map(|i| json!({"outcome": "stored", "seq": i}))
                        .collect();
                    axum::Json(json!({
                        "accepted": events.len(), "duplicate": 0, "rejected": [],
                        "files": outcomes, "prefs": null,
                    }))
                }
            }),
        )
        .route(
            "/api/sync/pull",
            get(move |uri: axum::http::Uri| {
                let (log, pull) = (pull_log.clone(), pull.clone());
                async move {
                    tokio::time::sleep(delay).await;
                    let n = {
                        let mut l = log.lock().unwrap();
                        l.pulls += 1;
                        l.pulls
                    };
                    axum::Json(pull(n, uri.query().unwrap_or("")))
                }
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    (url, log)
}

fn page(events: Value, events_next: i64, files_next: i64, more: bool) -> Value {
    json!({
        "events": events, "events_next": events_next, "files": [],
        "files_next": files_next, "prefs": null, "more": more,
    })
}

/// A pulled `learner_linked` (or any event) naming another profile on this
/// computer is not stored: an unpaired profile is never joined to the
/// paired one, and its events never leave.
#[tokio::test(flavor = "multi_thread")]
async fn pulled_link_never_merges_an_unpaired_profile() {
    let local = Local::new();
    let me = local.profile("Alex");
    let other = local.profile("Sam");
    let (me_id, other_id) = (me.id.clone(), other.id.clone());
    let device = local.state.device_id.clone();
    let (url, log) = scripted_server(
        move |n, _| {
            if n > 1 {
                return page(json!([]), 3, 0, false);
            }
            let link = |local_id: &str, server_id: &str, id: &str| {
                let mut e = event(&me_id, "phone", EventKind::LearnerLinked, "");
                e.event_id = id.into();
                e.detail = json!({"local_id": local_id, "server_id": server_id});
                e
            };
            let mut theirs = event(&other_id, &device, EventKind::Passed, "02-answer");
            theirs.event_id = "e-other".into();
            page(
                json!([
                    link(&me_id, &other_id, "l-1"),
                    link(&other_id, "u-x", "l-2"),
                    theirs,
                ]),
                3,
                0,
                false,
            )
        },
        Duration::ZERO,
    )
    .await;
    local
        .client()
        .pair(&url, "KEY", &me, "laptop")
        .await
        .unwrap();
    let report = local.sync(&me).await;
    assert_eq!(report.refused_pulled, 3, "{report:?}");
    let stored = local.state.store.events_for(&me.id).unwrap();
    assert!(stored
        .iter()
        .all(|e| !["l-1", "l-2", "e-other"].contains(&e.event_id.as_str())));
    assert_eq!(
        local.state.store.identity_set(&me.id).unwrap(),
        vec![me.id.clone(), "u-x".to_string()]
    );
    let (_, progress) = local
        .send("GET", "/api/progress", Some(&me), false, None)
        .await;
    assert_eq!(progress["xp"], 0, "{progress}");

    // The unpaired profile's new work stays here.
    local.record(&other, EventKind::Hinted, "02-answer");
    local.sync(&me).await;
    let pushed = log.lock().unwrap().pushed_learners.clone();
    assert!(
        !pushed.is_empty() && pushed.iter().all(|l| l == &me.id),
        "{pushed:?}"
    );
}

/// A server that keeps saying `more: true` can't hold the client: a pull
/// reads at most `MAX_PAGES` pages, a page that doesn't move the cursors
/// (or moves them backwards) stops at once, and both back off.
#[tokio::test(flavor = "multi_thread")]
async fn endless_more_is_bounded() {
    use trainer::sync::client::MAX_PAGES;
    // Cursors move forward, but there is always more.
    let (url, log) =
        scripted_server(|n, _| page(json!([]), n as i64, 0, true), Duration::ZERO).await;
    let local = Local::new();
    let me = local.profile("Alex");
    local
        .client()
        .pair(&url, "KEY", &me, "laptop")
        .await
        .unwrap();
    match local.client().sync_once(&me.id).await {
        Err(e @ SyncError::Stalled(_)) => assert!(e.backs_off()),
        other => panic!("{other:?}"),
    }
    assert_eq!(log.lock().unwrap().pulls, MAX_PAGES);

    // Cursors that stand still, or go backwards.
    for next in [0, -5] {
        let (url, log) =
            scripted_server(move |_, _| page(json!([]), next, 0, true), Duration::ZERO).await;
        let local = Local::new();
        let me = local.profile("Alex");
        local
            .client()
            .pair(&url, "KEY", &me, "laptop")
            .await
            .unwrap();
        let r = local.client().sync_once(&me.id).await;
        assert!(matches!(r, Err(SyncError::Stalled(_))), "{next}: {r:?}");
        assert_eq!(log.lock().unwrap().pulls, 1, "{next}");
        let st = local.client().sync_store().state(&me.id).unwrap().unwrap();
        assert_eq!((st.events_after, st.files_after), (0, 0), "cursors kept");
    }
}

/// Unpairing stops a sync that is waiting on the server, at once.
#[tokio::test(flavor = "multi_thread")]
async fn unpair_cancels_an_inflight_sync() {
    let (url, _) =
        scripted_server(|_, _| page(json!([]), 0, 0, false), Duration::from_secs(8)).await;
    let local = Local::new();
    let me = local.profile("Alex");
    local
        .client()
        .pair(&url, "KEY", &me, "laptop")
        .await
        .unwrap();
    let client = local.client().clone();
    let id = me.id.clone();
    let syncing = tokio::spawn(async move { client.sync_once(&id).await });
    tokio::time::sleep(Duration::from_millis(300)).await;
    let started = std::time::Instant::now();
    assert!(local.client().unpair(&me.id).await.unwrap());
    assert!(
        started.elapsed() < Duration::from_secs(2),
        "{:?}",
        started.elapsed()
    );
    assert!(matches!(syncing.await.unwrap(), Err(SyncError::Cancelled)));
    assert!(local.client().sync_store().state(&me.id).unwrap().is_none());
}

// ---------- review round 2 ----------

/// A `learner_linked` event Kid's earlier pairing left behind (Kid ↔ u-fake).
fn old_link(local: &Local, kid: &Learner, account: &str) {
    let mut link = event(
        &kid.id,
        &local.state.device_id,
        EventKind::LearnerLinked,
        "",
    );
    link.detail = json!({"local_id": kid.id, "server_id": account});
    local.state.store.append(&link).unwrap();
}

/// The live repro: Kid was once paired as `u-fake`; Pat is paired now. A
/// pulled link joining Pat to `u-fake`, and an event under `u-fake`, both
/// reach Kid by following links, so neither is stored and Kid's work
/// never shows as Pat's or leaves in Pat's push.
#[tokio::test(flavor = "multi_thread")]
async fn pulled_link_to_another_profiles_old_server_id_is_refused() {
    let local = Local::new();
    let kid = local.profile("Kid");
    let pat = local.profile("Pat");
    old_link(&local, &kid, "u-fake");
    local.record(&kid, EventKind::Passed, "02-answer");
    let pat_id = pat.id.clone();
    let device = local.state.device_id.clone();
    let (url, log) = scripted_server(
        move |n, _| {
            if n > 1 {
                return page(json!([]), 2, 0, false);
            }
            let mut link = event(&pat_id, "phone", EventKind::LearnerLinked, "");
            link.event_id = "l-bad".into();
            link.detail = json!({"local_id": pat_id, "server_id": "u-fake"});
            let mut theirs = event("u-fake", &device, EventKind::Passed, "01-code");
            theirs.event_id = "e-fake".into();
            page(json!([link, theirs]), 2, 0, false)
        },
        Duration::ZERO,
    )
    .await;
    local
        .client()
        .pair(&url, "KEY", &pat, "laptop")
        .await
        .unwrap();
    let report = local.sync(&pat).await;
    assert_eq!(report.refused_pulled, 2, "{report:?}");
    assert_eq!(
        local.state.store.identity_set(&pat.id).unwrap(),
        vec![pat.id.clone(), "u-x".to_string()]
    );
    let (_, progress) = local
        .send("GET", "/api/progress", Some(&pat), false, None)
        .await;
    assert_eq!(progress["xp"], 0, "{progress}");

    local.record(&kid, EventKind::Hinted, "02-answer");
    local.sync(&pat).await;
    let pushed = log.lock().unwrap().pushed_learners.clone();
    assert!(
        !pushed.is_empty() && pushed.iter().all(|l| l == &pat.id),
        "{pushed:?}"
    );
}

/// The push backstop: even with profiles already joined in the store (a
/// link written before this rule), another profile's events, and those
/// under the accounts it was paired with, never go up.
#[tokio::test(flavor = "multi_thread")]
async fn push_never_includes_another_profiles_events() {
    let local = Local::new();
    let kid = local.profile("Kid");
    let pat = local.profile("Pat");
    old_link(&local, &kid, "u-fake");
    let (url, log) = scripted_server(|_, _| page(json!([]), 0, 0, false), Duration::ZERO).await;
    local
        .client()
        .pair(&url, "KEY", &pat, "laptop")
        .await
        .unwrap();
    // Joined the old way: Pat ↔ u-fake ↔ Kid.
    let mut merge = event(&pat.id, "phone", EventKind::LearnerLinked, "");
    merge.detail = json!({"local_id": pat.id, "server_id": "u-fake"});
    local.state.store.append(&merge).unwrap();
    assert!(local
        .state
        .store
        .identity_set(&pat.id)
        .unwrap()
        .contains(&kid.id));
    local.record(&kid, EventKind::Passed, "02-answer");
    local.record(&kid, EventKind::Hinted, "01-code");
    local
        .state
        .store
        .append(&event("u-fake", "phone", EventKind::Attempt, "02-answer"))
        .unwrap();
    let mine = local.record(&pat, EventKind::Attempt, "02-answer");

    local.sync(&pat).await;
    let pushed = log.lock().unwrap().pushed_learners.clone();
    assert!(pushed.iter().all(|l| l == &pat.id), "{pushed:?}");
    assert_eq!(
        pushed.len(),
        2,
        "Pat's link and Pat's attempt only: {pushed:?}"
    );
    assert!(local
        .state
        .store
        .events_for(&pat.id)
        .unwrap()
        .iter()
        .any(|e| e.event_id == mine.event_id));
}

/// An account another profile here is, or was, paired with can't be paired
/// again by a second profile: 409 with the reason, and nothing is kept.
#[tokio::test(flavor = "multi_thread")]
async fn pairing_to_an_account_another_profile_used_is_refused() {
    let (url, _) = scripted_server(|_, _| page(json!([]), 0, 0, false), Duration::ZERO).await;
    let local = Local::new();
    let kid = local.profile("Kid");
    let pat = local.profile("Pat");
    local
        .client()
        .pair(&url, "KEY", &kid, "laptop")
        .await
        .unwrap();
    // While Kid is paired, and after Kid unpairs.
    for unpair_first in [false, true] {
        if unpair_first {
            local.client().unpair(&kid.id).await.unwrap();
        }
        let (status, v) = local
            .send(
                "POST",
                "/api/sync-client/pair",
                Some(&pat),
                true,
                Some(json!({"server_url": url, "key": "KEY2"})),
            )
            .await;
        assert_eq!(status, StatusCode::CONFLICT, "{v}");
        assert!(v["error"].as_str().unwrap().contains("Kid"), "{v}");
        assert!(local
            .client()
            .sync_store()
            .state(&pat.id)
            .unwrap()
            .is_none());
        assert_eq!(
            local.state.store.identity_set(&pat.id).unwrap(),
            vec![pat.id.clone()]
        );
    }
}

/// "Sync now" stopped by an unpair answers the status after the unpair.
#[tokio::test(flavor = "multi_thread")]
async fn sync_now_cancelled_by_unpair_answers_unpaired() {
    let (url, _) =
        scripted_server(|_, _| page(json!([]), 0, 0, false), Duration::from_secs(8)).await;
    let local = Arc::new(Local::new());
    let me = local.profile("Alex");
    local
        .client()
        .pair(&url, "KEY", &me, "laptop")
        .await
        .unwrap();
    let l2 = local.clone();
    let now = tokio::spawn(async move {
        l2.send("POST", "/api/sync-client/now", None, true, None)
            .await
    });
    tokio::time::sleep(Duration::from_millis(300)).await;
    let (status, _) = local
        .send("POST", "/api/sync-client/unpair", None, true, None)
        .await;
    assert_eq!(status, StatusCode::OK);
    let (status, v) = now.await.unwrap();
    assert_eq!(
        (status, &v["state"]),
        (StatusCode::OK, &json!("unpaired")),
        "{v}"
    );
}

// ---------- module download and the offline screen (Task 10) ----------

/// The `/api/modules` entries marked `remote`.
async fn remote_cards(local: &Local, who: &Learner) -> Vec<Value> {
    let (status, v) = local
        .send("GET", "/api/modules", Some(who), false, None)
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    v.as_array()
        .unwrap()
        .iter()
        .filter(|m| m["remote"] == json!(true))
        .cloned()
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn modules_api_marks_remote_modules_when_online() {
    let mut server = Server::start().await;
    let alex = server.user("alex");
    let local = Local::with_downloads();
    let me = local.profile("Alex");

    // Unpaired: the library is this computer's, as in Phase 1.
    assert!(remote_cards(&local, &me).await.is_empty());
    let (status, _) = local
        .send(
            "POST",
            "/api/sync-client/download/sync/0.1.0",
            Some(&me),
            true,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "not paired");

    // A working file saved on the server for a module not here yet.
    server
        .server()
        .files
        .save(
            &alex.id,
            "sync",
            "01-code",
            1,
            "main.py",
            "print(\"phone\")\n",
            None,
        )
        .unwrap();
    local.pair(&server, &alex, &me).await;
    local.sync(&me).await;
    let remote = remote_cards(&local, &me).await;
    assert_eq!(remote.len(), 1, "{remote:?}");
    let card = &remote[0];
    assert_eq!(card["id"], "sync");
    assert_eq!(card["version"], "0.1.0");
    assert_eq!(card["title"], "Sync");
    assert!(card["size"].as_u64().unwrap() > 0, "{card}");

    // Offline: remote cards are hidden; back online they return.
    server.stop().await;
    assert!(local
        .client()
        .sync_once(&me.id)
        .await
        .unwrap_err()
        .is_offline());
    assert!(remote_cards(&local, &me).await.is_empty());
    server.restart().await;
    local.sync(&me).await;
    assert_eq!(remote_cards(&local, &me).await.len(), 1);

    // The device routes need a device token.
    let (status, _) = Client::new()
        .request(
            hyper::Method::GET,
            &format!("{}/api/sync/modules", server.url),
            None,
            None,
        )
        .await
        .unwrap();
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // Download: the download route needs the page's Origin, a version the
    // server has, and then installs, reloads and applies waiting files.
    let (status, _) = local
        .send(
            "POST",
            "/api/sync-client/download/sync/0.1.0",
            Some(&me),
            false,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "missing origin");
    let (status, v) = local
        .send(
            "POST",
            "/api/sync-client/download/sync/9.9.9",
            Some(&me),
            true,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "not offered: {v}");
    let (status, v) = local
        .send(
            "POST",
            "/api/sync-client/download/sync/0.1.0",
            Some(&me),
            true,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert!(local
        .data
        .path()
        .join("modules/sync@0.1.0/module.toml")
        .is_file());
    assert!(remote_cards(&local, &me).await.is_empty(), "downloaded now");
    let (status, v) = local
        .send("GET", "/api/modules", Some(&me), false, None)
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(v[0]["id"], "sync");
    assert_eq!(v[0]["total"], 3);
    assert_eq!(
        local.read_work(&me, "main.py").as_deref(),
        Some("print(\"phone\")\n"),
        "files waiting for the module were applied"
    );
    // A lesson of the downloaded module opens.
    let (status, v) = local.send("GET", CODE, Some(&me), false, None).await;
    assert_eq!(status, StatusCode::OK, "{v}");

    // Again: already here.
    let (status, v) = local
        .send(
            "POST",
            "/api/sync-client/download/sync/0.1.0",
            Some(&me),
            true,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{v}");
}

#[tokio::test(flavor = "multi_thread")]
async fn download_never_shadows_the_modules_folder() {
    let server = Server::start().await;
    let alex = server.user("alex");
    // This local app has `sync` in its modules folder.
    let local = Local::new();
    let me = local.profile("Alex");
    local.pair(&server, &alex, &me).await;
    local.sync(&me).await;
    assert!(remote_cards(&local, &me).await.is_empty());
    let (status, v) = local
        .send(
            "POST",
            "/api/sync-client/download/sync/0.1.0",
            Some(&me),
            true,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{v}");
    assert!(
        v["error"].as_str().unwrap().contains("modules folder"),
        "{v}"
    );
    assert!(!local.data.path().join("modules").exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn offline_status_reports_queued_count() {
    let mut server = Server::start().await;
    let alex = server.user("alex");
    let local = Local::new();
    let me = local.profile("Alex");
    local.pair(&server, &alex, &me).await;
    local.sync(&me).await;
    let status = |v: &Value| {
        (
            v["state"].as_str().unwrap().to_string(),
            v["queued"].as_i64().unwrap(),
        )
    };

    let (_, v) = local
        .send("GET", "/api/sync-client/status", Some(&me), false, None)
        .await;
    assert_eq!(status(&v), ("online".to_string(), 0));

    server.stop().await;
    for lesson in ["01-code", "02-answer", "03-boxes"] {
        local.record(&me, EventKind::Passed, lesson);
    }
    assert!(local
        .client()
        .sync_once(&me.id)
        .await
        .unwrap_err()
        .is_offline());
    let (_, v) = local
        .send("GET", "/api/sync-client/status", Some(&me), false, None)
        .await;
    assert_eq!(status(&v), ("offline".to_string(), 3), "{v}");
    local.record(&me, EventKind::Attempt, "01-code");
    let (_, v) = local
        .send("GET", "/api/sync-client/status", Some(&me), false, None)
        .await;
    assert_eq!(
        status(&v),
        ("offline".to_string(), 4),
        "rises while offline: {v}"
    );

    server.restart().await;
    local.sync(&me).await;
    let (_, v) = local
        .send("GET", "/api/sync-client/status", Some(&me), false, None)
        .await;
    assert_eq!(status(&v), ("online".to_string(), 0), "{v}");
    assert!(local.event_ids(&me).is_subset(&server.event_ids(&alex)));
}

/// A stub server whose module list is `list` and whose bundles answer
/// after `delay`; counts bundle requests.
async fn module_stub(
    list: Value,
    delay: Duration,
) -> (String, Arc<std::sync::atomic::AtomicUsize>) {
    use axum::routing::{get, post};
    let hits = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let seen = hits.clone();
    let router = Router::new()
        .route(
            "/api/sync/pair",
            post(|| async {
                axum::Json(json!({"device_token": "t", "user": {"id": "u-x", "display_name": "X"}}))
            }),
        )
        .route(
            "/api/sync/push",
            post(|| async {
                axum::Json(json!({"accepted": 0, "duplicate": 0, "rejected": [], "files": [], "prefs": null}))
            }),
        )
        .route(
            "/api/sync/pull",
            get(|| async { axum::Json(page(json!([]), 0, 0, false)) }),
        )
        .route(
            "/api/sync/modules",
            get(move || {
                let list = list.clone();
                async move { axum::Json(list) }
            }),
        )
        .route(
            "/api/sync/modules/{id}/{version}",
            get(move || {
                let seen = seen.clone();
                async move {
                    seen.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    tokio::time::sleep(delay).await;
                    StatusCode::NOT_FOUND
                }
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    (url, hits)
}

/// Entries a download couldn't install are never offered, and a download
/// asks the server only for what it offered.
#[tokio::test(flavor = "multi_thread")]
async fn remote_list_hides_bad_names_and_download_needs_an_offer() {
    let list = json!([
        {"id": "../evil", "version": "1.0.0", "title": "Evil"},
        {"id": "ok", "version": "01.0.0", "title": "Zero"},
        {"id": "ok", "version": "1.0.0", "title": "Fine"},
    ]);
    let (url, hits) = module_stub(list, Duration::ZERO).await;
    let local = Local::with_downloads();
    let me = local.profile("Alex");
    local
        .client()
        .pair(&url, "KEY", &me, "laptop")
        .await
        .unwrap();
    local.sync(&me).await;
    let offered: Vec<(String, String)> = local
        .client()
        .offered(&me.id)
        .into_iter()
        .map(|r| (r.id, r.version))
        .collect();
    assert_eq!(offered, [("ok".to_string(), "1.0.0".to_string())]);
    let cards = remote_cards(&local, &me).await;
    assert_eq!(cards.len(), 1, "{cards:?}");

    let (status, v) = local
        .send(
            "POST",
            "/api/sync-client/download/ok/2.0.0",
            Some(&me),
            true,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{v}");
    assert!(
        v["error"].as_str().unwrap().contains("doesn't offer"),
        "{v}"
    );
    assert_eq!(
        hits.load(std::sync::atomic::Ordering::SeqCst),
        0,
        "never asked"
    );
}

/// A download has its own deadline, and says so when it runs out.
#[tokio::test(flavor = "multi_thread")]
async fn slow_download_says_it_took_too_long() {
    let list = json!([{"id": "ok", "version": "1.0.0", "title": "Fine"}]);
    let (url, hits) = module_stub(list, Duration::from_secs(5)).await;
    let local = Local::with_downloads();
    let me = local.profile("Alex");
    let client = SyncClient::open(
        &local.data.path().join("progress.db"),
        local.state.store.clone(),
        local.state.workspace.clone(),
        local.state.modules.clone(),
        &local.state.device_id,
    )
    .unwrap()
    .with_download_timeout(Duration::from_millis(300));
    client.pair(&url, "KEY", &me, "laptop").await.unwrap();
    client.sync_once(&me.id).await.unwrap();
    let started = std::time::Instant::now();
    let err = client.download(&me.id, "ok", "1.0.0").await.unwrap_err();
    assert!(
        started.elapsed() < Duration::from_secs(3),
        "{:?}",
        started.elapsed()
    );
    assert!(
        err.to_string().contains("The download took too long"),
        "{err}"
    );
    assert_eq!(hits.load(std::sync::atomic::Ordering::SeqCst), 1);
    assert_eq!(
        trainer::sync::client::DOWNLOAD_TIMEOUT,
        Duration::from_secs(120)
    );
}

// ---- Plan 2f Task 1 (R2, re-review 4 N13): the copy shown, on disk ----

/// On disk a `.conflict` copy has no `seq`, so its read carries the digest
/// of its content, and a dismiss with `?digest=` of a copy since rewritten
/// is refused (409, `copy_changed`) and the file is kept; at its own
/// digest it goes, then 404.
#[tokio::test(flavor = "multi_thread")]
async fn local_dismiss_is_conditional_on_the_digest_shown() {
    let a = Local::new();
    let pa = a.profile("Alex");
    let answer = "/api/lessons/sync/02-answer";
    answer_check(&a, &pa, "mine").await;
    let dir = a
        .data
        .path()
        .join("work")
        .join(&pa.id)
        .join("sync")
        .join("02-answer");
    std::fs::write(dir.join("answer.txt.conflict"), "shown").unwrap();
    let copy = format!("{answer}/files/answer.txt.conflict");
    let (status, f) = a.send("GET", &copy, Some(&pa), false, None).await;
    assert_eq!(status, StatusCode::OK, "{f}");
    assert_eq!(f["seq"], Value::Null, "no seq on disk");
    let shown = f["digest"].as_str().expect("a digest").to_string();
    assert_eq!(shown.len(), 64, "SHA-256 hex");

    // Rewritten (as a sync pull does) while the notice is up.
    std::fs::write(dir.join("answer.txt.conflict"), "newer, unseen").unwrap();
    let (status, v) = a
        .send(
            "DELETE",
            &format!("{copy}?digest={shown}"),
            Some(&pa),
            true,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{v}");
    assert_eq!(v["copy_changed"], "answer.txt.conflict", "{v}");
    assert_eq!(
        v["error"],
        "answer.txt.conflict changed since it was shown: choose again"
    );
    assert_eq!(
        std::fs::read_to_string(dir.join("answer.txt.conflict")).unwrap(),
        "newer, unseen"
    );

    let (_, f) = a.send("GET", &copy, Some(&pa), false, None).await;
    let now = f["digest"].as_str().unwrap().to_string();
    assert_ne!(now, shown);
    let (status, _) = a
        .send(
            "DELETE",
            &format!("{copy}?digest={now}"),
            Some(&pa),
            true,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(!dir.join("answer.txt.conflict").exists());
    let (status, _) = a
        .send(
            "DELETE",
            &format!("{copy}?digest={now}"),
            Some(&pa),
            true,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

/// The reviewer's loss path: a sync pull replaces the local copy while its
/// notice is up. A Dismiss of the copy shown is refused, so the newer copy
/// stays on disk and on the server, and is the new choice; dismissed at
/// its own digest, the deletion reaches the server.
#[tokio::test(flavor = "multi_thread")]
async fn a_pulled_copy_replacing_the_shown_one_is_not_dismissed() {
    let server = Server::start().await;
    let alex = server.user("alex");
    let a = Local::new();
    let pa = a.profile("Alex");
    a.pair(&server, &alex, &pa).await;
    let answer = "/api/lessons/sync/02-answer";
    answer_check(&a, &pa, "from A").await;
    a.sync(&pa).await;
    let files = &server.server().files;
    // Two other devices conflict in turn, each older than A's: each loser
    // becomes the copy, the second replacing the first (sync's Replace).
    let older = |content: &str, device: &str, ago: i64| {
        files
            .put(
                &alex.id,
                "sync",
                "02-answer",
                1,
                "answer.txt",
                content,
                now() - ago,
                device,
                None,
            )
            .unwrap()
    };
    older("from phone", "phone", 120);
    a.sync(&pa).await;
    let copy = format!("{answer}/files/answer.txt.conflict");
    let (status, f) = a.send("GET", &copy, Some(&pa), false, None).await;
    assert_eq!(
        (status, f["content"].as_str()),
        (StatusCode::OK, Some("from phone"))
    );
    let shown = f["digest"].as_str().unwrap().to_string();

    older("from desk", "desk", 60);
    a.sync(&pa).await; // the pull writes the desk's copy over the phone's
    let (_, f) = a.send("GET", &copy, Some(&pa), false, None).await;
    assert_eq!(f["content"], "from desk");

    let (status, v) = a
        .send(
            "DELETE",
            &format!("{copy}?digest={shown}"),
            Some(&pa),
            true,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{v}");
    a.sync(&pa).await;
    let kept = files
        .get(&alex.id, "sync", "02-answer", 1, "answer.txt.conflict")
        .unwrap()
        .expect("the desk's copy is still on the server");
    assert_eq!(kept.content, "from desk");
    let (_, l) = a.send("GET", answer, Some(&pa), false, None).await;
    assert_eq!(
        l["conflicts"],
        json!(["answer.txt"]),
        "offered as the new choice"
    );

    let now_digest = f["digest"].as_str().unwrap().to_string();
    let (status, _) = a
        .send(
            "DELETE",
            &format!("{copy}?digest={now_digest}"),
            Some(&pa),
            true,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    a.sync(&pa).await;
    assert!(files
        .get(&alex.id, "sync", "02-answer", 1, "answer.txt.conflict")
        .unwrap()
        .is_none());
}

// ---- Plan 2g Task 0: an attempt's `revision` key and older apps ----

/// A paired app pulls an attempt carrying the new `revision` key (and a
/// pass): both are kept as sent, the next sync pulls nothing and still
/// succeeds, `sync-audit` agrees on both sides, and the app's own pages
/// still read its history.
#[tokio::test(flavor = "multi_thread")]
async fn pulled_attempt_with_revision_key_is_kept() {
    let server = Server::start().await;
    let alex = server.user("alex");
    let local = Local::new();
    let me = local.profile("Alex");
    local.pair(&server, &alex, &me).await;

    let mut attempt = event(
        &alex.id,
        &server.state.device_id,
        EventKind::Attempt,
        "01-code",
    );
    // The keys an attempt has today, plus the lesson `revision` (§3.9, OD-6).
    attempt.detail = json!({
        "passed": false,
        "right": 0,
        "of": 1,
        "optional_met": 0,
        "blank": false,
        "fault": false,
        "failures": ["x"],
        "revision": 2,
    });
    let mut pass = event(
        &alex.id,
        &server.state.device_id,
        EventKind::Passed,
        "01-code",
    );
    pass.detail = json!({"revision": 2});
    assert!(server.state.store.append(&attempt).unwrap());
    assert!(server.state.store.append(&pass).unwrap());

    let report = local
        .client()
        .sync_once(&me.id)
        .await
        .expect("the sync reads the new key");
    assert_eq!(report.pulled_events, 2, "{report:?}");
    let stored = local.state.store.events_for(&me.id).unwrap();
    for sent in [&attempt, &pass] {
        let got = stored
            .iter()
            .find(|e| e.event_id == sent.event_id)
            .unwrap_or_else(|| panic!("{} was pulled", sent.event_id));
        assert_eq!(got.detail["revision"], 2, "{got:?}");
        assert_eq!(got.detail, sent.detail);
    }

    let again = local
        .client()
        .sync_once(&me.id)
        .await
        .expect("it keeps syncing");
    assert_eq!(again.pulled_events, 0, "{again:?}");

    let on_server = trainer::sync::audit(server.data.path(), &alex.id).unwrap();
    let on_local = trainer::sync::audit(local.data.path(), &me.id).unwrap();
    assert_eq!(on_local, on_server);

    for path in ["/api/progress", "/api/modules"] {
        let (status, v) = local.send("GET", path, Some(&me), false, None).await;
        assert_eq!(status, StatusCode::OK, "{path}: {v}");
    }
}

/// A paired app pushes an attempt carrying the new `revision` key: the
/// server accepts it and stores the key as sent.
#[tokio::test(flavor = "multi_thread")]
async fn pushed_attempt_with_revision_key_is_accepted() {
    let server = Server::start().await;
    let alex = server.user("alex");
    let local = Local::new();
    let me = local.profile("Alex");
    local.pair(&server, &alex, &me).await;
    // The link event goes up first, so the next push holds only the attempt.
    local.sync(&me).await;

    let mut attempt = event(
        &me.id,
        &local.state.device_id,
        EventKind::Attempt,
        "01-code",
    );
    // The keys an attempt has today, plus the lesson `revision` (§3.9, OD-6).
    attempt.detail = json!({
        "passed": false,
        "right": 0,
        "of": 1,
        "optional_met": 0,
        "blank": false,
        "fault": false,
        "failures": ["x"],
        "revision": 2,
    });
    assert!(local.state.store.append(&attempt).unwrap());

    let report = local.sync(&me).await;
    assert_eq!(report.pushed_events, 1, "{report:?}");
    assert!(report.rejected.is_empty(), "{report:?}");
    let on_server = server.state.store.events_for(&alex.id).unwrap();
    let got = on_server
        .iter()
        .find(|e| e.event_id == attempt.event_id)
        .expect("the server stored the attempt");
    assert_eq!(got.detail["revision"], 2, "{got:?}");
    assert_eq!(got.detail, attempt.detail);
}

/// A lesson open on the server is a server-only `lesson_opens` row (spec
/// §3.9): the next pull carries no extra event, and `sync-audit` agrees on
/// both sides with the count it had before the open.
#[tokio::test(flavor = "multi_thread")]
async fn opens_never_reach_a_pull_or_the_audit() {
    use axum::extract::connect_info::MockConnectInfo;
    use trainer::web::auth::SESSION_COOKIE;

    let server = Server::start().await;
    let alex = server.user("alex");
    let local = Local::new();
    let me = local.profile("Alex");
    local.pair(&server, &alex, &me).await;
    local.record(&me, EventKind::Passed, "02-answer");
    server.record(&alex, EventKind::Hinted, "01-code");
    local.sync(&me).await;
    let audit = || {
        (
            trainer::sync::audit(server.data.path(), &alex.id).unwrap(),
            trainer::sync::audit(local.data.path(), &me.id).unwrap(),
        )
    };
    let (before, local_before) = audit();
    assert_eq!(before, local_before);
    let server_events = server.event_ids(&alex);

    // Alex opens a lesson in the server's own pages.
    let (secret, _) = server.server().sessions.create(&alex.id).unwrap();
    let peer: SocketAddr = "192.168.1.50:50000".parse().unwrap();
    let req = Request::builder()
        .uri(CODE)
        .header("host", "192.168.1.22:8747")
        .header("cookie", format!("{SESSION_COOKIE}={secret}"))
        .body(Body::empty())
        .unwrap();
    let res = app(server.state.clone())
        .layer(MockConnectInfo(peer))
        .oneshot(req)
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let opens = server.state.store.opens_page(0, 100).unwrap();
    assert_eq!(opens.len(), 1, "{opens:?}");
    assert_eq!(opens[0].1.user_id, alex.id);

    let report = local.sync(&me).await;
    assert_eq!(report.pulled_events, 0, "{report:?}");
    assert_eq!(report.pushed_events, 0, "{report:?}");
    assert_eq!(server.event_ids(&alex), server_events);
    assert_eq!(local.event_ids(&me), server_events);
    // The local app serves its lessons as before and has no such table:
    // its learners' lesson time keeps using the first attempt.
    let (status, v) = local.send("GET", CODE, Some(&me), false, None).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert!(local.state.store.opens_page(0, 100).is_err());
    let (after, local_after) = audit();
    assert_eq!(after, before);
    assert_eq!(local_after, after);
    assert_eq!(after.events, before.events);
}

/// Plan 2g Task 5 (example 16, the sync half): a new attempt, written by
/// the app's own `check` with its `revision`, syncs both ways. A local
/// attempt pushes and is stored with the key; a server attempt pulls into a
/// second local. Every sync is `Ok` and `sync-audit` agrees on all three.
#[tokio::test(flavor = "multi_thread")]
async fn ex16_new_attempts_sync_both_ways() {
    use axum::extract::connect_info::MockConnectInfo;
    use trainer::web::auth::SESSION_COOKIE;

    let server = Server::start().await;
    let alex = server.user("alex");
    let one = Local::new();
    let me = one.profile("Alex");
    one.pair(&server, &alex, &me).await;
    let two = Local::new();
    let you = two.profile("Alex again");
    two.pair(&server, &alex, &you).await;
    one.sync(&me).await;
    two.sync(&you).await;

    // A local attempt, from the app's own check handler.
    let (status, v) = one
        .send(
            "POST",
            "/api/lessons/sync/02-answer/check",
            Some(&me),
            true,
            Some(json!({"answer": "nope"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let report = one.sync(&me).await;
    assert_eq!(report.pushed_events, 1, "{report:?}");
    assert!(report.rejected.is_empty(), "{report:?}");
    let pushed = server
        .state
        .store
        .events_for(&alex.id)
        .unwrap()
        .into_iter()
        .find(|e| e.kind == EventKind::Attempt)
        .expect("the server stored the pushed attempt");
    assert_eq!(pushed.detail["revision"], 1, "{:?}", pushed.detail);

    // A server attempt, from the server's own check handler.
    let (secret, _) = server.server().sessions.create(&alex.id).unwrap();
    let peer: SocketAddr = "192.168.1.50:50000".parse().unwrap();
    let req = Request::builder()
        .method("POST")
        .uri("/api/lessons/sync/02-answer/check")
        .header("host", "192.168.1.22:8747")
        .header("origin", "http://192.168.1.22:8747")
        .header("content-type", "application/json")
        .header("cookie", format!("{SESSION_COOKIE}={secret}"))
        .body(Body::from(json!({"answer": "still no"}).to_string()))
        .unwrap();
    let res = app(server.state.clone())
        .layer(MockConnectInfo(peer))
        .oneshot(req)
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let on_server = server.state.store.events_for(&alex.id).unwrap();
    let theirs: Vec<_> = on_server
        .iter()
        .filter(|e| e.kind == EventKind::Attempt && e.device_id == server.state.device_id)
        .collect();
    assert_eq!(theirs.len(), 1, "{on_server:?}");
    assert_eq!(theirs[0].detail["revision"], 1);

    // Everything reaches both locals, key intact.
    for (local, who) in [(&one, &me), (&two, &you)] {
        local.sync(who).await;
        let stored = local.state.store.events_for(&who.id).unwrap();
        let attempts: Vec<_> = stored
            .iter()
            .filter(|e| e.kind == EventKind::Attempt)
            .collect();
        assert_eq!(attempts.len(), 2, "{stored:?}");
        assert!(attempts.iter().all(|e| e.detail["revision"] == 1));
        let again = local.sync(who).await;
        assert_eq!(again.pulled_events, 0, "{again:?}");
        assert_eq!(again.pushed_events, 0, "{again:?}");
    }
    let server_audit = trainer::sync::audit(server.data.path(), &alex.id).unwrap();
    assert_eq!(
        trainer::sync::audit(one.data.path(), &me.id).unwrap(),
        server_audit
    );
    assert_eq!(
        trainer::sync::audit(two.data.path(), &you.id).unwrap(),
        server_audit
    );
}

// ---------- story lessons (Adventure_Design §3.3, §3.4) ----------

/// A modules folder holding only the story fixture (its sibling folder
/// holds deliberately broken modules).
fn story_modules() -> tempfile::TempDir {
    fn copy(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).unwrap();
        for entry in std::fs::read_dir(from).unwrap() {
            let p = entry.unwrap().path();
            let dest = to.join(p.file_name().unwrap());
            if p.is_dir() {
                copy(&p, &dest);
            } else {
                std::fs::copy(&p, &dest).unwrap();
            }
        }
    }
    let dir = tempfile::tempdir().unwrap();
    copy(Path::new(STORY_FIXTURE), &dir.path().join("basic"));
    dir
}

const STORY: &str = "/api/lessons/adventure_basic/01-orders";

/// A fatal ending as the story route records it.
const FATAL_PATH: [&str; 3] = ["start", "channel", "waited"];

async fn story_path(local: &Local, who: &Learner, path: &[&str]) -> Value {
    let (status, v) = local
        .send(
            "POST",
            &format!("{STORY}/story"),
            Some(who),
            true,
            Some(json!({ "path": path })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    v
}

fn attempts_of(events: Vec<Event>) -> Vec<Event> {
    events
        .into_iter()
        .filter(|e| e.kind == EventKind::Attempt)
        .collect()
}

/// `story_path.txt` goes to the server and the other device like `answer.txt`.
#[tokio::test(flavor = "multi_thread")]
async fn story_path_file_syncs_mac_to_server() {
    let modules = story_modules();
    let dir = modules.path().to_str().unwrap();
    let server = Server::start_in(dir).await;
    let alex = server.user("alex");
    let (a, b) = (Local::new_in(dir), Local::new_in(dir));
    let (pa, pb) = (a.profile("Alex"), b.profile("Alex"));
    a.pair(&server, &alex, &pa).await;
    b.pair(&server, &alex, &pb).await;
    // A non-fatal path: the route saves it as the learner's position.
    story_path(&a, &pa, &["start", "channel"]).await;
    let report = a.sync(&pa).await;
    assert!(report.pushed_files >= 1, "{report:?}");
    let stored = server
        .server()
        .files
        .get(
            &alex.id,
            "adventure_basic",
            "01-orders",
            1,
            "story_path.txt",
        )
        .unwrap()
        .expect("the server holds the path");
    assert_eq!(stored.content, "start\nchannel\n");

    // The second device receives it, and resumes from it.
    b.sync(&pb).await;
    let on_b = b
        .data
        .path()
        .join("work")
        .join(&pb.id)
        .join("adventure_basic/01-orders/story_path.txt");
    assert_eq!(std::fs::read_to_string(on_b).unwrap(), "start\nchannel\n");
    let resumed = story_path(&b, &pb, &[]).await;
    assert_eq!(resumed["path"], json!(["start", "channel"]), "{resumed}");
    // Nothing more to send.
    assert_eq!(a.sync(&pa).await.pushed_files, 0);
}

/// A fatal ending's attempt, its `story` object included, reaches the
/// server and the other device unchanged.
#[tokio::test(flavor = "multi_thread")]
async fn story_attempt_detail_round_trips() {
    let modules = story_modules();
    let dir = modules.path().to_str().unwrap();
    let server = Server::start_in(dir).await;
    let alex = server.user("alex");
    let (a, b) = (Local::new_in(dir), Local::new_in(dir));
    let (pa, pb) = (a.profile("Alex"), b.profile("Alex"));
    a.pair(&server, &alex, &pa).await;
    b.pair(&server, &alex, &pb).await;
    story_path(&a, &pa, &FATAL_PATH).await;
    let local = attempts_of(a.state.store.events_for(&pa.id).unwrap());
    assert_eq!(local.len(), 1, "{local:?}");
    let story = json!({"ending": "waited", "kind": "fatal", "decisive": "channel", "steps": 3});
    assert_eq!(local[0].detail["story"], story);

    a.sync(&pa).await;
    let on_server = attempts_of(server.state.store.events_for(&alex.id).unwrap());
    assert_eq!(on_server.len(), 1, "{on_server:?}");
    assert_eq!(on_server[0].event_id, local[0].event_id);
    assert_eq!(on_server[0].detail, local[0].detail, "pushed unchanged");

    b.sync(&pb).await;
    let on_b = attempts_of(b.state.store.events_for(&pb.id).unwrap());
    assert_eq!(on_b.len(), 1, "{on_b:?}");
    assert_eq!(on_b[0].detail, local[0].detail, "pulled unchanged");
}

/// The pull parser as it stands today (the one an older local app runs)
/// takes an `attempt` whose detail has an extra `story` object, and keeps
/// that object as sent.
#[tokio::test(flavor = "multi_thread")]
async fn old_client_parses_story_attempt() {
    let local = Local::new();
    let me = local.profile("Alex");
    let me_id = me.id.clone();
    let story = json!({"ending": "waited", "kind": "fatal", "decisive": "channel", "steps": 3,
        "future_key": {"nested": [1, 2]}});
    let detail = json!({"passed": false, "blank": false, "fault": false, "revision": 1,
        "story": story});
    let sent = detail.clone();
    let (url, _log) = scripted_server(
        move |n, _| {
            if n > 1 {
                return page(json!([]), 1, 0, false);
            }
            let mut e = event(&me_id, "phone", EventKind::Attempt, "01-answer");
            e.event_id = "e-story".into();
            e.detail = sent.clone();
            page(json!([e]), 1, 0, false)
        },
        Duration::ZERO,
    )
    .await;
    local
        .client()
        .pair(&url, "KEY", &me, "laptop")
        .await
        .unwrap();
    let report = local.sync(&me).await;
    assert_eq!(report.pulled_events, 1, "{report:?}");
    let stored = local.state.store.events_for(&me.id).unwrap();
    let got = stored.iter().find(|e| e.event_id == "e-story").unwrap();
    assert_eq!(got.detail, detail);
}
