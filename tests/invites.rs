//! Invite and reset links, user management for admins (design §3.11).
//!
//! Passwords are generated per run; none is a literal, and no assertion
//! message prints a password, a session id, a cookie or a link secret.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{HeaderMap, Method, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;
use trainer::accounts::invite::{InvitePurpose, INVITE_TTL_SECS};
use trainer::accounts::token::digest;
use trainer::accounts::{ManualClock, User, UserRole};
use trainer::module::load_modules;
use trainer::server::{ServerConfig, ServerHooks, ServerState};
use trainer::web::auth::invite_url;
use trainer::web::roles::{FACILITATOR_ROUTES, LEARNER_MUTATIONS, SYNC_ROUTES};
use trainer::web::{app, AppState, SharedModules};

const LAN: &str = "192.168.1.22:8747";
const LAN_ORIGIN: &str = "http://192.168.1.22:8747";
const TUNNEL: &str = "trainer.herpaderpa.cc";
const TUNNEL_ORIGIN: &str = "https://trainer.herpaderpa.cc";
const GONE: StatusCode = StatusCode::GONE;

fn generated() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}

fn config(data: &Path, modules: &Path, origins: &[&str]) -> ServerConfig {
    ServerConfig {
        bind: "0.0.0.0:8747".parse().unwrap(),
        public_origins: origins.iter().map(|o| o.parse().unwrap()).collect(),
        trusted_proxies: Vec::new(),
        cookie_secure: Default::default(),
        data_dir: data.to_path_buf(),
        modules_dir: Some(modules.to_path_buf()),
        facilitator_course_scope: Default::default(),
        update_check_hours: trainer::server::DEFAULT_UPDATE_CHECK_HOURS,
        downloads_dir: None,
    }
}

struct Server {
    app: Router,
    state: AppState,
    clock: Arc<ManualClock>,
    admin: User,
    admin_cookie: String,
    _data: tempfile::TempDir,
    _modules: tempfile::TempDir,
}

struct Reply {
    status: StatusCode,
    headers: HeaderMap,
    body: Value,
}

