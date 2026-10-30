//! Plan 10 Task 8: the "doing it on" setting (design section 3.5), kept
//! with the learner's preferences, and older apps still working beside it
//! (Review Focus 1).
//!
//! A 0.7.1 app reads preferences with `deny_unknown_fields`, so the server
//! never sends it a key it doesn't know, and its saves (which carry only
//! the keys it knows) merge into what is stored rather than replacing it.

use std::sync::Arc;
use std::time::SystemTime;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde::Deserialize;
use serde_json::{json, Value};
use tower::ServiceExt;
use trainer::accounts::prefs::Prefs;
use trainer::accounts::{Clock, ManualClock, User, UserRole};
use trainer::module::load_modules;
use trainer::server::{CookieSecure, ServerConfig, ServerHooks};
use trainer::web::auth::SESSION_COOKIE;
use trainer::web::sync_client::PROFILE_COOKIE;
use trainer::web::{app, AppState, LibrarySource, SharedModules};

const HOST: &str = "192.168.1.22:8747";
const ORIGIN: &str = "http://192.168.1.22:8747";
const LOCAL_HOST: &str = "127.0.0.1:4815";
const LOCAL_ORIGIN: &str = "http://127.0.0.1:4815";

/// The preferences exactly as a 0.7.1 app reads them.
#[allow(dead_code)]
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct OldPrefs {
    #[serde(default)]
    game: Option<bool>,
    #[serde(default)]
    editor_font_px: Option<u8>,
    #[serde(default)]
    reduced_motion: Option<bool>,
}

/// One request's parts; `None` leaves the header out.
#[derive(Default)]
struct Call<'a> {
    method: &'a str,
    path: &'a str,
    origin: Option<&'a str>,
    cookie: Option<String>,
    auth: Option<String>,
    agent: Option<&'a str>,
    body: Option<Value>,
}

