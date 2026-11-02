//! Device pairing and the server's sync API (design §3.4, §3.11).
//!
//! Devices call `/api/sync/*` with `Authorization` and no cookie or
//! Origin, like the local app does. No assertion message prints a key or
//! a token.

use std::collections::HashSet;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;
use trainer::accounts::invite::InvitePurpose;
use trainer::accounts::token::digest;
use trainer::accounts::{Clock, ManualClock, User, UserRole};
use trainer::module::load_modules;
use trainer::server::{CookieSecure, ServerConfig, ServerHooks};
use trainer::web::auth::SESSION_COOKIE;
use trainer::web::{app, AppState, SharedModules};

const HOST: &str = "192.168.1.22:8747";
const ORIGIN: &str = "http://192.168.1.22:8747";
const GOOD_PASSWORD: &str = "correct horse battery staple";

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

fn now() -> i64 {
    trainer::accounts::unix_seconds(SystemTime::now())
}

/// One request's parts; `None` leaves the header out.
#[derive(Default)]
struct Call<'a> {
    method: &'a str,
    path: &'a str,
    origin: Option<&'a str>,
    cookie: Option<&'a str>,
    auth: Option<String>,
    body: Option<Value>,
}

struct Server {
    app: Router,
    state: AppState,
    clock: Arc<ManualClock>,
    log: Arc<Mutex<Vec<String>>>,
    _data: tempfile::TempDir,
    _modules: tempfile::TempDir,
}

impl Server {
    fn new() -> Self {
        let modules = tempfile::tempdir().unwrap();
        copy_dir(Path::new("tests/fixtures_server"), modules.path());
        // The story fixture, for the story path and detail tests.
        copy_dir(
            Path::new("tests/fixtures_story/basic"),
            &modules.path().join("adventure_basic"),
        );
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
        let log = Arc::new(Mutex::new(Vec::new()));
        let sink = log.clone();
        let hooks = ServerHooks {
            clock: clock.clone(),
            log: Arc::new(move |line| sink.lock().unwrap().push(line)),
            ..ServerHooks::default()
        };
        let state =
            AppState::server_with(Arc::new(SharedModules::new(loaded, errors)), config, hooks)
                .unwrap();
        Server {
            app: app(state.clone()),
            state,
            clock,
            log,
            _data: data,
            _modules: modules,
        }
    }

    fn server(&self) -> &trainer::server::ServerState {
        self.state.server.as_deref().unwrap()
    }

    fn user(&self, username: &str, roles: &[UserRole]) -> User {
        self.server()
            .accounts
            .create_user(username, username, Some(GOOD_PASSWORD), roles)
            .unwrap()
    }

    fn cookie(&self, user: &User) -> String {
        let (secret, _) = self.server().sessions.create(&user.id).unwrap();
        format!("{SESSION_COOKIE}={secret}")
    }

    fn now(&self) -> i64 {
        trainer::accounts::unix_seconds(self.clock.now())
    }