impl Server {
    fn new() -> Self {
        let modules = tempfile::tempdir().unwrap();
        let data = tempfile::tempdir().unwrap();
        let (loaded, errors) = load_modules(modules.path());
        let shared = Arc::new(SharedModules::new(loaded, errors));
        let clock = Arc::new(ManualClock::new(
            SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000),
        ));
        let hooks = ServerHooks {
            clock: clock.clone(),
            log: Arc::new(|_| {}),
            ..ServerHooks::default()
        };
        let cfg = config(data.path(), modules.path(), &[LAN_ORIGIN, TUNNEL_ORIGIN]);
        let state = AppState::server_with(shared, cfg, hooks).unwrap();
        let app = app(state.clone()).layer(MockConnectInfo(
            "192.168.1.50:50000"
                .parse::<std::net::SocketAddr>()
                .unwrap(),
        ));
        let admin = state
            .server
            .as_deref()
            .unwrap()
            .accounts
            .create_user(
                "ada",
                "Ada",
                Some(&generated()),
                &[UserRole::Learner, UserRole::Admin],
            )
            .unwrap();
        let mut s = Server {
            app,
            state,
            clock,
            admin,
            admin_cookie: String::new(),
            _data: data,
            _modules: modules,
        };
        s.admin_cookie = s.cookie(&s.admin.clone());
        s
    }

    fn server(&self) -> &ServerState {
        self.state.server.as_deref().unwrap()
    }

    fn cookie(&self, user: &User) -> String {
        let (secret, _) = self.server().sessions.create(&user.id).unwrap();
        format!("trainer_session={secret}")
    }

    fn learner(&self, username: &str, password: Option<&str>) -> User {
        self.server()
            .accounts
            .create_user(username, username, password, &[UserRole::Learner])
            .unwrap()
    }

    async fn call(
        &self,
        method: Method,
        path: &str,
        origin: Option<(&str, &str)>,
        cookie: Option<&str>,
        body: Option<Value>,
    ) -> Reply {
        let (host, origin) = origin.map_or((LAN, None), |(h, o)| (h, Some(o)));
        let mut b = Request::builder()
            .method(method)
            .uri(path)
            .header("host", host);
        if let Some(o) = origin {
            b = b.header("origin", o);
        }
        if let Some(c) = cookie {
            b = b.header("cookie", c);
        }
        let req = match body {
            Some(v) => b
                .header("content-type", "application/json")
                .body(Body::from(v.to_string())),
            None => b.body(Body::empty()),
        }
        .unwrap();
        let res = self.app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let headers = res.headers().clone();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        Reply {
            status,
            headers,
            body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        }
    }

    async fn post(&self, path: &str, cookie: Option<&str>, body: Value) -> Reply {
        self.call(
            Method::POST,
            path,
            Some((LAN, LAN_ORIGIN)),
            cookie,
            Some(body),
        )
        .await
    }

    async fn me(&self, cookie: &str) -> Reply {
        self.call(Method::GET, "/api/me", None, Some(cookie), None)
            .await
    }

    /// Creates `username` as the admin, over the LAN; returns the user and
    /// the invite link's secret.
    async fn invite(&self, username: &str) -> (Value, String) {
        let r = self
            .post(
                "/api/admin/users",
                Some(&self.admin_cookie),
                json!({"username": username, "display_name": "Sam Lee", "roles": ["learner"]}),
            )
            .await;
        assert_eq!(r.status, StatusCode::CREATED, "{}", r.body);
        let url = r.body["invite_url"].as_str().unwrap();
        (r.body["user"].clone(), secret_of(url))
    }

    /// A fresh link for `user_id` from `POST /api/admin/users/{id}/{kind}`.
    async fn link(&self, user_id: &str, kind: &str) -> String {
        let r = self
            .post(
                &format!("/api/admin/users/{user_id}/{kind}"),
                Some(&self.admin_cookie),
                json!({}),
            )
            .await;
        assert_eq!(r.status, StatusCode::OK, "{}", r.body);
        secret_of(r.body["url"].as_str().unwrap())
    }

    async fn lookup(&self, secret: &str) -> Reply {
        self.post("/api/invite/lookup", None, json!({ "secret": secret }))
            .await
    }

    async fn redeem(&self, secret: &str, password: &str) -> Reply {
        self.post(
            "/api/invite/redeem",
            None,
            json!({ "secret": secret, "password": password }),
        )
        .await
    }

    async fn login(&self, username: &str, password: &str) -> StatusCode {
        self.post(
            "/api/login",
            None,
            json!({"username": username, "password": password}),
        )
        .await
        .status
    }

    async fn patch(&self, user_id: &str, cookie: &str, body: Value) -> Reply {
        self.call(
            Method::PATCH,
            &format!("/api/admin/users/{user_id}"),
            Some((LAN, LAN_ORIGIN)),
            Some(cookie),
            Some(body),
        )
        .await
    }

    fn user_count(&self) -> usize {
        self.server().accounts.list().unwrap().len()
    }
}

/// The secret after `#/invite/` in a link.
fn secret_of(url: &str) -> String {
    let (_, secret) = url.split_once("#/invite/").expect("an invite link");
    assert!(!secret.is_empty());
    secret.to_string()
}

/// `trainer_session=<secret>` from a response's `Set-Cookie`.
fn cookie_pair(headers: &HeaderMap) -> String {
    let v = headers.get("set-cookie").expect("a Set-Cookie header");
    v.to_str().unwrap().split(';').next().unwrap().to_string()
}

#[tokio::test]
async fn invite_is_single_use() {
    let s = Server::new();
    let (user, secret) = s.invite("sam").await;
    assert_eq!(user["username"], "sam");
    assert_eq!(user["password_set"], false);
    // No password yet, so no way in.
    assert_eq!(s.login("sam", &generated()).await, StatusCode::UNAUTHORIZED);

    let r = s.lookup(&secret).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.body, json!({"username": "sam", "purpose": "invite"}));

    let pw = generated();
    let r = s.redeem(&secret, &pw).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{}", r.body);
    let cookie = cookie_pair(&r.headers);
    let set = r.headers["set-cookie"].to_str().unwrap();
    assert!(set.contains("HttpOnly") && set.contains("SameSite=Strict"));
    assert!(!set.contains("Secure"), "plain-http LAN request");
    let me = s.me(&cookie).await;
    assert_eq!(me.status, StatusCode::OK);
    assert_eq!(me.body["username"], "sam");
    assert_eq!(s.login("sam", &pw).await, StatusCode::NO_CONTENT);

    // Used: the second redeem and any lookup are 410, and the password
    // stays the one first chosen.
    let r = s.redeem(&secret, &generated()).await;
    assert_eq!(r.status, GONE);
    assert!(r.headers.get("set-cookie").is_none());
    assert_eq!(s.lookup(&secret).await.status, GONE);
    assert_eq!(s.login("sam", &pw).await, StatusCode::NO_CONTENT);
    // An unknown secret is the same 410.
    assert_eq!(s.lookup(&generated()).await.status, GONE);
}