async fn send(app: &Router, host: &str, c: Call<'_>) -> (StatusCode, Value) {
    let mut req = Request::builder()
        .method(c.method)
        .uri(c.path)
        .header("host", host);
    if let Some(o) = c.origin {
        req = req.header("origin", o);
    }
    if let Some(k) = c.cookie {
        req = req.header("cookie", k);
    }
    if let Some(a) = c.auth {
        req = req.header("authorization", a);
    }
    if let Some(a) = c.agent {
        req = req.header("user-agent", a);
    }
    let req = match c.body {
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

struct Server {
    app: Router,
    state: AppState,
    clock: Arc<ManualClock>,
    _data: tempfile::TempDir,
    _modules: tempfile::TempDir,
}

impl Server {
    fn new() -> Self {
        let modules = tempfile::tempdir().unwrap();
        let data = tempfile::tempdir().unwrap();
        let (loaded, errors) = load_modules(modules.path());
        assert!(errors.is_empty(), "{errors:?}");
        let config = ServerConfig {
            bind: "0.0.0.0:8747".parse().unwrap(),
            public_origins: vec![ORIGIN.parse().unwrap()],
            trusted_proxies: vec![],
            cookie_secure: CookieSecure::Auto,
            data_dir: data.path().to_path_buf(),
            modules_dir: Some(modules.path().to_path_buf()),
            facilitator_course_scope: Default::default(),
            update_check_hours: trainer::server::DEFAULT_UPDATE_CHECK_HOURS,
            downloads_dir: None,
        };
        let clock = Arc::new(ManualClock::new(SystemTime::now()));
        let hooks = ServerHooks {
            clock: clock.clone(),
            log: Arc::new(|_| {}),
            ..ServerHooks::default()
        };
        let state =
            AppState::server_with(Arc::new(SharedModules::new(loaded, errors)), config, hooks)
                .unwrap();
        Server {
            app: app(state.clone()),
            state,
            clock,
            _data: data,
            _modules: modules,
        }
    }

    fn server(&self) -> &trainer::server::ServerState {
        self.state.server.as_deref().unwrap()
    }

    fn user(&self, name: &str) -> User {
        self.server()
            .accounts
            .create_user(
                name,
                name,
                Some("correct horse battery staple"),
                &[UserRole::Learner],
            )
            .unwrap()
    }

    fn now(&self) -> i64 {
        trainer::accounts::unix_seconds(self.clock.now())
    }

    fn cookie(&self, user: &User) -> String {
        let (secret, _) = self.server().sessions.create(&user.id).unwrap();
        format!("{SESSION_COOKIE}={secret}")
    }

    async fn call(&self, c: Call<'_>) -> (StatusCode, Value) {
        send(&self.app, HOST, c).await
    }

    /// A browser on the server: the signed-in user's `/api/prefs`.
    async fn prefs(&self, user: &User, method: &str, body: Option<Value>) -> (StatusCode, Value) {
        self.call(Call {
            method,
            path: "/api/prefs",
            origin: Some(ORIGIN),
            cookie: Some(self.cookie(user)),
            body,
            ..Call::default()
        })
        .await
    }

    /// Pairs a device for `user`; returns its token.
    async fn pair(&self, user: &User) -> String {
        let key = self.server().devices.new_pairing_key(&user.id).unwrap().0;
        let (status, v) = self
            .call(Call {
                method: "POST",
                path: "/api/sync/pair",
                auth: Some(format!("Pairing {key}")),
                body: Some(json!({
                    "device_id": "install-a",
                    "device_name": "Alex's MacBook",
                    "local_learner_id": "local-a",
                })),
                ..Call::default()
            })
            .await;
        assert_eq!(status, StatusCode::OK, "{}", v["error"]);
        v["device_token"].as_str().unwrap().to_string()
    }

    /// A device's pull, sending `agent` as its `User-Agent` (`None`: none).
    async fn pull(&self, token: &str, agent: Option<&str>) -> Value {
        let (status, v) = self
            .call(Call {
                method: "GET",
                path: "/api/sync/pull",
                auth: Some(format!("Bearer {token}")),
                agent,
                ..Call::default()
            })
            .await;
        assert_eq!(status, StatusCode::OK, "{v}");
        v
    }

    async fn push(&self, token: &str, agent: Option<&str>, prefs: Value, at: i64) -> Value {
        let (status, v) = self
            .call(Call {
                method: "POST",
                path: "/api/sync/push",
                auth: Some(format!("Bearer {token}")),
                agent,
                body: Some(json!({"prefs": {"json": prefs, "updated_at": at}})),
                ..Call::default()
            })
            .await;
        assert_eq!(status, StatusCode::OK, "{v}");
        v
    }
}

/// A local app, not paired, with one profile.
struct Local {
    app: Router,
    state: AppState,
    who: String,
    _data: tempfile::TempDir,
}

impl Local {
    fn new() -> Self {
        let data = tempfile::tempdir().unwrap();
        let dev = data.path().join("dev-modules");
        std::fs::create_dir_all(&dev).unwrap();
        let (modules, _) = SharedModules::library(LibrarySource::Local {
            modules_dir: dev,
            data_dir: Some(data.path().to_path_buf()),
        });
        let state = AppState::local(Arc::new(modules), data.path(), 4815, None).unwrap();
        let who = state.store.create_learner("Alex").unwrap().id;
        Local {
            app: app(state.clone()),
            state,
            who,
            _data: data,
        }
    }

    async fn call(&self, method: &str, path: &str, body: Option<Value>) -> (StatusCode, Value) {
        send(
            &self.app,
            LOCAL_HOST,
            Call {
                method,
                path,
                origin: Some(LOCAL_ORIGIN),
                cookie: Some(format!("{PROFILE_COOKIE}={}", self.who)),
                body,
                ..Call::default()
            },
        )
        .await
    }

    /// The stored JSON, as the sync client would push it.
    fn stored(&self) -> Value {
        let sync = self.state.sync.as_ref().unwrap().sync_store();
        let (json, _, _) = sync.prefs_json(&self.who).unwrap().unwrap();
        Value::Object(json)
    }
}

const LEGACY_SAVE: fn() -> Value =
    || json!({"game": false, "editor_font_px": 16, "reduced_motion": null});

#[test]
fn prefs_accepts_practice_os() {
    for os in [
        "windows",
        "macos",
        "linux-apt",
        "linux-dnf",
        "linux-pacman",
        "linux-other",
    ] {
        let p: Prefs = serde_json::from_value(json!({"practice_os": os})).unwrap();
        assert_eq!(p.practice_os.as_deref(), Some(os));
        assert_eq!(p.problem(), None, "{os}");
    }
    // Both new fields default: detect, and the same computer.
    let p: Prefs = serde_json::from_value(json!({})).unwrap();
    assert_eq!(p.practice_os, None);
    assert!(!p.other_computer);
    let p: Prefs = serde_json::from_value(json!({"other_computer": true})).unwrap();
    assert!(p.other_computer);
    // A key some later app adds is read past, not refused.
    let p: Prefs = serde_json::from_value(json!({"colour": "red", "game": false})).unwrap();
    assert_eq!(p.game, Some(false));
}

#[test]
fn prefs_rejects_unknown_os_name() {
    let p: Prefs = serde_json::from_value(json!({"practice_os": "beos"})).unwrap();
    let problem = p.problem().expect("an unknown OS is a problem");
    assert!(
        problem.contains("windows") && problem.contains("linux-other"),
        "{problem}"
    );
    // The right type is still required.
    assert!(serde_json::from_value::<Prefs>(json!({"other_computer": "yes"})).is_err());
}

#[tokio::test]
async fn put_and_get_practice_os_on_the_server() {
    let s = Server::new();
    let alex = s.user("alex");
    let (status, v) = s
        .prefs(
            &alex,
            "PUT",
            Some(json!({"practice_os": "windows", "other_computer": true})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["practice_os"], "windows");
    assert_eq!(v["other_computer"], true);
    let (_, v) = s.prefs(&alex, "GET", None).await;
    assert_eq!(v["practice_os"], "windows");
    assert_eq!(v["other_computer"], true);
    // "Detect automatically" is stored as no choice.
    let (status, v) = s
        .prefs(&alex, "PUT", Some(json!({"practice_os": null})))
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["practice_os"], Value::Null);
    assert_eq!(v["other_computer"], true, "a key left out is kept");
    // An unknown OS is a 422, and nothing changes.
    let (status, v) = s
        .prefs(&alex, "PUT", Some(json!({"practice_os": "beos"})))
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    let (status, _) = s.prefs(&alex, "PUT", Some(json!([1, 2]))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn old_client_put_keeps_practice_os() {
    let s = Server::new();
    let alex = s.user("alex");
    let (status, _) = s
        .prefs(
            &alex,
            "PUT",
            Some(json!({"practice_os": "windows", "other_computer": true})),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    // A page from an older app (still open in a tab) saves only the keys
    // it knows.
    let (status, v) = s.prefs(&alex, "PUT", Some(LEGACY_SAVE())).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["practice_os"], "windows");
    let (_, v) = s.prefs(&alex, "GET", None).await;
    assert_eq!(v["practice_os"], "windows");
    assert_eq!(v["other_computer"], true);
    assert_eq!(v["game"], false);
    assert_eq!(v["editor_font_px"], 16);

    // A 0.7.1 app's sync push, later than the stored save, the same.
    let token = s.pair(&alex).await;
    let v = s
        .push(
            &token,
            Some("trainer/0.7.1"),
            json!({"game": null, "editor_font_px": 20, "reduced_motion": true}),
            s.now() + 10,
        )
        .await;
    assert_eq!(v["prefs"], "stored");
    let (stored, _) = s.server().prefs.get(&alex.id).unwrap().unwrap();
    assert_eq!(stored.practice_os.as_deref(), Some("windows"));
    assert!(stored.other_computer);
    assert_eq!(stored.editor_font_px, Some(20));
    assert_eq!(stored.game, None);
}

#[tokio::test]
async fn old_client_get_omits_new_fields() {
    let s = Server::new();
    let alex = s.user("alex");
    let token = s.pair(&alex).await;
    s.push(
        &token,
        Some("trainer/0.10.0"),
        json!({"game": false, "practice_os": "linux-dnf", "other_computer": true}),
        s.now() - 5,
    )
    .await;
    for old in [
        Some("trainer/0.7.1"),
        Some("trainer/0.9.9"),
        None,
        Some("curl/8.5.0"),
    ] {
        let v = s.pull(&token, old).await;
        let prefs = &v["prefs"]["json"];
        let keys: Vec<&String> = prefs.as_object().unwrap().keys().collect();
        assert!(
            !keys
                .iter()
                .any(|k| *k == "practice_os" || *k == "other_computer"),
            "{old:?}: {prefs}"
        );
        assert_eq!(prefs["game"], false);
        // It parses as a 0.7.1 app parses it.
        let parsed: OldPrefs = serde_json::from_value(prefs.clone()).expect("old apps read it");
        assert_eq!(parsed.game, Some(false));
    }
    for new in ["trainer/0.10.0", "trainer/0.10.1", "trainer/1.0.0"] {
        let v = s.pull(&token, Some(new)).await;
        assert_eq!(v["prefs"]["json"]["practice_os"], "linux-dnf", "{new}");
        assert_eq!(v["prefs"]["json"]["other_computer"], true, "{new}");
    }
}

#[tokio::test]
async fn unknown_keys_are_kept_and_only_newer_apps_get_them() {
    let s = Server::new();
    let alex = s.user("alex");
    let token = s.pair(&alex).await;
    // A later app's key reaches this server and is kept.
    let v = s
        .push(
            &token,
            Some("trainer/0.12.0"),
            json!({"game": false, "colour": "red"}),
            s.now() - 20,
        )
        .await;
    assert_eq!(v["prefs"], "stored");
    // An older app's save after it leaves it in place.
    s.push(
        &token,
        Some("trainer/0.7.1"),
        json!({"game": null, "editor_font_px": null, "reduced_motion": null}),
        s.now() - 10,
    )
    .await;
    let v = s.pull(&token, Some("trainer/0.12.0")).await;
    assert_eq!(v["prefs"]["json"]["colour"], "red");
    assert_eq!(v["prefs"]["json"]["game"], Value::Null);
    // And an older app never sees it.
    let v = s.pull(&token, Some("trainer/0.7.1")).await;
    assert!(v["prefs"]["json"].get("colour").is_none(), "{v}");
    // A browser save keeps it too.
    let (status, _) = s
        .prefs(&alex, "PUT", Some(json!({"practice_os": "macos"})))
        .await;
    assert_eq!(status, StatusCode::OK);
    let v = s.pull(&token, Some("trainer/0.12.0")).await;
    assert_eq!(v["prefs"]["json"]["colour"], "red");
    assert_eq!(v["prefs"]["json"]["practice_os"], "macos");
}

#[tokio::test]
async fn oversized_preferences_are_refused() {
    let s = Server::new();
    let alex = s.user("alex");
    let big = "x".repeat(8 * 1024);
    let (status, v) = s.prefs(&alex, "PUT", Some(json!({"colour": big}))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    let token = s.pair(&alex).await;
    let (status, _) = s
        .call(Call {
            method: "POST",
            path: "/api/sync/push",
            auth: Some(format!("Bearer {token}")),
            body: Some(json!({"prefs": {"json": {"colour": big}, "updated_at": s.now()}})),
            ..Call::default()
        })
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    // Many small saves can't grow the stored row past the cap either.
    let chunk = "y".repeat(1500);
    let mut refused = false;
    for i in 0..8 {
        let (status, _) = s
            .prefs(&alex, "PUT", Some(json!({ format!("k{i}"): chunk })))
            .await;
        if status == StatusCode::UNPROCESSABLE_ENTITY {
            refused = true;
            break;
        }
        assert_eq!(status, StatusCode::OK);
    }
    assert!(refused, "the merged preferences have a cap");
}

#[tokio::test]
async fn unpaired_local_app_keeps_practice_os_and_merges() {
    let local = Local::new();
    let (status, v) = local
        .call(
            "PUT",
            "/api/prefs",
            Some(json!({"practice_os": "macos", "other_computer": false})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let (_, v) = local.call("GET", "/api/prefs", None).await;
    assert_eq!(v["practice_os"], "macos");
    // An older page's save keeps it.
    let (status, _) = local.call("PUT", "/api/prefs", Some(LEGACY_SAVE())).await;
    assert_eq!(status, StatusCode::OK);
    let (_, v) = local.call("GET", "/api/prefs", None).await;
    assert_eq!(v["practice_os"], "macos");
    assert_eq!(v["game"], false);
    // A later app's key, kept in the profile's store for the next push.
    let (status, _) = local
        .call("PUT", "/api/prefs", Some(json!({"colour": "red"})))
        .await;
    assert_eq!(status, StatusCode::OK);
    let stored = local.stored();
    assert_eq!(stored["colour"], "red");
    assert_eq!(stored["practice_os"], "macos");
    let (status, _) = local
        .call("PUT", "/api/prefs", Some(json!({"practice_os": "amiga"})))
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn app_info_names_the_local_apps_os() {
    let local = Local::new();
    let (status, v) = local.call("GET", "/api/me", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(v["os"], trainer::platform::os_family());
    assert!(["windows", "macos", "linux"].contains(&v["os"].as_str().unwrap()));
    // The server runs nobody's practice: it names no OS.
    let s = Server::new();
    let alex = s.user("alex");
    let (status, v) = s
        .call(Call {
            method: "GET",
            path: "/api/me",
            origin: Some(ORIGIN),
            cookie: Some(s.cookie(&alex)),
            ..Call::default()
        })
        .await;
    assert_eq!(status, StatusCode::OK);
    assert!(v.get("os").is_none(), "{v}");
}

#[test]
fn os_names_match_the_page() {
    let js = std::fs::read_to_string("web/practice_os.js").unwrap();
    let line = js
        .lines()
        .find(|l| l.starts_with("export const OS_NAMES"))
        .expect("practice_os.js names the OSes");
    let quoted: Vec<String> = trainer::accounts::prefs::OS_NAMES
        .iter()
        .map(|n| format!("\"{n}\""))
        .collect();
    assert!(line.contains(&format!("[{}]", quoted.join(", "))), "{line}");
}

// ---------- fix round 1 ----------

#[tokio::test]
async fn other_computer_null_means_false() {
    let p: Prefs = serde_json::from_value(json!({"other_computer": null})).unwrap();
    assert!(!p.other_computer);
    let s = Server::new();
    let alex = s.user("alex");
    s.prefs(&alex, "PUT", Some(json!({"other_computer": true})))
        .await;
    let (status, v) = s
        .prefs(&alex, "PUT", Some(json!({"other_computer": null})))
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["other_computer"], false);
    let (_, v) = s.prefs(&alex, "GET", None).await;
    assert_eq!(v["other_computer"], false);
}

#[test]
fn null_removes_an_unknown_key_and_keeps_a_known_one() {
    use trainer::accounts::prefs::merge;
    let stored = r#"{"colour":"red","shape":"round","practice_os":"macos","game":false}"#;
    let incoming = json!({"colour": null, "practice_os": null});
    let (merged, prefs) = merge(Some(stored), incoming.as_object().unwrap()).unwrap();
    assert!(!merged.contains_key("colour"), "{merged:?}");
    assert_eq!(merged["shape"], "round", "an unknown key not sent stays");
    // A known key set to null stays as an explicit null (it clears it).
    assert_eq!(merged.get("practice_os"), Some(&Value::Null));
    assert_eq!(prefs.practice_os, None);
    assert_eq!(merged["game"], false);
    // An unknown key never stored, sent as null, isn't added.
    let (merged, _) = merge(None, json!({"size": null}).as_object().unwrap()).unwrap();
    assert!(merged.is_empty(), "{merged:?}");
}

#[test]
fn known_keys_are_the_prefs_fields() {
    let fields = serde_json::to_value(Prefs::default()).unwrap();
    let mut fields: Vec<&str> = fields
        .as_object()
        .unwrap()
        .keys()
        .map(|k| k.as_str())
        .collect();
    let mut known = trainer::accounts::prefs::KNOWN_KEYS.to_vec();
    fields.sort_unstable();
    known.sort_unstable();
    assert_eq!(fields, known);
}

/// `PrefsStore::set` reads, merges and writes in one IMMEDIATE transaction:
/// a sync push holding the write lock (another connection, as the push's
/// `store.write` is) is waited for, and its change is merged, not lost.
/// The save starts while the push holds the lock; with the read outside
/// the transaction it would read the row before the push and write that
/// back over it. With the transaction it passes whatever the timing.
#[test]
fn set_waits_for_a_concurrent_push() {
    use trainer::accounts::prefs::{set_if_newer_in, PrefsStore};
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("progress.db");
    let store = Arc::new(PrefsStore::open(&db).unwrap());
    store.set("u1", &json!({"game": false}), 100).unwrap();

    let mut push = trainer::db::open(&db).unwrap();
    let tx = push
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .unwrap();
    let saver = {
        let store = store.clone();
        std::thread::spawn(move || {
            store
                .set("u1", &json!({"editor_font_px": 18}), 300)
                .unwrap()
        })
    };
    // Long enough for the save to be waiting on the lock.
    std::thread::sleep(std::time::Duration::from_millis(300));
    assert!(set_if_newer_in(&tx, "u1", &json!({"practice_os": "windows"}), 200).unwrap());
    tx.commit().unwrap();
    let saved = saver.join().unwrap();
    assert_eq!(
        saved.practice_os.as_deref(),
        Some("windows"),
        "the push's change was lost"
    );
    assert_eq!(saved.editor_font_px, Some(18));
    let (now, at) = store.get("u1").unwrap().unwrap();
    assert_eq!(now.practice_os.as_deref(), Some("windows"));
    assert_eq!(now.game, Some(false));
    assert_eq!(at, 300);
}