    async fn call(&self, c: Call<'_>) -> (StatusCode, Value) {
        let mut req = Request::builder()
            .method(c.method)
            .uri(c.path)
            .header("host", HOST);
        if let Some(o) = c.origin {
            req = req.header("origin", o);
        }
        if let Some(k) = c.cookie {
            req = req.header("cookie", k);
        }
        if let Some(a) = &c.auth {
            req = req.header("authorization", a);
        }
        let req = match c.body {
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

    /// A pairing key made through the account page's route.
    async fn key(&self, user: &User) -> String {
        let cookie = self.cookie(user);
        let (status, v) = self
            .call(Call {
                method: "POST",
                path: "/api/account/pairing-keys",
                origin: Some(ORIGIN),
                cookie: Some(&cookie),
                ..Call::default()
            })
            .await;
        assert_eq!(status, StatusCode::OK, "{}", v["error"]);
        v["key"].as_str().unwrap().to_string()
    }

    /// `POST /api/sync/pair` as the local app sends it: no Origin, no cookie.
    async fn pair_with(&self, key: &str, local: &str) -> (StatusCode, Value) {
        self.call(Call {
            method: "POST",
            path: "/api/sync/pair",
            auth: Some(format!("Pairing {key}")),
            body: Some(json!({
                "device_id": format!("install-{local}"),
                "device_name": "Alex's MacBook",
                "local_learner_id": local,
            })),
            ..Call::default()
        })
        .await
    }

    /// Pairs a device for `user` linking `local`; returns its token.
    async fn pair(&self, user: &User, local: &str) -> String {
        let key = self.key(user).await;
        let (status, v) = self.pair_with(&key, local).await;
        assert_eq!(status, StatusCode::OK, "{}", v["error"]);
        v["device_token"].as_str().unwrap().to_string()
    }

    async fn push(&self, token: &str, body: Value) -> (StatusCode, Value) {
        self.call(Call {
            method: "POST",
            path: "/api/sync/push",
            auth: Some(format!("Bearer {token}")),
            body: Some(body),
            ..Call::default()
        })
        .await
    }

    async fn pull(&self, token: &str, query: &str) -> (StatusCode, Value) {
        let path = format!("/api/sync/pull{query}");
        self.call(Call {
            method: "GET",
            path: &path,
            auth: Some(format!("Bearer {token}")),
            ..Call::default()
        })
        .await
    }

    fn log_text(&self) -> String {
        self.log.lock().unwrap().join("\n")
    }
}

fn event(id: &str, learner: &str, kind: &str, detail: Value) -> Value {
    json!({
        "event_id": id,
        "learner_id": learner,
        "device_id": "mac",
        "module_id": "mem",
        "module_version": "0.1.0",
        "lesson_id": "mem/01-answer",
        "kind": kind,
        "detail": detail,
        "at": now() - 3600,
    })
}

fn passed(id: &str, learner: &str) -> Value {
    event(id, learner, "passed", json!({"revision": 1}))
}

fn link(id: &str, local: &str, server: &str) -> Value {
    event(
        id,
        local,
        "learner_linked",
        json!({"local_id": local, "server_id": server}),
    )
}

fn file(name: &str, content: &str, edited_at: i64, base_seq: Option<i64>) -> Value {
    json!({
        "module_id": "mem",
        "lesson_key": "03-notes",
        "revision": 1,
        "name": name,
        "content": content,
        "edited_at": edited_at,
        "base_seq": base_seq,
    })
}

fn ids(events: &Value) -> Vec<String> {
    events
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["event_id"].as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn pairing_key_single_use_and_expires() {
    let s = Server::new();
    let alex = s.user("alex", &[UserRole::Learner]);
    let cookie = s.cookie(&alex);
    let (status, v) = s
        .call(Call {
            method: "POST",
            path: "/api/account/pairing-keys",
            origin: Some(ORIGIN),
            cookie: Some(&cookie),
            ..Call::default()
        })
        .await;
    assert_eq!(status, StatusCode::OK);
    let key = v["key"].as_str().unwrap().to_string();
    // Ten Crockford base32 characters, shown in two groups of five.
    assert_eq!(key.len(), 11);
    assert_eq!(&key[5..6], "-");
    assert!(key
        .chars()
        .filter(|c| *c != '-')
        .all(|c| "0123456789ABCDEFGHJKMNPQRSTVWXYZ".contains(c)));
    assert_eq!(v["expires_at"], s.now() + 600);
    // Sync is HTTPS only: a LAN http:// origin is never offered (R1).
    assert!(v["pair_url"].is_null(), "{v}");

    // Typed in lower case without the dash, it still works, once.
    let typed = key.replace('-', "").to_lowercase();
    assert_eq!(s.pair_with(&typed, "local-a").await.0, StatusCode::OK);
    let (status, v) = s.pair_with(&key, "local-a").await;
    assert_eq!(
        status,
        StatusCode::UNAUTHORIZED,
        "a used key: {}",
        v["error"]
    );

    // A key left for more than 10 minutes is gone.
    let late = s.key(&alex).await;
    s.clock.advance(Duration::from_secs(601));
    assert_eq!(
        s.pair_with(&late, "local-a").await.0,
        StatusCode::UNAUTHORIZED
    );

    // At most five live keys at once.
    for _ in 0..5 {
        s.key(&alex).await;
    }
    let (status, _) = s
        .call(Call {
            method: "POST",
            path: "/api/account/pairing-keys",
            origin: Some(ORIGIN),
            cookie: Some(&cookie),
            ..Call::default()
        })
        .await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);

    // Making a key needs a session.
    let (status, _) = s
        .call(Call {
            method: "POST",
            path: "/api/account/pairing-keys",
            origin: Some(ORIGIN),
            ..Call::default()
        })
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn pair_works_without_origin_using_pairing_header() {
    let s = Server::new();
    let alex = s.user("alex", &[UserRole::Learner]);
    let key = s.key(&alex).await;
    let (status, v) = s.pair_with(&key, "local-a").await;
    assert_eq!(status, StatusCode::OK, "{}", v["error"]);
    assert!(v["device_token"].as_str().is_some_and(|t| t.len() == 43));
    assert_eq!(v["user"], json!({"id": alex.id, "display_name": "alex"}));
    assert_eq!(
        s.state.store.link_owner("local-a").unwrap().as_deref(),
        Some(alex.id.as_str())
    );

    // The key in the body, or under another scheme, is not a pairing.
    let key = s.key(&alex).await;
    let (status, _) = s
        .call(Call {
            method: "POST",
            path: "/api/sync/pair",
            auth: Some(format!("Bearer {key}")),
            body: Some(json!({
                "device_id": "d", "device_name": "n", "local_learner_id": "local-a"
            })),
            ..Call::default()
        })
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    // Without any Authorization header the guard wants an Origin.
    let (status, _) = s
        .call(Call {
            method: "POST",
            path: "/api/sync/pair",
            body: Some(json!({
                "device_id": "d", "device_name": "n", "local_learner_id": "local-a"
            })),
            ..Call::default()
        })
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn pair_is_rate_limited_per_client_ip() {
    let s = Server::new();
    let alex = s.user("alex", &[UserRole::Learner]);
    for _ in 0..5 {
        let (status, _) = s.pair_with("AAAAA-AAAAA", "local-a").await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }
    let key = s.key(&alex).await;
    let (status, _) = s.pair_with(&key, "local-a").await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "locked out");
    s.clock.advance(Duration::from_secs(3));
    let (status, _) = s.pair_with(&key, "local-a").await;
    assert_eq!(
        status,
        StatusCode::OK,
        "the lock passed and the key was unused"
    );
}

#[tokio::test]
async fn device_token_stored_hashed_and_revocable() {
    let s = Server::new();
    let alex = s.user("alex", &[UserRole::Learner]);
    let key = s.key(&alex).await;
    let (_, v) = s.pair_with(&key, "local-a").await;
    let token = v["device_token"].as_str().unwrap().to_string();

    // Neither the key nor the token is stored or logged; only digests.
    let db = rusqlite::Connection::open(s.state.data_dir.join("progress.db")).unwrap();
    let rows: Vec<(String, String, String)> = db
        .prepare("SELECT id, name, token_digest FROM devices")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(rows.len(), 1);
    let (device_id, name, token_digest) = rows[0].clone();
    assert_eq!(name, "Alex's MacBook");
    assert!(
        token_digest == digest(&token),
        "the token's digest is stored"
    );
    let key_digests: Vec<String> = db
        .prepare("SELECT id_digest FROM pairing_keys")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let canonical = key.replace('-', "");
    assert!(key_digests.contains(&digest(&canonical)));
    let dump: String = db
        .prepare("SELECT quote(id) || quote(user_id) || quote(client_device_id) || quote(name) || quote(token_digest) FROM devices")
        .unwrap()
        .query_row([], |r| r.get(0))
        .unwrap();
    assert!(!dump.contains(&token), "the token itself is not stored");
    let log = s.log_text();
    assert!(log.contains("paired device"), "pairing is logged");
    assert!(!log.contains(&token) && !log.contains(&canonical) && !log.contains(&key));

    assert_eq!(s.pull(&token, "").await.0, StatusCode::OK);

    // The owner sees the device; another user can't revoke it.
    let cookie = s.cookie(&alex);
    let (status, list) = s
        .call(Call {
            method: "GET",
            path: "/api/account/devices",
            cookie: Some(&cookie),
            ..Call::default()
        })
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list[0]["id"], device_id.as_str());
    assert_eq!(list[0]["revoked"], false);
    assert!(list[0].get("token_digest").is_none());
    let revoke = format!("/api/account/devices/{device_id}/revoke");
    let bea = s.user("bea", &[UserRole::Learner]);
    let bea_cookie = s.cookie(&bea);
    let (status, _) = s
        .call(Call {
            method: "POST",
            path: &revoke,
            origin: Some(ORIGIN),
            cookie: Some(&bea_cookie),
            ..Call::default()
        })
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(s.pull(&token, "").await.0, StatusCode::OK);

    let (status, _) = s
        .call(Call {
            method: "POST",
            path: &revoke,
            origin: Some(ORIGIN),
            cookie: Some(&cookie),
            ..Call::default()
        })
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(s.pull(&token, "").await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(
        s.push(&token, json!({"events": []})).await.0,
        StatusCode::UNAUTHORIZED
    );

    // Unpair revokes the calling device's own token.
    let token = s.pair(&alex, "local-a").await;
    let (status, _) = s
        .call(Call {
            method: "POST",
            path: "/api/sync/unpair",
            auth: Some(format!("Bearer {token}")),
            ..Call::default()
        })
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(s.pull(&token, "").await.0, StatusCode::UNAUTHORIZED);
}

/// Ruling (Alex, 2026-10-18), replacing the brief's re-enable test:
/// disabling a user revokes their devices, and re-enabling them does not
/// bring the tokens back.
#[tokio::test]
async fn disabled_user_device_tokens_revoked() {
    let s = Server::new();
    let alex = s.user("alex", &[UserRole::Learner]);
    let token = s.pair(&alex, "local-a").await;
    let accounts = &s.server().accounts;
    accounts.set_disabled(&alex.id, true).unwrap();
    assert_eq!(s.pull(&token, "").await.0, StatusCode::UNAUTHORIZED);
    let (status, _) = s
        .push(&token, json!({"events": [passed("e1", "local-a")]}))
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(s.state.store.events_for(&alex.id).unwrap().is_empty());
    accounts.set_disabled(&alex.id, false).unwrap();
    assert_eq!(
        s.pull(&token, "").await.0,
        StatusCode::UNAUTHORIZED,
        "still revoked after re-enabling"
    );
    let list = s.server().devices.list(&alex.id).unwrap();
    assert!(list.iter().all(|d| d.revoked));

    // A disabled user's key can't pair a new device either.
    let key = s.key(&alex).await;
    accounts.set_disabled(&alex.id, true).unwrap();
    assert_eq!(
        s.pair_with(&key, "local-b").await.0,
        StatusCode::UNAUTHORIZED
    );
    accounts.set_disabled(&alex.id, false).unwrap();

    // The admin's PATCH path (`update`) revokes too; pairing again works.
    let token = s.pair(&alex, "local-a").await;
    assert_eq!(s.pull(&token, "").await.0, StatusCode::OK);
    let disable = trainer::accounts::UserChange {
        disabled: Some(true),
        ..Default::default()
    };
    accounts.update(&alex.id, &disable).unwrap();
    let enable = trainer::accounts::UserChange {
        disabled: Some(false),
        ..Default::default()
    };
    accounts.update(&alex.id, &enable).unwrap();
    assert_eq!(s.pull(&token, "").await.0, StatusCode::UNAUTHORIZED);
}

/// Decision (Task 8): a password change or reset revokes every device,
/// because a reset is the "I lost my laptop" path. So does disabling
/// (above).
#[tokio::test]
async fn password_reset_revokes_device_tokens() {
    let s = Server::new();
    let alex = s.user("alex", &[UserRole::Learner]);
    let token = s.pair(&alex, "local-a").await;
    s.server()
        .accounts
        .set_password(&alex.id, "another long passphrase here")
        .unwrap();
    assert_eq!(s.pull(&token, "").await.0, StatusCode::UNAUTHORIZED);

    // The same through a reset link.
    let token = s.pair(&alex, "local-a").await;
    let admin = s.user("ada", &[UserRole::Admin]);
    let secret = s
        .server()
        .invites
        .issue(&alex.id, InvitePurpose::Reset, &admin.id)
        .unwrap();
    s.server()
        .invites
        .redeem(&secret, "yet another long passphrase")
        .unwrap();
    assert_eq!(s.pull(&token, "").await.0, StatusCode::UNAUTHORIZED);
    // Pairing again works.
    let token = s.pair(&alex, "local-a").await;
    assert_eq!(s.pull(&token, "").await.0, StatusCode::OK);
}

#[tokio::test]
async fn push_is_idempotent_on_event_id() {
    let s = Server::new();
    let alex = s.user("alex", &[UserRole::Learner]);
    let token = s.pair(&alex, "local-a").await;
    let batch = json!({"events": [
        link("l1", "local-a", &alex.id),
        passed("e1", "local-a"),
        passed("e2", &alex.id),
    ]});
    let (status, v) = s.push(&token, batch.clone()).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["accepted"], 3);
    assert_eq!(v["duplicate"], 0);
    assert_eq!(v["rejected"], json!([]));
    let (status, v) = s.push(&token, batch).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(v["accepted"], 0);
    assert_eq!(v["duplicate"], 3);
    assert_eq!(s.state.store.events_for(&alex.id).unwrap().len(), 3);
}

#[tokio::test]
async fn push_rejects_foreign_learner_events() {
    let s = Server::new();
    let alex = s.user("alex", &[UserRole::Learner]);
    let bea = s.user("bea", &[UserRole::Learner]);
    let token = s.pair(&alex, "local-a").await;
    let _bea_token = s.pair(&bea, "local-b").await;
    let (status, v) = s
        .push(
            &token,
            json!({"events": [
                passed("own", &alex.id),
                passed("theirs", &bea.id),
                passed("their-local", "local-b"),
                passed("unlinked", "local-x"),
            ]}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["accepted"], 1);
    let rejected: Vec<&str> = v["rejected"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["event_id"].as_str().unwrap())
        .collect();
    assert_eq!(rejected, ["theirs", "their-local", "unlinked"]);
    assert!(s.state.store.events_for(&bea.id).unwrap().is_empty());
    assert!(s.state.store.events_for("local-b").unwrap().is_empty());
    assert!(s.state.store.events_for("local-x").unwrap().is_empty());
    assert_eq!(ids(&s.pull(&token, "").await.1["events"]), ["own"]);
}

#[tokio::test]
async fn link_cannot_claim_another_users_id() {
    let s = Server::new();
    let alex = s.user("alex", &[UserRole::Learner]);
    let bea = s.user("bea", &[UserRole::Learner]);
    let token = s.pair(&alex, "local-a").await;
    // Bea's laptop is paired, so local-b is linked to her.
    let _ = s.pair(&bea, "local-b").await;
    let (status, v) = s
        .push(
            &token,
            json!({"events": [
                // A server_id that isn't the device's user.
                link("to-bea", "local-a", &bea.id),
                // A local id already linked to Bea.
                link("bea-local", "local-b", &alex.id),
                // Bea's own server id, as if it were a local one.
                link("bea-id", &bea.id, &alex.id),
                // Events riding on those links.
                passed("via-bea-local", "local-b"),
                passed("via-bea-id", &bea.id),
            ]}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["accepted"], 0, "{v}");
    assert_eq!(v["rejected"].as_array().unwrap().len(), 5);
    assert_eq!(
        s.state.store.identity_set(&alex.id).unwrap(),
        [alex.id.as_str()]
    );
    assert_eq!(
        s.state.store.link_owner("local-b").unwrap().as_deref(),
        Some(bea.id.as_str())
    );
    assert!(s.state.store.events_for(&bea.id).unwrap().is_empty());

    // Pairing can't claim them either.
    let key = s.key(&alex).await;
    assert_eq!(s.pair_with(&key, "local-b").await.0, StatusCode::CONFLICT);
    let key = s.key(&alex).await;
    assert_eq!(s.pair_with(&key, &bea.id).await.0, StatusCode::CONFLICT);
}

#[tokio::test]
async fn sync_routes_ignore_cookies() {
    let s = Server::new();
    let admin = s.user("ada", &[UserRole::Admin, UserRole::Learner]);
    let cookie = s.cookie(&admin);
    // A session cookie with a good Origin is not a device.
    for (method, path) in [
        ("POST", "/api/sync/push"),
        ("GET", "/api/sync/pull"),
        ("POST", "/api/sync/unpair"),
    ] {
        let (status, _) = s
            .call(Call {
                method,
                path,
                origin: Some(ORIGIN),
                cookie: Some(&cookie),
                body: (method == "POST").then(|| json!({"events": []})),
                ..Call::default()
            })
            .await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{method} {path}");
    }
    // A good token with a cookie and no Origin is stopped by the guard.
    let token = s.pair(&admin, "local-a").await;
    let (status, v) = s
        .call(Call {
            method: "POST",
            path: "/api/sync/push",
            cookie: Some(&cookie),
            auth: Some(format!("Bearer {token}")),
            body: Some(json!({"events": []})),
            ..Call::default()
        })
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(v["error"], "missing origin");
    // The bearer exemption is only for /api/sync/*.
    let (status, _) = s
        .call(Call {
            method: "POST",
            path: "/api/account/pairing-keys",
            auth: Some(format!("Bearer {token}")),
            ..Call::default()
        })
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn sync_routes_not_mounted_in_local_role() {
    let modules = tempfile::tempdir().unwrap();
    copy_dir(Path::new("tests/fixtures_server"), modules.path());
    let data = tempfile::tempdir().unwrap();
    let (loaded, errors) = load_modules(modules.path());
    let state = AppState::local(
        Arc::new(SharedModules::new(loaded, errors)),
        data.path(),
        4800,
        None,
    )
    .unwrap();
    let app = app(state);
    for (origin, want) in [
        (None, StatusCode::FORBIDDEN),
        (Some("http://127.0.0.1:4800"), StatusCode::NOT_FOUND),
    ] {
        for path in ["/api/sync/push", "/api/sync/pair", "/api/sync/unpair"] {
            let mut req = Request::post(path)
                .header("host", "127.0.0.1:4800")
                .header("authorization", "Bearer x")
                .header("content-type", "application/json");
            if let Some(o) = origin {
                req = req.header("origin", o);
            }
            let res = app
                .clone()
                .oneshot(req.body(Body::from("{}")).unwrap())
                .await
                .unwrap();
            assert_eq!(res.status(), want, "{path} with origin {origin:?}");
        }
    }
}

#[tokio::test]
async fn pull_pages_until_done() {
    let s = Server::new();
    let alex = s.user("alex", &[UserRole::Learner]);
    let token = s.pair(&alex, "local-a").await;
    let all: Vec<String> = (0..2500).map(|i| format!("e{i:04}")).collect();
    for chunk in all.chunks(1000) {
        let events: Vec<Value> = chunk.iter().map(|id| passed(id, &alex.id)).collect();
        let (status, v) = s.push(&token, json!({"events": events})).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(v["accepted"], chunk.len());
    }
    // Someone else's events never show up in the pages.
    let bea = s.user("bea", &[UserRole::Learner]);
    let bea_token = s.pair(&bea, "local-b").await;
    s.push(&bea_token, json!({"events": [passed("bea-1", &bea.id)]}))
        .await;

    let mut seen = Vec::new();
    let mut cursor = 0;
    let mut pages = Vec::new();
    loop {
        let (status, v) = s
            .pull(&token, &format!("?events_after={cursor}&limit=1000"))
            .await;
        assert_eq!(status, StatusCode::OK);
        let page = ids(&v["events"]);
        pages.push(page.len());
        seen.extend(page);
        cursor = v["events_next"].as_i64().unwrap();
        if !v["more"].as_bool().unwrap() {
            break;
        }
        assert!(pages.len() < 10, "the pages never end");
    }
    assert_eq!(pages, [1000, 1000, 500]);
    let unique: HashSet<&String> = seen.iter().collect();
    assert_eq!(unique.len(), seen.len(), "no repeats");
    assert_eq!(seen, all, "no gaps, in the order written");
    // Pulling from the end gives nothing and keeps the cursor.
    let (_, v) = s.pull(&token, &format!("?events_after={cursor}")).await;
    assert_eq!(v["events"], json!([]));
    assert_eq!(v["events_next"], cursor);
    assert_eq!(v["more"], false);
    // A bad cursor is a 400.
    assert_eq!(
        s.pull(&token, "?events_after=-1").await.0,
        StatusCode::BAD_REQUEST
    );
}

#[tokio::test]
async fn linked_local_events_count_in_progress() {
    let s = Server::new();
    let alex = s.user("alex", &[UserRole::Learner]);
    let token = s.pair(&alex, "local-a").await;
    let (status, v) = s
        .push(
            &token,
            json!({"events": [link("l1", "local-a", &alex.id), passed("p1", "local-a")]}),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(v["accepted"], 2, "{v}");
    let cookie = s.cookie(&alex);
    let (status, v) = s
        .call(Call {
            method: "GET",
            path: "/api/progress",
            cookie: Some(&cookie),
            ..Call::default()
        })
        .await;
    assert_eq!(status, StatusCode::OK);
    let mem = v["modules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["id"] == "mem")
        .unwrap();
    assert_eq!(mem["done"], 1, "{v}");
    assert_eq!(v["xp"], 20);
    // The lesson page agrees.
    let (_, v) = s
        .call(Call {
            method: "GET",
            path: "/api/modules/mem",
            cookie: Some(&cookie),
            ..Call::default()
        })
        .await;
    assert!(v.to_string().contains("\"done\":true"), "{v}");
    // And the pull carries the local id's events to the user's other devices.
    let other = s.pair(&alex, "local-c").await;
    assert_eq!(ids(&s.pull(&other, "").await.1["events"]), ["l1", "p1"]);
}

#[tokio::test]
async fn push_validates_file_names() {
    let s = Server::new();
    let alex = s.user("alex", &[UserRole::Learner]);
    let token = s.pair(&alex, "local-a").await;
    let at = s.now() - 60;
    for name in [
        "evil.sh",
        "../notes.md",
        "notes.md.conflict",
        "answers.toml",
        "main.py",
    ] {
        let (status, v) = s
            .push(
                &token,
                json!({"events": [passed("p1", &alex.id)], "files": [file(name, "x", at, None)]}),
            )
            .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{name}: {v}");
    }
    let unknown = json!({"module_id": "mem", "lesson_key": "99-nope", "revision": 1,
        "name": "notes.md", "content": "x", "edited_at": at});
    assert_eq!(
        s.push(&token, json!({"files": [unknown]})).await.0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    // A refused push stores nothing, its events included.
    assert!(s.state.store.events_for(&alex.id).unwrap().is_empty());
    assert!(s.server().files.since(&alex.id, 0, 10).unwrap().is_empty());

    let answer = json!({"module_id": "mem", "lesson_key": "01-answer", "revision": 1,
        "name": "answer.txt", "content": "hello", "edited_at": at});
    let (status, v) = s
        .push(
            &token,
            json!({"files": [file("notes.md", "mine", at, None), answer]}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["files"][0]["outcome"], "stored");
    assert_eq!(v["files"][1]["outcome"], "stored");
    let kept = s
        .server()
        .files
        .get(&alex.id, "mem", "03-notes", 1, "notes.md")
        .unwrap()
        .unwrap();
    assert_eq!(kept.content, "mine");
    assert_eq!(kept.device_id, "install-local-a", "the local install's id");
    assert!(!s.state.data_dir.join("work").exists());
}

#[tokio::test]
async fn push_refuses_bad_device_clock() {
    let s = Server::new();
    let alex = s.user("alex", &[UserRole::Learner]);
    let token = s.pair(&alex, "local-a").await;
    let now = s.now();
    for at in [now + 301, now * 1000, now - 401 * 24 * 60 * 60, 0] {
        let (status, v) = s
            .push(
                &token,
                json!({"events": [passed("p1", &alex.id)], "files": [file("notes.md", "x", at, None)]}),
            )
            .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{at}");
        assert_eq!(v["error"], "device clock looks wrong");
    }
    let (status, v) = s
        .push(
            &token,
            json!({"prefs": {"json": {"game": false}, "updated_at": now + 3600}}),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(v["error"], "device clock looks wrong");
    assert!(s.state.store.events_for(&alex.id).unwrap().is_empty());
    assert!(s.server().files.since(&alex.id, 0, 10).unwrap().is_empty());
    assert!(s.server().prefs.get(&alex.id).unwrap().is_none());
    // Inside the window is fine, including a little ahead.
    let (status, v) = s
        .push(
            &token,
            json!({"files": [file("notes.md", "x", now + 299, None)]}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
}

#[tokio::test]
async fn pull_carries_tombstones_and_conflict_resolutions() {
    let s = Server::new();
    let alex = s.user("alex", &[UserRole::Learner]);
    let mac = s.pair(&alex, "local-a").await;
    let pc = s.pair(&alex, "local-b").await;
    let now = s.now();

    let (_, v) = s
        .push(
            &mac,
            json!({"files": [file("notes.md", "v1", now - 100, None)]}),
        )
        .await;
    let base = v["files"][0]["seq"].as_i64().unwrap();
    let (_, v) = s.pull(&pc, "").await;
    assert_eq!(v["files"][0]["content"], "v1");
    let cursor = v["files_next"].as_i64().unwrap();
    assert_eq!(cursor, base);

    // Both edit from `base`. The PC's edit is older, so the stored one
    // wins, and the win is re-stamped: the PC, whose cursor is past the
    // Mac's write, still pulls it.
    let (_, v) = s
        .push(
            &mac,
            json!({"files": [file("notes.md", "mac", now - 10, Some(base))]}),
        )
        .await;
    assert_eq!(v["files"][0]["outcome"], "stored");
    let (_, v) = s.pull(&pc, &format!("?files_after={cursor}")).await;
    let cursor = v["files_next"].as_i64().unwrap();
    let (_, v) = s
        .push(
            &pc,
            json!({"files": [file("notes.md", "pc", now - 50, Some(base))]}),
        )
        .await;
    assert_eq!(v["files"][0]["outcome"], "conflict", "{v}");
    let winner_seq = v["files"][0]["winner_seq"].as_i64().unwrap();
    assert!(winner_seq > cursor);
    let (_, v) = s.pull(&pc, &format!("?files_after={cursor}")).await;
    let names: Vec<(&str, &str)> = v["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| (f["name"].as_str().unwrap(), f["content"].as_str().unwrap()))
        .collect();
    assert_eq!(names, [("notes.md", "mac"), ("notes.md.conflict", "pc")]);
    let cursor = v["files_next"].as_i64().unwrap();

    // A deletion reaches the other device as a tombstone.
    assert!(s
        .server()
        .files
        .delete(&alex.id, "mem", "03-notes", 1, "notes.md.conflict")
        .unwrap());
    let (_, v) = s.pull(&pc, &format!("?files_after={cursor}")).await;
    assert_eq!(v["files"].as_array().unwrap().len(), 1);
    assert_eq!(v["files"][0]["name"], "notes.md.conflict");
    assert_eq!(v["files"][0]["deleted"], true);
    assert_eq!(v["files"][0]["content"], "");
}

#[tokio::test]
async fn prefs_push_last_writer_wins_and_pull_returns_them() {
    let s = Server::new();
    let alex = s.user("alex", &[UserRole::Learner]);
    let token = s.pair(&alex, "local-a").await;
    let now = s.now();
    assert_eq!(s.pull(&token, "").await.1["prefs"], Value::Null);
    let (status, v) = s
        .push(
            &token,
            json!({"prefs": {"json": {"game": false}, "updated_at": now - 100}}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["prefs"], "stored");
    let (_, v) = s
        .push(
            &token,
            json!({"prefs": {"json": {"editor_font_px": 20}, "updated_at": now - 200}}),
        )
        .await;
    assert_eq!(v["prefs"], "older");
    let (_, v) = s.pull(&token, "").await;
    assert_eq!(v["prefs"]["json"]["game"], false);
    assert_eq!(v["prefs"]["updated_at"], now - 100);
    // Invalid preferences are refused.
    let (status, _) = s
        .push(
            &token,
            json!({"prefs": {"json": {"editor_font_px": 99}, "updated_at": now}}),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    // A key this server doesn't know is a later app's: kept, not refused
    // (Plan 10 Task 8). A wrong type is still refused.
    let (status, _) = s
        .push(
            &token,
            json!({"prefs": {"json": {"game": "off"}, "updated_at": now}}),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, v) = s
        .push(
            &token,
            json!({"prefs": {"json": {"colour": "red"}, "updated_at": now}}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["prefs"], "stored");
    // No prefs in a push: `null`.
    let (_, v) = s.push(&token, json!({"events": []})).await;
    assert_eq!(v["prefs"], Value::Null);
}

/// A pushed avatar the server's own standing has locked is dropped from
/// the push, the stored one kept; the rest of the push is kept. An avatar
/// this server doesn't know is a later app's, kept as sent.
#[tokio::test]
async fn a_pushed_locked_avatar_keeps_the_stored_one() {
    let s = Server::new();
    let alex = s.user("alex", &[UserRole::Learner]);
    let token = s.pair(&alex, "local-a").await;
    let now = s.now();
    let lesson = |id: &str, key: &str| {
        let mut e = passed(id, &alex.id);
        e["lesson_id"] = json!(format!("mem/{key}"));
        e
    };
    let stored_avatar = || {
        s.server()
            .prefs
            .get(&alex.id)
            .unwrap()
            .and_then(|(p, _)| p.avatar)
    };
    // One lesson of three: the detective is locked, the teacher too.
    let (status, v) = s
        .push(
            &token,
            json!({
                "events": [lesson("p1", "01-answer")],
                "prefs": {"json": {"avatar": "detective", "game": false}, "updated_at": now - 300},
            }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["accepted"], 1, "{v}");
    assert_eq!(v["prefs"], "stored", "{v}");
    assert_eq!(stored_avatar(), None);
    assert_eq!(
        s.server().prefs.current(&alex.id).unwrap().game,
        Some(false)
    );
    let (status, v) = s
        .push(
            &token,
            json!({"prefs": {"json": {"avatar": "teacher"}, "updated_at": now - 290}}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(stored_avatar(), None);
    // The push that finishes the course may choose the detective.
    let (status, v) = s
        .push(
            &token,
            json!({
                "events": [lesson("p2", "02-answers"), lesson("p3", "03-notes")],
                "prefs": {"json": {"avatar": "detective"}, "updated_at": now - 200},
            }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(stored_avatar().as_deref(), Some("detective"));
    // Locked again over a stored choice: the stored one stays.
    let (status, _) = s
        .push(
            &token,
            json!({"prefs": {"json": {"avatar": "terrydactyl"}, "updated_at": now - 100}}),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(stored_avatar().as_deref(), Some("detective"));
    // A later app's avatar is kept.
    let (status, _) = s
        .push(
            &token,
            json!({"prefs": {"json": {"avatar": "brontosaurus"}, "updated_at": now - 50}}),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(stored_avatar().as_deref(), Some("brontosaurus"));
}

/// Phase 15: a pushed theme the person may not use is dropped from the
/// push, the stored one kept, as `PUT /api/prefs` refuses it; the rest of
/// the push is kept. One they may use, and `null`, are stored.
#[tokio::test]
async fn a_pushed_unavailable_theme_keeps_the_stored_one() {
    use trainer::courses::visibility::Visibility;
    use trainer::theme::access::AccessChange;
    let s = Server::new();
    let alex = s.user("alex", &[UserRole::Learner]);
    let token = s.pair(&alex, "local-a").await;
    let now = s.now();
    let stored = || s.server().prefs.current(&alex.id).unwrap().theme;
    // The built-in studio is approved for everyone; playground is not.
    let unapprove = AccessChange {
        approved: Some(false),
        visibility: Some(Visibility::ALL),
    };
    s.server()
        .theme_access
        .set("playground", true, false, &unapprove, "admin", now)
        .unwrap();
    let push = |theme: Value, at: i64| json!({"prefs": {"json": {"theme": theme, "game": false}, "updated_at": at}});
    let (status, v) = s.push(&token, push(json!("studio"), now - 300)).await;
    assert_eq!(
        (status, &v["prefs"]),
        (StatusCode::OK, &json!("stored")),
        "{v}"
    );
    assert_eq!(stored().as_deref(), Some("studio"));
    let (status, v) = s.push(&token, push(json!("playground"), now - 200)).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(stored().as_deref(), Some("studio"));
    assert_eq!(
        s.server().prefs.current(&alex.id).unwrap().game,
        Some(false)
    );
    let (status, _) = s
        .push(&token, push(json!("no-such-theme"), now - 150))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(stored().as_deref(), Some("studio"));
    // Studio unapproved after it was chosen: pushing it again keeps it.
    s.server()
        .theme_access
        .set("studio", true, false, &unapprove, "admin", now)
        .unwrap();
    let (status, _) = s.push(&token, push(json!("studio"), now - 120)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(stored().as_deref(), Some("studio"));
    let (status, _) = s.push(&token, push(Value::Null, now - 100)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(stored(), None);
}

#[tokio::test]
async fn push_over_the_batch_limits_is_refused() {
    let s = Server::new();
    let alex = s.user("alex", &[UserRole::Learner]);
    let token = s.pair(&alex, "local-a").await;
    let events: Vec<Value> = (0..1001)
        .map(|i| passed(&format!("e{i}"), &alex.id))
        .collect();
    let (status, _) = s.push(&token, json!({"events": events})).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    assert!(s.state.store.events_for(&alex.id).unwrap().is_empty());
}

/// A push that fails on its third file applies nothing: no events, no
/// link claims, no files and no preferences.
#[tokio::test]
async fn push_rejected_midway_applies_nothing() {
    let s = Server::new();
    let alex = s.user("alex", &[UserRole::Learner]);
    let token = s.pair(&alex, "local-a").await;
    let at = s.now() - 60;
    let big = "x".repeat(300 * 1024);
    let answer = |content: &str| {
        json!({"module_id": "mem", "lesson_key": "01-answer", "revision": 1,
            "name": "answer.txt", "content": content, "edited_at": at})
    };
    let batch = json!({
        "events": [link("l1", "local-new", &alex.id), passed("p1", "local-new")],
        "files": [file("notes.md", "one", at, None), answer("two"), file("answer.txt", &big, at, None)],
        "prefs": {"json": {"game": false}, "updated_at": at},
    });
    let (status, v) = s.push(&token, batch).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE, "{}", v["error"]);
    assert!(s.state.store.events_for("local-new").unwrap().is_empty());
    assert!(s.state.store.events_for(&alex.id).unwrap().is_empty());
    assert_eq!(s.state.store.link_owner("local-new").unwrap(), None);
    assert!(s.server().files.since(&alex.id, 0, 10).unwrap().is_empty());
    assert!(s.server().prefs.get(&alex.id).unwrap().is_none());

    // A refused file name or a bad clock partway through: the same.
    for bad in [
        file("main.py", "x", at, None),
        file("notes.md", "x", 0, None),
    ] {
        let batch = json!({
            "events": [link("l1", "local-new", &alex.id), passed("p1", "local-new")],
            "files": [file("notes.md", "one", at, None), answer("two"), bad],
        });
        let (status, _) = s.push(&token, batch).await;
        assert!(status.is_client_error(), "{status}");
        assert_eq!(s.state.store.link_owner("local-new").unwrap(), None);
        assert!(s.state.store.events_for("local-new").unwrap().is_empty());
        assert!(s.server().files.since(&alex.id, 0, 10).unwrap().is_empty());
    }

    // The same good batch twice: stored, then all duplicates or unchanged.
    let good = json!({
        "events": [link("l1", "local-new", &alex.id), passed("p1", "local-new")],
        "files": [answer("two")],
    });
    let (_, v) = s.push(&token, good.clone()).await;
    assert_eq!(
        (v["accepted"].as_u64(), v["duplicate"].as_u64()),
        (Some(2), Some(0))
    );
    assert_eq!(v["files"][0]["outcome"], "stored");
    let (_, v) = s.push(&token, good).await;
    assert_eq!(
        (v["accepted"].as_u64(), v["duplicate"].as_u64()),
        (Some(0), Some(2))
    );
    assert_eq!(v["files"][0]["outcome"], "unchanged");
}

/// A `learner_linked` event that is refused claims nothing, and events
/// riding on it are refused too, each with a reason.
#[tokio::test]
async fn rejected_link_claims_nothing() {
    let s = Server::new();
    let alex = s.user("alex", &[UserRole::Learner]);
    let token = s.pair(&alex, "local-a").await;
    let mut bad_carrier = link("l-carrier", "victim-1", &alex.id);
    bad_carrier["learner_id"] = json!("not-mine");
    let (status, v) = s
        .push(
            &token,
            json!({"events": [
                bad_carrier,
                link("", "victim-2", &alex.id),
                passed("rides-1", "victim-1"),
                passed("rides-2", "victim-2"),
            ]}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["accepted"], 0, "{v}");
    let rejected: Vec<&str> = v["rejected"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["event_id"].as_str().unwrap())
        .collect();
    assert_eq!(rejected, ["l-carrier", "", "rides-1", "rides-2"]);
    for local in ["victim-1", "victim-2"] {
        assert_eq!(s.state.store.link_owner(local).unwrap(), None, "{local}");
        assert!(s.state.store.events_for(local).unwrap().is_empty());
    }
    assert_eq!(
        s.state.store.identity_set(&alex.id).unwrap(),
        [alex.id.as_str()]
    );
}

/// Another learner's `event_id` is not reported back as synced.
#[tokio::test]
async fn foreign_event_id_is_rejected_not_duplicate() {
    let s = Server::new();
    let alex = s.user("alex", &[UserRole::Learner]);
    let bea = s.user("bea", &[UserRole::Learner]);
    let a = s.pair(&alex, "local-a").await;
    let b = s.pair(&bea, "local-b").await;
    s.push(&b, json!({"events": [passed("shared-id", &bea.id)]}))
        .await;
    let (_, v) = s
        .push(&a, json!({"events": [passed("shared-id", &alex.id)]}))
        .await;
    assert_eq!(v["duplicate"], 0, "{v}");
    assert_eq!(v["rejected"][0]["event_id"], "shared-id");
    assert!(s.state.store.events_for(&alex.id).unwrap().is_empty());
}

/// Events are checked one by one: a bad time, an oversized detail or a
/// kind this server doesn't know is refused on its own, and the rest of
/// the batch is kept.
#[tokio::test]
async fn bad_events_are_refused_one_by_one() {
    let s = Server::new();
    let alex = s.user("alex", &[UserRole::Learner]);
    let token = s.pair(&alex, "local-a").await;
    let mut future = passed("future", &alex.id);
    future["at"] = json!(now() + 3600);
    let mut millis = passed("millis", &alex.id);
    millis["at"] = json!(now() * 1000);
    let mut zero = passed("zero", &alex.id);
    zero["at"] = json!(0);
    let huge = event(
        "huge",
        &alex.id,
        "attempt",
        json!({"x": "y".repeat(20 * 1024)}),
    );
    let newer = event("newer", &alex.id, "from_the_future", json!({}));
    let (status, v) = s
        .push(
            &token,
            json!({"events": [future, millis, zero, huge, newer, passed("ok", &alex.id)]}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["accepted"], 1);
    let rejected: Vec<&str> = v["rejected"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["event_id"].as_str().unwrap())
        .collect();
    assert_eq!(rejected, ["future", "millis", "zero", "huge", "newer"]);
    assert_eq!(ids(&s.pull(&token, "").await.1["events"]), ["ok"]);
}

#[tokio::test]
async fn device_request_with_a_foreign_origin_is_refused() {
    let s = Server::new();
    let alex = s.user("alex", &[UserRole::Learner]);
    let token = s.pair(&alex, "local-a").await;
    let (status, _) = s
        .call(Call {
            method: "POST",
            path: "/api/sync/push",
            origin: Some("http://evil.example"),
            auth: Some(format!("Bearer {token}")),
            body: Some(json!({"events": []})),
            ..Call::default()
        })
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(s.pull(&token, "?limit=0").await.0, StatusCode::BAD_REQUEST);
    assert_eq!(s.pull(&token, "?limit=5000").await.0, StatusCode::OK);
}

/// A device's deletion (`deleted: true`) applies through the store's soft
/// delete only when the device had seen the stored version; a newer one is
/// kept and re-stamped so the device pulls it back. A deletion carries no
/// content, and a `.conflict` copy can be deleted but never written.
#[tokio::test]
async fn pushed_deletions_apply_only_from_the_seen_version() {
    let s = Server::new();
    let alex = s.user("alex", &[UserRole::Learner]);
    let token = s.pair(&alex, "local-a").await;
    let now = s.now();
    let (status, v) = s
        .push(
            &token,
            json!({"files": [file("notes.md", "v1", now, None)]}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let first = v["files"][0]["seq"].as_i64().unwrap();
    let (_, v) = s
        .push(
            &token,
            json!({"files": [file("notes.md", "v2", now, Some(first))]}),
        )
        .await;
    let second = v["files"][0]["seq"].as_i64().unwrap();

    let gone = |base: Option<i64>| {
        let mut f = file("notes.md", "", now, base);
        f["deleted"] = json!(true);
        f
    };
    // Stale base: kept, under a new seq.
    let (status, v) = s.push(&token, json!({"files": [gone(Some(first))]})).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["files"][0]["outcome"], "unchanged");
    let restamped = v["files"][0]["seq"].as_i64().unwrap();
    assert!(restamped > second);
    let files = &s.server().files;
    assert_eq!(
        files
            .get(&alex.id, "mem", "03-notes", 1, "notes.md")
            .unwrap()
            .unwrap()
            .content,
        "v2"
    );
    // Seen version: a tombstone the next pull carries.
    let (_, v) = s
        .push(&token, json!({"files": [gone(Some(restamped))]}))
        .await;
    assert_eq!(v["files"][0]["outcome"], "deleted", "{v}");
    assert!(files
        .get(&alex.id, "mem", "03-notes", 1, "notes.md")
        .unwrap()
        .is_none());
    let (_, pulled) = s.pull(&token, &format!("?files_after={restamped}")).await;
    assert_eq!(pulled["files"][0]["deleted"], true, "{pulled}");

    // A deletion with content, and a written `.conflict`, are refused.
    let mut bad = gone(None);
    bad["content"] = json!("x");
    let (status, _) = s.push(&token, json!({"files": [bad]})).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _) = s
        .push(
            &token,
            json!({"files": [file("notes.md.conflict", "x", now, None)]}),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let mut dismiss = file("notes.md.conflict", "", now, None);
    dismiss["deleted"] = json!(true);
    let (status, v) = s.push(&token, json!({"files": [dismiss]})).await;
    assert_eq!(
        (status, &v["files"][0]["outcome"]),
        (StatusCode::OK, &json!("unchanged"))
    );
}

/// A story lesson's `story_path.txt` is stored and pulled back like any
/// lesson file, while a lesson without a story refuses it; a fatal
/// ending's attempt keeps its `story` object through push and pull.
#[tokio::test]
async fn story_path_and_attempt_detail_push_and_pull() {
    let s = Server::new();
    let alex = s.user("alex", &[UserRole::Learner]);
    let token = s.pair(&alex, "local-a").await;
    let at = s.now() - 60;
    let path_file = |module: &str, key: &str| {
        json!({"module_id": module, "lesson_key": key, "revision": 1,
            "name": "story_path.txt", "content": "start\nchannel\n", "edited_at": at})
    };
    // Only a story lesson keeps the file.
    let (status, v) = s
        .push(&token, json!({"files": [path_file("mem", "01-answer")]}))
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{v}");

    let story = json!({"ending": "waited", "kind": "fatal", "decisive": "channel", "steps": 3});
    let detail = json!({"passed": false, "blank": false, "fault": false, "revision": 1,
        "story": story});
    let mut attempt = event("a1", "local-a", "attempt", detail.clone());
    attempt["module_id"] = json!("adventure_basic");
    attempt["lesson_id"] = json!("adventure_basic/01-orders");
    let (status, v) = s
        .push(
            &token,
            json!({"events": [link("l1", "local-a", &alex.id), attempt],
                "files": [path_file("adventure_basic", "01-orders")]}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["accepted"], 2, "{v}");
    assert_eq!(v["files"][0]["outcome"], "stored", "{v}");

    // A second device pulls both, unchanged.
    let other = s.pair(&alex, "local-b").await;
    let (status, v) = s.pull(&other, "").await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let pulled = v["events"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["event_id"] == "a1")
        .expect("the attempt is in the page");
    assert_eq!(pulled["detail"], detail);
    let file = &v["files"][0];
    assert_eq!(file["name"], "story_path.txt", "{v}");
    assert_eq!(file["content"], "start\nchannel\n");
}