#[tokio::test]
async fn invite_expires_after_7_days() {
    assert_eq!(INVITE_TTL_SECS, 7 * 24 * 60 * 60);
    let s = Server::new();
    let (_, secret) = s.invite("sam").await;
    s.clock
        .advance(Duration::from_secs(INVITE_TTL_SECS as u64 - 1));
    assert_eq!(s.lookup(&secret).await.status, StatusCode::OK);
    s.clock.advance(Duration::from_secs(1));
    assert_eq!(s.lookup(&secret).await.status, GONE);
    assert_eq!(s.redeem(&secret, &generated()).await.status, GONE);
    assert_eq!(s.login("sam", &generated()).await, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn reissue_revokes_previous_link() {
    let s = Server::new();
    let (user, first) = s.invite("sam").await;
    let id = user["id"].as_str().unwrap();
    let second = s.link(id, "invite").await;
    assert_ne!(first, second);
    assert_eq!(s.lookup(&first).await.status, GONE);
    assert_eq!(s.redeem(&first, &generated()).await.status, GONE);

    // A reset link is a different purpose: it leaves the invite alone.
    let reset = s.link(id, "reset").await;
    let r = s.lookup(&second).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.body["purpose"], "invite");
    assert_eq!(s.lookup(&reset).await.body["purpose"], "reset");

    // Setting a password through one link ends the user's other links.
    let r = s.redeem(&second, &generated()).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    assert_eq!(s.lookup(&reset).await.status, GONE);
}

#[tokio::test]
async fn reset_kills_existing_sessions() {
    let s = Server::new();
    let old_pw = generated();
    let sam = s.learner("sam", Some(&old_pw));
    let phone = s.cookie(&sam);
    let laptop = s.cookie(&sam);
    let other = s.learner("kim", Some(&generated()));
    let kim = s.cookie(&other);
    assert_eq!(s.me(&phone).await.status, StatusCode::OK);

    let secret = s.link(&sam.id, "reset").await;
    // Issuing the link changes nothing yet.
    assert_eq!(s.me(&laptop).await.status, StatusCode::OK);
    let new_pw = generated();
    let r = s.redeem(&secret, &new_pw).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let fresh = cookie_pair(&r.headers);

    assert_eq!(s.me(&phone).await.status, StatusCode::UNAUTHORIZED);
    assert_eq!(s.me(&laptop).await.status, StatusCode::UNAUTHORIZED);
    assert_eq!(s.me(&fresh).await.status, StatusCode::OK);
    // Only sam's sessions end.
    assert_eq!(s.me(&kim).await.status, StatusCode::OK);
    assert_eq!(s.login("sam", &old_pw).await, StatusCode::UNAUTHORIZED);
    assert_eq!(s.login("sam", &new_pw).await, StatusCode::NO_CONTENT);

    // A password change by any other path ends the sessions too.
    let before = s.cookie(&sam);
    s.server()
        .accounts
        .set_password(&sam.id, &generated())
        .unwrap();
    assert_eq!(s.me(&before).await.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn invite_secret_stored_hashed() {
    let s = Server::new();
    let sam = s.learner("sam", None);
    let secret = s
        .server()
        .invites
        .issue(&sam.id, InvitePurpose::Reset, &s.admin.id)
        .unwrap();
    let (_, http_secret) = s.invite("kim").await;

    let db = s.state.data_dir.join("progress.db");
    let conn = rusqlite::Connection::open(&db).unwrap();
    let mut stmt = conn
        .prepare("SELECT id_digest, user_id, purpose, created_by FROM invites")
        .unwrap();
    let rows: Vec<(String, String, String, String)> = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(rows.len(), 2);
    let digests: Vec<&str> = rows.iter().map(|r| r.0.as_str()).collect();
    assert!(digests.contains(&digest(&secret).as_str()));
    assert!(digests.contains(&digest(&http_secret).as_str()));
    for (d, user_id, purpose, by) in &rows {
        for sec in [&secret, &http_secret] {
            assert!(
                ![d, user_id, purpose, by].contains(&sec),
                "a secret is stored in clear"
            );
        }
        assert_eq!(by, &s.admin.id);
    }
    drop(stmt);
    drop(conn);
    // Nowhere in the database files either.
    for name in ["progress.db", "progress.db-wal"] {
        let path = s.state.data_dir.join(name);
        let Ok(bytes) = std::fs::read(&path) else {
            continue;
        };
        for sec in [&secret, &http_secret] {
            let found = bytes.windows(sec.len()).any(|w| w == sec.as_bytes());
            assert!(!found, "a secret is in {name}");
        }
    }
}

#[tokio::test]
async fn weak_password_rejected_at_redeem() {
    let s = Server::new();
    let (_, secret) = s.invite("samantha.lee").await;
    let r = s.redeem(&secret, "short").await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
    assert_eq!(r.body["error"], "Use a password of at least 12 characters.");
    let r = s.redeem(&secret, "SAMANTHA.LEE").await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
    assert_eq!(r.body["error"], "Use a password that is not your username.");
    assert!(r.headers.get("set-cookie").is_none());
    // A refused password doesn't use up the link.
    assert_eq!(s.lookup(&secret).await.status, StatusCode::OK);
    let pw = generated();
    assert_eq!(s.redeem(&secret, &pw).await.status, StatusCode::NO_CONTENT);
    assert_eq!(s.login("samantha.lee", &pw).await, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn last_admin_cannot_demote_or_disable_self() {
    let s = Server::new();
    let ada = s.admin.id.clone();
    let cookie = s.admin_cookie.clone();

    let r = s.patch(&ada, &cookie, json!({"roles": ["learner"]})).await;
    assert_eq!(r.status, StatusCode::CONFLICT, "{}", r.body);
    let r = s.patch(&ada, &cookie, json!({"disabled": true})).await;
    assert_eq!(r.status, StatusCode::CONFLICT, "{}", r.body);
    let now = s.server().accounts.get(&ada).unwrap().unwrap();
    assert!(now.has_role(UserRole::Admin) && !now.disabled);
    assert_eq!(s.me(&cookie).await.status, StatusCode::OK);
    // Other fields can still change.
    let r = s
        .patch(&ada, &cookie, json!({"display_name": "Ada L."}))
        .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert_eq!(r.body["display_name"], "Ada L.");

    // With a second enabled admin, ada may step down.
    let bea = s
        .server()
        .accounts
        .create_user(
            "bea",
            "Bea",
            Some(&generated()),
            &[UserRole::Learner, UserRole::Admin],
        )
        .unwrap();
    let r = s.patch(&ada, &cookie, json!({"roles": ["learner"]})).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert_eq!(r.body["roles"], json!(["learner"]));
    // ...and is then refused as a learner.
    let r = s.patch(&bea.id, &cookie, json!({"disabled": true})).await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);

    // Bea is now the last admin.
    let bea_cookie = s.cookie(&bea);
    let r = s
        .patch(&bea.id, &bea_cookie, json!({"disabled": true}))
        .await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    let r = s
        .patch(&bea.id, &bea_cookie, json!({"roles": ["learner"]}))
        .await;
    assert_eq!(r.status, StatusCode::CONFLICT);
}

#[tokio::test]
async fn disabling_a_user_ends_their_sessions() {
    let s = Server::new();
    let sam = s.learner("sam", Some(&generated()));
    let cookie = s.cookie(&sam);
    let r = s
        .patch(&sam.id, &s.admin_cookie, json!({"disabled": true}))
        .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert_eq!(r.body["disabled"], true);
    assert_eq!(s.me(&cookie).await.status, StatusCode::UNAUTHORIZED);
    // A link for a disabled user is refused at the door.
    let secret = s.link(&sam.id, "reset").await;
    assert_eq!(s.lookup(&secret).await.status, GONE);
    assert_eq!(s.redeem(&secret, &generated()).await.status, GONE);
}

#[tokio::test]
async fn admin_lists_and_creates_users() {
    let s = Server::new();
    let r = s
        .call(
            Method::GET,
            "/api/admin/users",
            None,
            Some(&s.admin_cookie),
            None,
        )
        .await;
    assert_eq!(r.status, StatusCode::OK);
    let list = r.body.as_array().unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0]["username"], "ada");
    assert_eq!(list[0]["password_set"], true);
    assert!(list[0].get("password_hash").is_none());

    s.invite("sam").await;
    let r = s
        .post(
            "/api/admin/users",
            Some(&s.admin_cookie),
            json!({"username": "SAM", "display_name": "Sam", "roles": ["learner"]}),
        )
        .await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    for bad in [
        json!({"username": "kim", "display_name": "Kim", "roles": ["owner"]}),
        json!({"username": "kim", "display_name": "Kim", "roles": []}),
        json!({"username": " kim", "display_name": "Kim", "roles": ["learner"]}),
        json!({"username": "kim", "display_name": "  ", "roles": ["learner"]}),
    ] {
        let r = s.post("/api/admin/users", Some(&s.admin_cookie), bad).await;
        assert_eq!(r.status, StatusCode::BAD_REQUEST, "{}", r.body);
    }
    assert_eq!(s.user_count(), 2);
    let r = s
        .post(
            "/api/admin/users/no-such-user/reset",
            Some(&s.admin_cookie),
            json!({}),
        )
        .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

/// `path` with every parameter filled in.
fn concrete(path: &str) -> String {
    path.replace("{*name}", "main.py")
        .replace("{name}", "brand")
        .replace("{file}", "f.woff2")
        .replace("{id}", "x")
        .replace("{key}", "k")
}

#[tokio::test]
async fn no_public_signup() {
    let s = Server::new();
    let body = json!({
        "username": "eve", "display_name": "Eve", "roles": ["admin"],
        "name": "Eve", "password": generated(), "secret": generated(),
    });
    let r = s.post("/api/admin/users", None, body.clone()).await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    let learner = s.learner("sam", None);
    let learner = s.cookie(&learner);
    let r = s
        .post("/api/admin/users", Some(&learner), body.clone())
        .await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    for cookie in [None, Some(learner.as_str())] {
        let r = s.post("/api/learner", cookie, body.clone()).await;
        assert!(
            [StatusCode::NOT_FOUND, StatusCode::METHOD_NOT_ALLOWED].contains(&r.status),
            "POST /api/learner gave {}",
            r.status
        );
    }

    // No other route makes a user, signed in as a learner or not.
    let before = s.user_count();
    let rows = LEARNER_MUTATIONS
        .iter()
        .chain(SYNC_ROUTES)
        .chain(FACILITATOR_ROUTES);
    for (method, path) in rows {
        for cookie in [None, Some(learner.as_str())] {
            s.call(
                method.clone(),
                &concrete(path),
                Some((LAN, LAN_ORIGIN)),
                cookie,
                Some(body.clone()),
            )
            .await;
        }
    }
    let names: Vec<String> = s
        .server()
        .accounts
        .list()
        .unwrap()
        .into_iter()
        .map(|u| u.username)
        .collect();
    assert_eq!(s.user_count(), before, "{names:?}");
    assert!(!names.contains(&"eve".to_string()));
}

#[tokio::test]
async fn invite_url_uses_request_origin() {
    let s = Server::new();
    let body = |u: &str| json!({"username": u, "display_name": u, "roles": ["learner"]});
    let r = s
        .call(
            Method::POST,
            "/api/admin/users",
            Some((TUNNEL, TUNNEL_ORIGIN)),
            Some(&s.admin_cookie),
            Some(body("sam")),
        )
        .await;
    assert_eq!(r.status, StatusCode::CREATED, "{}", r.body);
    let url = r.body["invite_url"].as_str().unwrap();
    assert!(url.starts_with("https://trainer.herpaderpa.cc/#/invite/"));

    let r = s
        .post("/api/admin/users", Some(&s.admin_cookie), body("kim"))
        .await;
    let url = r.body["invite_url"].as_str().unwrap();
    assert!(url.starts_with("http://192.168.1.22:8747/#/invite/"));
    let id = r.body["user"]["id"].as_str().unwrap();
    let r = s
        .call(
            Method::POST,
            &format!("/api/admin/users/{id}/reset"),
            Some((TUNNEL, TUNNEL_ORIGIN)),
            Some(&s.admin_cookie),
            Some(json!({})),
        )
        .await;
    assert!(r.body["url"]
        .as_str()
        .unwrap()
        .starts_with("https://trainer.herpaderpa.cc/#/invite/"));

    // Without an Origin (or with one not configured): the first https
    // public origin, else the first public origin.
    let d = Path::new("/nonexistent");
    let both = config(d, d, &[LAN_ORIGIN, TUNNEL_ORIGIN]);
    assert_eq!(
        invite_url(&both, None, "abc"),
        "https://trainer.herpaderpa.cc/#/invite/abc"
    );
    assert_eq!(
        invite_url(&both, Some("https://evil.example"), "abc"),
        "https://trainer.herpaderpa.cc/#/invite/abc"
    );
    assert_eq!(
        invite_url(&both, Some(LAN_ORIGIN), "abc"),
        "http://192.168.1.22:8747/#/invite/abc"
    );
    let lan_only = config(d, d, &[LAN_ORIGIN, "http://pinky.lan:8747"]);
    assert_eq!(
        invite_url(&lan_only, None, "abc"),
        "http://192.168.1.22:8747/#/invite/abc"
    );
}

/// Every file under `dir` with extension `ext`.
fn files(dir: &Path, ext: &str) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    let mut dirs = vec![dir.to_path_buf()];
    while let Some(d) = dirs.pop() {
        for e in std::fs::read_dir(&d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                dirs.push(p);
            } else if p.extension().is_some_and(|x| x == ext) {
                out.push(p);
            }
        }
    }
    out
}

#[tokio::test]
async fn invite_secret_never_in_request_path() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut sources = files(&root.join("src/web"), "rs");
    sources.push(root.join("web/views/invite.js"));
    sources.push(root.join("web/api.js"));
    sources.push(root.join("web/app.js"));
    for path in &sources {
        let text = std::fs::read_to_string(path).unwrap();
        for bad in [
            "/api/invite/{",
            "invite/${",
            "/api/invite/:",
            "invite?secret",
        ] {
            assert!(
                !text.contains(bad),
                "{} has {bad:?}: the secret must travel in a body",
                path.display()
            );
        }
    }
    // The public invite routes take no path parameters at all.
    let invite_rows: Vec<&str> = LEARNER_MUTATIONS
        .iter()
        .map(|(_, p)| *p)
        .filter(|p| p.contains("invite"))
        .collect();
    assert_eq!(invite_rows, ["/api/invite/lookup", "/api/invite/redeem"]);
    let view = std::fs::read_to_string(root.join("web/views/invite.js")).unwrap();
    assert!(view.contains("api.inviteLookup") && view.contains("api.inviteRedeem"));

    // And the body route works.
    let s = Server::new();
    let (_, secret) = s.invite("sam").await;
    let r = s.redeem(&secret, &generated()).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    // A GET with the secret in the query string is no route.
    let r = s
        .call(
            Method::GET,
            &format!("/api/invite/redeem?secret={secret}"),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(r.status, StatusCode::METHOD_NOT_ALLOWED);
}

// ---------- review round 1 ----------

/// I1: usernames are one name whatever their case, beyond ASCII.
#[tokio::test]
async fn usernames_unique_across_unicode_case() {
    let s = Server::new();
    let (_, secret) = s.invite("Émile").await;
    let body = |u: &str| json!({"username": u, "display_name": u, "roles": ["learner"]});
    for twin in ["émile", "ÉMILE", "éMiLe"] {
        let r = s
            .post("/api/admin/users", Some(&s.admin_cookie), body(twin))
            .await;
        assert_eq!(r.status, StatusCode::CONFLICT, "{twin}: {}", r.body);
    }
    // Capital sharp s lowercases to ß, so these are one name too.
    let r = s
        .post("/api/admin/users", Some(&s.admin_cookie), body("STRAẞE"))
        .await;
    assert_eq!(r.status, StatusCode::CREATED);
    let r = s
        .post("/api/admin/users", Some(&s.admin_cookie), body("straße"))
        .await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    // Recorded limit: std lowercase is not full case folding (SS ≠ ß).
    let r = s
        .post("/api/admin/users", Some(&s.admin_cookie), body("strasse"))
        .await;
    assert_eq!(r.status, StatusCode::CREATED);

    // Sign-in finds the account however the name is typed.
    let pw = generated();
    assert_eq!(s.redeem(&secret, &pw).await.status, StatusCode::NO_CONTENT);
    for typed in ["Émile", "émile", "ÉMILE"] {
        assert_eq!(s.login(typed, &pw).await, StatusCode::NO_CONTENT, "{typed}");
    }

    // `--create-admin` goes through the same check.
    let data = s.state.data_dir.clone();
    trainer::server::create_admin(&data, "Ádám", &generated()).unwrap();
    assert!(trainer::server::create_admin(&data, "ádám", &generated()).is_err());
}

const OLD_USERS_SCHEMA: &str = "CREATE TABLE users (
     id TEXT PRIMARY KEY,
     username TEXT NOT NULL UNIQUE COLLATE NOCASE,
     display_name TEXT NOT NULL,
     password_hash TEXT,
     team_id TEXT,
     created_at INTEGER NOT NULL,
     disabled INTEGER NOT NULL DEFAULT 0
 );";

