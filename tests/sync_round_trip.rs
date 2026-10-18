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
use trainer::sync::http::{Auth, Client, HttpError, HTTPS_REFUSED};
use trainer::web::sync_client::PROFILE_COOKIE;
use trainer::web::{app, AppState, SharedModules};

const MODULES: &str = "tests/fixtures_sync";
const LOCAL_PORT: u16 = 4812;
const LOCAL_HOST: &str = "127.0.0.1:4812";
const LOCAL_ORIGIN: &str = "http://127.0.0.1:4812";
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
        let data = tempfile::tempdir().unwrap();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let config = ServerConfig {
            bind: addr,
            public_origins: vec!["http://192.168.1.22:8747".parse().unwrap()],
            trusted_proxies: vec![],
            cookie_secure: CookieSecure::Auto,
            data_dir: data.path().to_path_buf(),
            modules_dir: MODULES.into(),
        };
        let state = AppState::server(modules(), config).unwrap();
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

    async fn restart(&mut self) {
        let listener = tokio::net::TcpListener::bind(("127.0.0.1", self.port))
            .await
            .unwrap();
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
        let data = tempfile::tempdir().unwrap();
        let state = AppState::local(modules(), data.path(), LOCAL_PORT).unwrap();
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
        .set(&alex.id, &newer, now() + 2)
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
async fn https_server_url_refused_with_reason() {
    let local = Local::new();
    local.profile("Alex");
    let (status, v) = local
        .send(
            "POST",
            "/api/sync-client/pair",
            None,
            true,
            Some(json!({"server_url": "https://trainer.herpaderpa.cc", "key": "ABCD-EFGH"})),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(v["error"], HTTPS_REFUSED);
    let (_, status) = local
        .send("GET", "/api/sync-client/status", None, false, None)
        .await;
    assert_eq!(status["state"], "unpaired");
    match Client::new()
        .request(
            hyper::Method::GET,
            "https://trainer.herpaderpa.cc/healthz",
            None,
            None,
        )
        .await
    {
        Err(HttpError::BadUrl(m)) => assert_eq!(m, HTTPS_REFUSED),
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
    // 26 attempts and the link went up; the batch went 1000, 500, … 7.
    assert_eq!(report.pushed_events, 26, "{report:?}");
    let pushes = seen.lock().unwrap().pushes.clone();
    let event_pushes: Vec<_> = pushes.iter().filter(|p| p.0 > 0).collect();
    let refused: Vec<usize> = event_pushes
        .iter()
        .filter(|p| p.2 == StatusCode::PAYLOAD_TOO_LARGE)
        .map(|p| p.0)
        .collect();
    assert_eq!(refused, vec![26, 26, 26, 26, 26, 26, 15], "{pushes:?}");
    assert!(event_pushes
        .iter()
        .filter(|p| p.2 == StatusCode::OK)
        .all(|p| p.0 <= 7));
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