fn old_db(names: &[&str]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let conn = rusqlite::Connection::open(dir.path().join("progress.db")).unwrap();
    conn.execute_batch(OLD_USERS_SCHEMA).unwrap();
    for (i, n) in names.iter().enumerate() {
        conn.execute(
            "INSERT INTO users (id, username, display_name, created_at) VALUES (?1, ?2, ?2, 0)",
            rusqlite::params![format!("u{i}"), n],
        )
        .unwrap();
    }
    dir
}

/// I1: a database from before `username_key` is migrated on open.
#[test]
fn username_key_migrates_existing_rows() {
    use trainer::accounts::AccountStore;
    let dir = old_db(&["Émile", "sam"]);
    let db = dir.path().join("progress.db");
    let store = AccountStore::open(&db).unwrap();
    let conn = rusqlite::Connection::open(&db).unwrap();
    let keys: Vec<String> = conn
        .prepare("SELECT username_key FROM users ORDER BY id")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(keys, ["émile", "sam"]);
    assert!(matches!(
        store.create_user("ÉMILE", "x", None, &[UserRole::Learner]),
        Err(trainer::accounts::AccountError::UsernameTaken)
    ));
    drop(store);
    // Opening again is a no-op.
    AccountStore::open(&db).unwrap();

    // Two old rows that are one name refuse to open, saying why.
    let dir = old_db(&["Émile", "émile"]);
    let err = AccountStore::open(&dir.path().join("progress.db"))
        .err()
        .expect("a clash is refused");
    assert!(err.to_string().contains("differ only in case"), "{err}");
}

/// M1: an admin whose invite is pending can't take over, so doesn't count.
#[tokio::test]
async fn pending_admin_does_not_count_as_last_admin() {
    let s = Server::new();
    let r = s
        .post(
            "/api/admin/users",
            Some(&s.admin_cookie),
            json!({"username": "bea", "display_name": "Bea", "roles": ["learner", "admin"]}),
        )
        .await;
    assert_eq!(r.status, StatusCode::CREATED);
    let secret = secret_of(r.body["invite_url"].as_str().unwrap());
    let ada = s.admin.id.clone();
    let r = s
        .patch(&ada, &s.admin_cookie, json!({"roles": ["learner"]}))
        .await;
    assert_eq!(r.status, StatusCode::CONFLICT, "{}", r.body);
    let r = s
        .patch(&ada, &s.admin_cookie, json!({"disabled": true}))
        .await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    // Once bea has a password, ada may step down.
    assert_eq!(
        s.redeem(&secret, &generated()).await.status,
        StatusCode::NO_CONTENT
    );
    let r = s
        .patch(&ada, &s.admin_cookie, json!({"roles": ["learner"]}))
        .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
}

/// M2: a sign-in whose password check overlaps a reset gets no session.
/// The overlap is staged at the store: the old password is verified, the
/// reset commits, then the session is asked for.
#[tokio::test]
async fn login_overlapping_a_reset_gets_no_session() {
    let s = Server::new();
    let old_pw = generated();
    let sam = s.learner("sam", Some(&old_pw));
    let srv = s.server();
    let (user, hash) = srv
        .accounts
        .verify_password_hash("sam", &old_pw)
        .unwrap()
        .expect("the old password verifies");
    let secret = srv
        .invites
        .issue(&sam.id, InvitePurpose::Reset, &s.admin.id)
        .unwrap();
    srv.invites.redeem(&secret, &generated()).unwrap();
    assert!(srv
        .sessions
        .create_if_password(&user.id, &hash)
        .unwrap()
        .is_none());
    // Without a reset in between, the same call starts a session.
    let pw = generated();
    let kim = s.learner("kim", Some(&pw));
    let (_, hash) = srv
        .accounts
        .verify_password_hash("kim", &pw)
        .unwrap()
        .unwrap();
    let (secret, _) = srv
        .sessions
        .create_if_password(&kim.id, &hash)
        .unwrap()
        .expect("a session");
    assert_eq!(
        s.me(&format!("trainer_session={secret}")).await.status,
        StatusCode::OK
    );
    // A disabled user gets none either.
    srv.accounts.set_disabled(&kim.id, true).unwrap();
    assert!(srv
        .sessions
        .create_if_password(&kim.id, &hash)
        .unwrap()
        .is_none());
}

/// M3: disabling revokes unused links, so re-enabling doesn't revive them.
#[tokio::test]
async fn disabling_revokes_unused_links() {
    let s = Server::new();
    let (user, invite) = s.invite("sam").await;
    let id = user["id"].as_str().unwrap();
    let reset = s.link(id, "reset").await;
    let r = s
        .patch(id, &s.admin_cookie, json!({"disabled": true}))
        .await;
    assert_eq!(r.status, StatusCode::OK);
    let r = s
        .patch(id, &s.admin_cookie, json!({"disabled": false}))
        .await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(s.lookup(&invite).await.status, GONE);
    assert_eq!(s.lookup(&reset).await.status, GONE);
    // The store-level switch does the same.
    let fresh = s.link(id, "invite").await;
    s.server().accounts.set_disabled(id, true).unwrap();
    s.server().accounts.set_disabled(id, false).unwrap();
    assert_eq!(s.lookup(&fresh).await.status, GONE);
    // A new link after re-enabling works.
    let again = s.link(id, "invite").await;
    assert_eq!(s.lookup(&again).await.status, StatusCode::OK);
}

/// M4 and M6: the link panel names the username, and a failed create
/// still reloads the list. (Checked in the browser too; see the report.)
#[test]
fn admin_users_ui_names_username_and_reloads_after_failed_create() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let js = std::fs::read_to_string(root.join("web/views/admin_users.js")).unwrap();
    assert!(js.contains("link for ${user.display_name} (${user.username})"));
    let catch = js
        .split("addMsg.hidden = false;")
        .nth(1)
        .expect("the create form's catch");
    let until_end = &catch[..catch.find("addButton.disabled = false").unwrap()];
    assert!(until_end.contains("await reload()"), "{until_end}");
}

/// M5: malformed bodies get the `{"error": …}` JSON shape.
#[tokio::test]
async fn malformed_bodies_get_json_errors() {
    let s = Server::new();
    let r = s.post("/api/invite/lookup", None, json!({})).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(r.body["error"].is_string(), "{}", r.body);
    let r = s.post("/api/login", None, json!({"username": "x"})).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(r.body["error"].is_string());
    let r = s
        .patch(&s.admin.id, &s.admin_cookie, json!({"colour": "red"}))
        .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(r.body["error"].is_string());
    // Bad syntax is a 400, the same shape, and never echoes the body.
    let secret = generated();
    let req = Request::post("/api/invite/redeem")
        .header("host", LAN)
        .header("origin", LAN_ORIGIN)
        .header("content-type", "application/json")
        .body(Body::from(format!("{{\"secret\": \"{secret}\", ")))
        .unwrap();
    let res = s.app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let v: Value = serde_json::from_slice(&bytes).unwrap();
    assert!(v["error"].is_string());
    assert!(!String::from_utf8_lossy(&bytes).contains(&secret));
}

/// M7: user management lives in `src/web/users.rs`, not in auth.rs.
#[test]
fn user_admin_handlers_live_in_users_rs() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let auth = std::fs::read_to_string(root.join("src/web/auth.rs")).unwrap();
    let users = std::fs::read_to_string(root.join("src/web/users.rs")).unwrap();
    assert!(!auth.contains("/api/admin/users"));
    assert!(users.contains("\"/api/admin/users\""));
}
