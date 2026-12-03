//! Sessions, sign-in, the login rate limiter, the client-IP rule, the
//! per-request `Secure` cookie and the server role's session rule.
//!
//! Passwords are generated per run; none is a literal, and no assertion
//! message prints a password, a session id or a cookie.

use std::net::{IpAddr, SocketAddr};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use axum::body::Body;
use axum::extract::connect_info::{ConnectInfo, MockConnectInfo};
use axum::http::{HeaderMap, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;
use trainer::accounts::session::SESSION_TTL_SECS;
use trainer::accounts::{ManualClock, User, UserRole};
use trainer::module::load_modules;
use trainer::server::{CookieSecure, IpNet, ServerConfig, ServerHooks, MAX_CONCURRENT_VERIFIES};
use trainer::web::auth::ip_bucket;
use trainer::web::client_ip::client_ip;
use trainer::web::{app, AppState, SharedModules};

const LAN: &str = "192.0.2.22:8747";
const LAN_ORIGIN: &str = "http://192.0.2.22:8747";
const TUNNEL: &str = "trainer.example.org";
const TUNNEL_ORIGIN: &str = "https://trainer.example.org";
const PROXY_NET: &str = "172.18.0.0/16";
/// The cloudflared container, a trusted proxy.
const PROXY: &str = "172.18.0.1";
/// A phone on the LAN, not a proxy.
const PHONE: &str = "192.168.1.50";
const WRONG: &str = "Wrong username or password";

fn generated() -> String {
    uuid::Uuid::new_v4().simple().to_string()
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
        Self::with_secure(CookieSecure::Auto)
    }

    fn with_secure(cookie_secure: CookieSecure) -> Self {
        let modules = tempfile::tempdir().unwrap();
        let data = tempfile::tempdir().unwrap();
        let (loaded, errors) = load_modules(modules.path());
        let shared = Arc::new(SharedModules::new(loaded, errors));
        let config = ServerConfig {
            bind: "0.0.0.0:8747".parse().unwrap(),
            public_origins: vec![LAN_ORIGIN.parse().unwrap(), TUNNEL_ORIGIN.parse().unwrap()],
            trusted_proxies: vec![PROXY_NET.parse().unwrap()],
            cookie_secure,
            data_dir: data.path().to_path_buf(),
            modules_dir: Some(modules.path().to_path_buf()),
            facilitator_course_scope: Default::default(),
            update_check_hours: trainer::server::DEFAULT_UPDATE_CHECK_HOURS,
            downloads_dir: None,
        };
        let clock = Arc::new(ManualClock::new(
            SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000),
        ));
        let log = Arc::new(Mutex::new(Vec::new()));
        let sink = log.clone();
        let hooks = ServerHooks {
            clock: clock.clone(),
            log: Arc::new(move |line| sink.lock().unwrap().push(line)),
            ..ServerHooks::default()
        };
        let state = AppState::server_with(shared, config, hooks).unwrap();
        // Requests come from a LAN phone unless they say otherwise.
        let app = app(state.clone()).layer(MockConnectInfo(peer(PHONE)));
        Server {
            app,
            state,
            clock,
            log,
            _data: data,
            _modules: modules,
        }
    }

    fn user(&self, username: &str, password: &str) -> User {
        self.server()
            .accounts
            .create_user(username, "Sam Lee", Some(password), &[UserRole::Learner])
            .unwrap()
    }

    fn server(&self) -> &trainer::server::ServerState {
        self.state.server.as_deref().unwrap()
    }

    async fn send(&self, req: Request<Body>) -> (StatusCode, HeaderMap, Value) {
        let res = self.app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let headers = res.headers().clone();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        (
            status,
            headers,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    /// Signs in over the LAN and returns the `Cookie` header value.
    async fn sign_in(&self, username: &str, password: &str) -> String {
        let (status, headers, _) = self.send(login(username, password)).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        cookie_pair(&headers)
    }
}

fn peer(ip: &str) -> SocketAddr {
    SocketAddr::new(ip.parse().unwrap(), 50000)
}

fn login(username: &str, password: &str) -> Request<Body> {
    Request::post("/api/login")
        .header("host", LAN)
        .header("origin", LAN_ORIGIN)
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"username": username, "password": password}).to_string(),
        ))
        .unwrap()
}

/// A login that arrived through the tunnel: https Host and Origin, from
/// the proxy, naming the client in `CF-Connecting-IP`.
fn tunnel_login(username: &str, password: &str, from: &str, cf: &str) -> Request<Body> {
    let mut req = login(username, password);
    let h = req.headers_mut();
    h.insert("host", TUNNEL.parse().unwrap());
    h.insert("origin", TUNNEL_ORIGIN.parse().unwrap());
    h.insert("cf-connecting-ip", cf.parse().unwrap());
    req.extensions_mut().insert(ConnectInfo(peer(from)));
    req
}

fn get_with(path: &str, cookie: Option<&str>) -> Request<Body> {
    let mut b = Request::get(path).header("host", LAN);
    if let Some(c) = cookie {
        b = b.header("cookie", c);
    }
    b.body(Body::empty()).unwrap()
}

fn post_with(path: &str, cookie: Option<&str>) -> Request<Body> {
    let mut b = Request::post(path)
        .header("host", LAN)
        .header("origin", LAN_ORIGIN)
        .header("content-type", "application/json");
    if let Some(c) = cookie {
        b = b.header("cookie", c);
    }
    b.body(Body::from("{}")).unwrap()
}

fn set_cookie(headers: &HeaderMap) -> String {
    headers
        .get("set-cookie")
        .expect("a Set-Cookie header")
        .to_str()
        .unwrap()
        .to_string()
}

/// `trainer_session=<secret>` from the response's `Set-Cookie`.
fn cookie_pair(headers: &HeaderMap) -> String {
    set_cookie(headers).split(';').next().unwrap().to_string()
}

fn secret_of(cookie: &str) -> String {
    cookie.strip_prefix("trainer_session=").unwrap().to_string()
}

fn ip(s: &str) -> IpAddr {
    s.parse().unwrap()
}

fn headers(pairs: &[(&'static str, &str)]) -> HeaderMap {
    let mut h = HeaderMap::new();
    for (k, v) in pairs {
        h.append(*k, v.parse().unwrap());
    }
    h
}

fn nets(list: &[&str]) -> Vec<IpNet> {
    list.iter().map(|n| n.parse().unwrap()).collect()
}

#[tokio::test]
async fn login_sets_strict_httponly_cookie_and_me_works() {
    let s = Server::new();
    let pw = generated();
    let user = s.user("sam", &pw);
    let (status, headers, _) = s.send(login("sam", &pw)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let sc = set_cookie(&headers);
    let attrs: Vec<&str> = sc.split("; ").skip(1).collect();
    assert_eq!(
        attrs,
        ["HttpOnly", "SameSite=Strict", "Path=/", "Max-Age=2592000"],
        "cookie attributes"
    );
    assert!(sc.starts_with("trainer_session="));
    let cookie = cookie_pair(&headers);
    assert!(secret_of(&cookie).len() >= 43, "a 256-bit secret");

    let (status, _, me) = s.send(get_with("/api/me", Some(&cookie))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(me["role"], "server");
    assert_eq!(me["id"], user.id.as_str());
    assert_eq!(me["username"], "sam");
    assert_eq!(me["display_name"], "Sam Lee");
    assert_eq!(me["roles"], json!(["learner"]));

    // The identity seam: the learner is the signed-in user.
    let (status, _, l) = s.send(get_with("/api/learner", Some(&cookie))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(l, json!({"id": user.id, "name": "Sam Lee"}));

    let (status, _, _) = s.send(get_with("/api/me", None)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _, _) = s
        .send(get_with("/api/me", Some("trainer_session=forged")))
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn wrong_password_and_unknown_user_give_identical_responses() {
    let s = Server::new();
    s.user("sam", &generated());
    let (st1, h1, b1) = s.send(login("sam", &generated())).await;
    let (st2, h2, b2) = s.send(login("nobody", &generated())).await;
    assert_eq!(st1, StatusCode::UNAUTHORIZED);
    assert_eq!(st1, st2);
    assert_eq!(b1, b2);
    assert_eq!(b1, json!({"error": WRONG}));
    assert!(h1.get("set-cookie").is_none() && h2.get("set-cookie").is_none());
}

#[tokio::test]
async fn login_rate_limited_per_username_with_backoff() {
    let s = Server::new();
    let pw = generated();
    s.user("sam", &pw);
    // Each attempt from a different client, so only the username key counts.
    let attempt =
        |n: u32| tunnel_login("sam", "wrong-password-x", PROXY, &format!("203.0.113.{n}"));
    for n in 1..=5 {
        let (status, _, _) = s.send(attempt(n)).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "failure {n}");
    }
    let (status, headers, _) = s.send(attempt(6)).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(headers["retry-after"], "2");
    // Even the right password is refused while locked, and it isn't a failure.
    let right = tunnel_login("sam", &pw, PROXY, "203.0.113.7");
    assert_eq!(s.send(right).await.0, StatusCode::TOO_MANY_REQUESTS);

    s.clock.advance(Duration::from_secs(2));
    let (status, _, _) = s.send(attempt(8)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "6th failure");
    let (status, headers, _) = s.send(attempt(9)).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(headers["retry-after"], "4");

    // A success clears the username key; it is matched case-insensitively.
    s.clock.advance(Duration::from_secs(4));
    let (status, _, _) = s
        .send(tunnel_login("SAM", &pw, PROXY, "203.0.113.10"))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    for n in 11..=15 {
        let (status, _, _) = s.send(attempt(n)).await;
        assert_eq!(
            status,
            StatusCode::UNAUTHORIZED,
            "counting starts again: {n}"
        );
    }
    assert_eq!(s.send(attempt(16)).await.0, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn login_rate_limited_per_ip_across_usernames() {
    let s = Server::new();
    for n in 1..=5 {
        let (status, _, _) = s.send(login(&format!("user{n}"), "nope-nope-nope")).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "failure {n}");
    }
    let (status, headers, _) = s.send(login("user6", "nope-nope-nope")).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(headers["retry-after"], "2");
}

#[test]
fn client_ip_is_peer_when_peer_untrusted() {
    let trusted = nets(&[PROXY_NET]);
    let h = headers(&[
        ("cf-connecting-ip", "1.1.1.1"),
        ("x-forwarded-for", "2.2.2.2"),
    ]);
    assert_eq!(client_ip(ip(PHONE), &h, &trusted), ip(PHONE));
    assert_eq!(client_ip(ip(PROXY), &h, &[]), ip(PROXY));
}

#[test]
fn client_ip_uses_cf_connecting_ip_from_trusted_proxy() {
    let trusted = nets(&[PROXY_NET]);
    let h = headers(&[
        ("cf-connecting-ip", " 1.1.1.1 "),
        ("x-forwarded-for", "2.2.2.2"),
    ]);
    assert_eq!(client_ip(ip(PROXY), &h, &trusted), ip("1.1.1.1"));
    let h = headers(&[("cf-connecting-ip", "2001:db8::1")]);
    assert_eq!(client_ip(ip(PROXY), &h, &trusted), ip("2001:db8::1"));
    // A dual-stack socket reports the proxy as IPv4-mapped IPv6.
    let h = headers(&[("cf-connecting-ip", "1.1.1.1")]);
    assert_eq!(
        client_ip(ip("::ffff:172.18.0.1"), &h, &trusted),
        ip("1.1.1.1")
    );
}

#[test]
fn client_ip_uses_rightmost_untrusted_xff_hop() {
    let trusted = nets(&[PROXY_NET]);
    let h = headers(&[("x-forwarded-for", "1.1.1.1, 2.2.2.2, 172.18.0.5")]);
    assert_eq!(client_ip(ip(PROXY), &h, &trusted), ip("2.2.2.2"));
    // Repeated headers read as one list.
    let h = headers(&[
        ("x-forwarded-for", "1.1.1.1"),
        ("x-forwarded-for", "2.2.2.2, 172.18.0.5"),
    ]);
    assert_eq!(client_ip(ip(PROXY), &h, &trusted), ip("2.2.2.2"));
    // Every hop trusted: the peer.
    let h = headers(&[("x-forwarded-for", "172.18.0.9")]);
    assert_eq!(client_ip(ip(PROXY), &h, &trusted), ip(PROXY));
}

#[test]
fn client_ip_ignores_malformed_forwarded_headers() {
    let trusted = nets(&[PROXY_NET]);
    for bad in ["nope", "1.1.1.1, 2.2.2.2", "", "1.1.1.1:443"] {
        let h = headers(&[("cf-connecting-ip", bad)]);
        assert_eq!(client_ip(ip(PROXY), &h, &trusted), ip(PROXY), "{bad:?}");
        // Falls through to X-Forwarded-For.
        let h = headers(&[("cf-connecting-ip", bad), ("x-forwarded-for", "3.3.3.3")]);
        assert_eq!(client_ip(ip(PROXY), &h, &trusted), ip("3.3.3.3"), "{bad:?}");
    }
    // Two CF-Connecting-IP headers: neither is believed.
    let h = headers(&[
        ("cf-connecting-ip", "1.1.1.1"),
        ("cf-connecting-ip", "2.2.2.2"),
    ]);
    assert_eq!(client_ip(ip(PROXY), &h, &trusted), ip(PROXY));
    // A malformed hop is skipped; it never pushes the answer further left.
    let h = headers(&[("x-forwarded-for", "1.1.1.1, garbage, 2.2.2.2, junk")]);
    assert_eq!(client_ip(ip(PROXY), &h, &trusted), ip("2.2.2.2"));
    let h = headers(&[("x-forwarded-for", "garbage")]);
    assert_eq!(client_ip(ip(PROXY), &h, &trusted), ip(PROXY));
}

#[tokio::test]
async fn login_rate_limit_per_ip_behind_trusted_proxy() {
    let s = Server::new();
    // Tunnel user A fails five times (each as a new username).
    for n in 1..=5 {
        let req = tunnel_login(&format!("a{n}"), "nope-nope-nope", PROXY, "198.51.100.1");
        assert_eq!(s.send(req).await.0, StatusCode::UNAUTHORIZED);
    }
    let req = tunnel_login("a6", "nope-nope-nope", PROXY, "198.51.100.1");
    assert_eq!(s.send(req).await.0, StatusCode::TOO_MANY_REQUESTS);
    // Tunnel user B, through the same proxy, is not locked out.
    let req = tunnel_login("b1", "nope-nope-nope", PROXY, "198.51.100.2");
    assert_eq!(s.send(req).await.0, StatusCode::UNAUTHORIZED);

    // An untrusted peer's CF-Connecting-IP is ignored: changing it each
    // time doesn't escape the peer's own lock.
    let attacker = "203.0.113.66";
    for n in 1..=5 {
        let req = tunnel_login(
            &format!("c{n}"),
            "nope-nope-nope",
            attacker,
            &format!("10.9.9.{n}"),
        );
        assert_eq!(s.send(req).await.0, StatusCode::UNAUTHORIZED);
    }
    let req = tunnel_login("c6", "nope-nope-nope", attacker, "10.9.9.200");
    assert_eq!(s.send(req).await.0, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn cookie_secure_only_on_https_requests() {
    let s = Server::new();
    let pw = generated();
    s.user("sam", &pw);
    let secure = |h: &HeaderMap| set_cookie(h).split("; ").any(|a| a == "Secure");

    // The LAN: plain http, so no Secure (an iPhone would drop the cookie).
    let (status, h, _) = s.send(login("sam", &pw)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(!secure(&h), "LAN login must not be Secure");

    // The tunnel's https origin.
    let (status, h, _) = s.send(tunnel_login("sam", &pw, PROXY, "1.1.1.1")).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(secure(&h), "https origin is Secure");

    // X-Forwarded-Proto: https counts from a trusted proxy only.
    let forwarded = |from: &str| {
        let mut req = login("sam", &pw);
        req.headers_mut()
            .insert("x-forwarded-proto", "https".parse().unwrap());
        req.extensions_mut().insert(ConnectInfo(peer(from)));
        req
    };
    let (_, h, _) = s.send(forwarded(PROXY)).await;
    assert!(secure(&h), "X-Forwarded-Proto from the proxy");
    let (_, h, _) = s.send(forwarded(PHONE)).await;
    assert!(!secure(&h), "X-Forwarded-Proto from a phone is ignored");

    // Sign-out clears the cookie with the same rule.
    let mut out = post_with("/api/logout", None);
    out.headers_mut().insert("host", TUNNEL.parse().unwrap());
    out.headers_mut()
        .insert("origin", TUNNEL_ORIGIN.parse().unwrap());
    let (status, h, _) = s.send(out).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(secure(&h) && set_cookie(&h).contains("Max-Age=0"));

    // `always` and `never` override the request.
    let s = Server::with_secure(CookieSecure::Always);
    s.user("sam", &pw);
    assert!(secure(&s.send(login("sam", &pw)).await.1));
    let s = Server::with_secure(CookieSecure::Never);
    s.user("sam", &pw);
    let (_, h, _) = s.send(tunnel_login("sam", &pw, PROXY, "1.1.1.1")).await;
    assert!(!secure(&h));
}

#[tokio::test]
async fn failed_login_logs_client_and_peer_ip_never_secrets() {
    let s = Server::new();
    let pw = generated();
    s.user("sam", &pw);
    let cookie = s.sign_in("sam", &pw).await;
    let wrong = generated();
    let mut req = tunnel_login("sam", &wrong, PROXY, "198.51.100.7");
    req.headers_mut().insert("cookie", cookie.parse().unwrap());
    assert_eq!(s.send(req).await.0, StatusCode::UNAUTHORIZED);

    let long = "x".repeat(100);
    assert_eq!(
        s.send(login(&long, &wrong)).await.0,
        StatusCode::UNAUTHORIZED
    );

    let log = s.log.lock().unwrap().clone();
    assert_eq!(log.len(), 2, "one line per failure");
    let line = &log[0];
    assert!(line.contains("\"sam\""), "has the username");
    assert!(line.contains("198.51.100.7"), "has the client IP");
    assert!(line.contains(PROXY), "has the peer IP");
    for secret in [&pw, &wrong, &secret_of(&cookie)] {
        assert!(
            !log.iter().any(|l| l.contains(secret.as_str())),
            "a log line holds a secret"
        );
    }
    assert!(log[1].contains(&"x".repeat(64)) && !log[1].contains(&"x".repeat(65)));
    assert!(log[1].contains(PHONE), "client and peer are the phone");
}

#[tokio::test]
async fn logout_deletes_session() {
    let s = Server::new();
    let pw = generated();
    s.user("sam", &pw);
    let cookie = s.sign_in("sam", &pw).await;
    let other = s.sign_in("sam", &pw).await;
    assert_eq!(
        s.send(get_with("/api/progress", Some(&cookie))).await.0,
        StatusCode::OK
    );
    let (status, h, _) = s.send(post_with("/api/logout", Some(&cookie))).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(set_cookie(&h).starts_with("trainer_session=; "));
    assert!(set_cookie(&h).contains("Max-Age=0"));
    for path in ["/api/me", "/api/progress"] {
        let (status, _, _) = s.send(get_with(path, Some(&cookie))).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{path}");
    }
    // Only that browser's session ended.
    assert_eq!(
        s.send(get_with("/api/me", Some(&other))).await.0,
        StatusCode::OK
    );
    // Signing out with no session is fine.
    assert_eq!(
        s.send(post_with("/api/logout", None)).await.0,
        StatusCode::NO_CONTENT
    );
}

#[tokio::test]
async fn disabled_user_sessions_are_gone() {
    let s = Server::new();
    let pw = generated();
    let user = s.user("sam", &pw);
    let cookie = s.sign_in("sam", &pw).await;
    s.server().accounts.set_disabled(&user.id, true).unwrap();
    // Gone at once, before any request touches them.
    assert_eq!(session_rows(&s, &user.id), 0);
    assert_eq!(
        s.send(get_with("/api/me", Some(&cookie))).await.0,
        StatusCode::UNAUTHORIZED
    );
    // The session is deleted, not just refused: re-enabling doesn't revive it.
    s.server().accounts.set_disabled(&user.id, false).unwrap();
    assert_eq!(
        s.send(get_with("/api/me", Some(&cookie))).await.0,
        StatusCode::UNAUTHORIZED
    );
    // A disabled user can't sign in either, with the usual answer.
    s.server().accounts.set_disabled(&user.id, true).unwrap();
    let (status, _, body) = s.send(login("sam", &pw)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["error"], WRONG);

    // delete_all_for ends every session of a user.
    let pw2 = generated();
    let kim = s
        .server()
        .accounts
        .create_user("kim", "Kim", Some(&pw2), &[UserRole::Learner])
        .unwrap();
    let a = s.sign_in("kim", &pw2).await;
    let b = s.sign_in("kim", &pw2).await;
    s.server().sessions.delete_all_for(&kim.id).unwrap();
    for c in [a, b] {
        assert_eq!(
            s.send(get_with("/api/me", Some(&c))).await.0,
            StatusCode::UNAUTHORIZED
        );
    }
}

fn expires_at(s: &Server, secret: &str) -> i64 {
    let db = rusqlite::Connection::open(s.state.data_dir.join("progress.db")).unwrap();
    db.query_row(
        "SELECT expires_at FROM sessions WHERE id_digest = ?1",
        [trainer::accounts::token::digest(secret)],
        |r| r.get(0),
    )
    .unwrap()
}

#[tokio::test]
async fn session_slides_but_expires() {
    let s = Server::new();
    let pw = generated();
    let user = s.user("sam", &pw);
    let (secret, session) = s.server().sessions.create(&user.id).unwrap();
    assert_eq!(session.expires_at - session.created_at, SESSION_TTL_SECS);
    let day = Duration::from_secs(24 * 60 * 60);

    // Used within the hour: no write.
    s.clock.advance(Duration::from_secs(30 * 60));
    assert!(s.server().sessions.resolve(&secret).unwrap().is_some());
    assert_eq!(expires_at(&s, &secret), session.expires_at);

    // At 29 days it is still good, and renewed for 30 days from now.
    s.clock.advance(day * 29 - Duration::from_secs(30 * 60));
    let got = s.server().sessions.resolve(&secret).unwrap();
    assert_eq!(got.map(|u| u.id), Some(user.id.clone()));
    let renewed = expires_at(&s, &secret);
    assert_eq!(renewed, session.created_at + 29 * 86_400 + SESSION_TTL_SECS);

    // 31 idle days later it is gone.
    s.clock.advance(day * 31);
    assert!(s.server().sessions.resolve(&secret).unwrap().is_none());
    let cookie = format!("trainer_session={secret}");
    assert_eq!(
        s.send(get_with("/api/me", Some(&cookie))).await.0,
        StatusCode::UNAUTHORIZED
    );
}

#[tokio::test]
async fn session_id_stored_hashed() {
    let s = Server::new();
    let pw = generated();
    s.user("sam", &pw);
    let cookie = s.sign_in("sam", &pw).await;
    let secret = secret_of(&cookie);
    let db = rusqlite::Connection::open(s.state.data_dir.join("progress.db")).unwrap();
    let mut stmt = db
        .prepare("SELECT id_digest, user_id, created_at, last_seen, expires_at FROM sessions")
        .unwrap();
    let rows: Vec<String> = stmt
        .query_map([], |r| {
            Ok(format!(
                "{}|{}|{}|{}|{}",
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, i64>(4)?
            ))
        })
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert!(!rows[0].contains(&secret), "the raw session id is stored");
    assert!(rows[0].starts_with(&trainer::accounts::token::digest(&secret)));
}

/// Every non-public `/api/*` route in the server role. Task 5's inventory
/// replaces this list.
const SESSION_ROUTES: &[(&str, &str)] = &[
    ("GET", "/api/learner"),
    ("GET", "/api/modules"),
    ("GET", "/api/load-errors"),
    ("GET", "/api/modules/m"),
    ("GET", "/api/lessons/m/l"),
    ("GET", "/api/lessons/m/l/files/main.py"),
    ("PUT", "/api/lessons/m/l/files/main.py"),
    ("POST", "/api/lessons/m/l/check"),
    ("GET", "/api/lessons/m/l/answers"),
    ("PUT", "/api/lessons/m/l/answers"),
    ("POST", "/api/lessons/m/l/hint"),
    ("GET", "/api/progress"),
    ("POST", "/api/lessons/m/l/reset"),
    ("POST", "/api/lessons/m/l/run"),
    ("POST", "/api/lessons/m/l/solution"),
    ("POST", "/api/lessons/m/l/preview-check"),
    ("GET", "/api/pty/m/l"),
    ("POST", "/api/pty/m/l/ready"),
    ("POST", "/api/themes/active"),
    ("POST", "/api/themes/import"),
    ("PUT", "/api/themes/t"),
    ("POST", "/api/themes/t/preview"),
    ("PUT", "/api/themes/t/logo"),
    ("PUT", "/api/themes/t/fonts/a.woff2"),
    ("GET", "/api/themes/t/export"),
    ("POST", "/api/themes/t/duplicate"),
];

#[tokio::test]
async fn anonymous_gets_401_on_every_learner_route() {
    let s = Server::new();
    for (method, path) in SESSION_ROUTES {
        let req = Request::builder()
            .method(*method)
            .uri(*path)
            .header("host", LAN)
            .header("origin", LAN_ORIGIN)
            .header("content-type", "application/json")
            .body(Body::from("{}"))
            .unwrap();
        let (status, _, body) = s.send(req).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{method} {path}: {body}");
    }
    // POST /api/learner is not mounted on the server, session or not.
    let pw = generated();
    s.user("sam", &pw);
    let cookie = s.sign_in("sam", &pw).await;
    for c in [None, Some(cookie.as_str())] {
        let mut req = post_with("/api/learner", c);
        *req.body_mut() = Body::from(json!({"name": "Mallory"}).to_string());
        let status = s.send(req).await.0;
        assert!(
            status == StatusCode::NOT_FOUND || status == StatusCode::METHOD_NOT_ALLOWED,
            "POST /api/learner gave {status}"
        );
    }
    assert!(s.state.store.learners().unwrap().is_empty());

    // The public list answers without a session.
    for path in [
        "/api/theme",
        "/api/themes",
        "/api/themes/arcade",
        "/theme.css",
        "/healthz",
    ] {
        let mut req = get_with(path, None);
        if path == "/healthz" {
            req.headers_mut()
                .insert("host", "127.0.0.1:8747".parse().unwrap());
        }
        let (status, _, _) = s.send(req).await;
        assert_eq!(status, StatusCode::OK, "{path}");
    }
    assert_eq!(s.send(get_with("/", None)).await.0, StatusCode::OK);
}

#[tokio::test]
async fn me_in_local_role_reports_local() {
    let modules = tempfile::tempdir().unwrap();
    let data = tempfile::tempdir().unwrap();
    let state = local_state(modules.path(), data.path());
    let app = app(state.clone());
    let me = || {
        Request::get("/api/me")
            .header("host", "127.0.0.1:4747")
            .body(Body::empty())
            .unwrap()
    };
    let res = app.clone().oneshot(me()).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let v: Value =
        serde_json::from_slice(&res.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(v["role"], "local");
    assert!(v["roles"].as_array().unwrap().contains(&json!("admin")));
    assert!(v["roles"].as_array().unwrap().contains(&json!("learner")));
    assert_eq!(v["display_name"], Value::Null, "before the first run");

    state.store.create_learner("Alex").unwrap();
    let res = app.clone().oneshot(me()).await.unwrap();
    let v: Value =
        serde_json::from_slice(&res.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(v["display_name"], "Alex");
    // The local app has no sign-in.
    let req = Request::post("/api/login")
        .header("host", "127.0.0.1:4747")
        .header("origin", "http://127.0.0.1:4747")
        .header("content-type", "application/json")
        .body(Body::from("{}"))
        .unwrap();
    assert_eq!(
        app.oneshot(req).await.unwrap().status(),
        StatusCode::NOT_FOUND
    );
}

fn local_state(modules: &Path, data: &Path) -> AppState {
    let (loaded, errors) = load_modules(modules);
    AppState::local(
        Arc::new(SharedModules::new(loaded, errors)),
        data,
        4747,
        None,
    )
    .unwrap()
}

fn session_rows(s: &Server, user_id: &str) -> i64 {
    let db = rusqlite::Connection::open(s.state.data_dir.join("progress.db")).unwrap();
    db.query_row(
        "SELECT COUNT(*) FROM sessions WHERE user_id = ?1",
        [user_id],
        |r| r.get(0),
    )
    .unwrap()
}

/// Sends every request at once and returns the statuses.
async fn burst(s: &Server, reqs: Vec<Request<Body>>) -> Vec<StatusCode> {
    let tasks: Vec<_> = reqs
        .into_iter()
        .map(|req| {
            let app = s.app.clone();
            tokio::spawn(async move { app.oneshot(req).await.unwrap().status() })
        })
        .collect();
    let mut out = Vec::new();
    for t in tasks {
        out.push(t.await.unwrap());
    }
    out
}

fn count(statuses: &[StatusCode], want: StatusCode) -> usize {
    statuses.iter().filter(|s| **s == want).count()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_wrong_logins_are_rate_limited() {
    let s = Server::new();
    s.user("sam", &generated());
    // 50 parallel guesses at one account from one client.
    let reqs = (0..50).map(|_| login("sam", "wrong-password-x")).collect();
    let statuses = burst(&s, reqs).await;
    let gate = &s.server().verify_gate;
    let wrong = count(&statuses, StatusCode::UNAUTHORIZED);
    // A guess that waited too long for a check slot (a slow machine) is a
    // 503, never a 401 or a free extra guess.
    let busy = count(&statuses, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(wrong + busy, 5, "{statuses:?}");
    assert_eq!(
        count(&statuses, StatusCode::TOO_MANY_REQUESTS),
        45,
        "{statuses:?}"
    );
    assert_eq!(
        wrong,
        gate.total(),
        "only the 401s reached the password check"
    );
    assert!(gate.total() <= 5);
    assert!(
        gate.peak() <= MAX_CONCURRENT_VERIFIES,
        "peak {}",
        gate.peak()
    );

    // Many accounts from many tunnel clients: each is within its own limit,
    // so only the global cap holds them back. Checks never exceed the cap,
    // and a request that can't get a slot in time gets 503, not a queue.
    let s = Server::new();
    let reqs = (0..40)
        .map(|n| {
            tunnel_login(
                &format!("u{n}"),
                "wrong-password-x",
                PROXY,
                &format!("198.51.100.{n}"),
            )
        })
        .collect();
    let statuses = burst(&s, reqs).await;
    let gate = &s.server().verify_gate;
    let wrong = count(&statuses, StatusCode::UNAUTHORIZED);
    let busy = count(&statuses, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(wrong + busy, 40, "{statuses:?}");
    assert_eq!(wrong, gate.total());
    assert!(
        gate.peak() <= MAX_CONCURRENT_VERIFIES,
        "peak {}",
        gate.peak()
    );
    assert!(gate.peak() >= 2, "the burst ran checks in parallel");
}

#[tokio::test]
async fn busy_login_is_refunded_and_says_retry() {
    // Hold every slot, then sign in: 503 with Retry-After, not charged.
    let s = Server::new();
    let pw = generated();
    s.user("sam", &pw);
    let gate = s.server().verify_gate.clone();
    let mut held = Vec::new();
    for _ in 0..MAX_CONCURRENT_VERIFIES {
        held.push(gate.enter(Duration::from_secs(1)).await.unwrap());
    }
    let res = s
        .app
        .clone()
        .oneshot(login("sam", "wrong-password-x"))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(res.headers()["retry-after"], "1");
    drop(held);
    // Five real failures are still free: the busy one wasn't counted.
    for n in 1..=5 {
        let (status, _, _) = s.send(login("sam", "wrong-password-x")).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "failure {n}");
    }
    assert_eq!(
        s.send(login("sam", &pw)).await.0,
        StatusCode::TOO_MANY_REQUESTS
    );
}

#[tokio::test]
async fn ipv6_clients_share_a_lock_per_64() {
    assert_eq!(ip_bucket(ip("192.0.2.7")), "192.0.2.7");
    assert_eq!(ip_bucket(ip("::ffff:192.0.2.7")), "192.0.2.7");
    assert_eq!(ip_bucket(ip("2001:db8:1:2:aaaa::1")), "2001:db8:1:2::/64");
    let s = Server::new();
    for n in 1..=5 {
        let cf = format!("2001:db8:1:2::{n:x}");
        let req = tunnel_login(&format!("v{n}"), "nope-nope-nope", PROXY, &cf);
        assert_eq!(s.send(req).await.0, StatusCode::UNAUTHORIZED);
    }
    let req = tunnel_login("v6", "nope-nope-nope", PROXY, "2001:db8:1:2:ffff::9");
    assert_eq!(s.send(req).await.0, StatusCode::TOO_MANY_REQUESTS);
    let req = tunnel_login("v7", "nope-nope-nope", PROXY, "2001:db8:1:3::1");
    assert_eq!(
        s.send(req).await.0,
        StatusCode::UNAUTHORIZED,
        "the next /64 is apart"
    );
}

#[tokio::test]
async fn wrong_method_is_405_with_or_without_session() {
    let s = Server::new();
    let pw = generated();
    s.user("sam", &pw);
    let cookie = s.sign_in("sam", &pw).await;
    for c in [None, Some(cookie.as_str())] {
        for (method, path) in [
            ("DELETE", "/api/progress"),
            ("GET", "/api/themes/active"),
            ("POST", "/api/modules"),
            ("POST", "/api/learner"),
        ] {
            let mut b = Request::builder()
                .method(method)
                .uri(path)
                .header("host", LAN)
                .header("origin", LAN_ORIGIN)
                .header("content-type", "application/json");
            if let Some(c) = c {
                b = b.header("cookie", c);
            }
            let (status, _, _) = s.send(b.body(Body::from("{}")).unwrap()).await;
            assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED, "{method} {path}");
        }
    }
}

// ---------- device sign-in for the phone app (Phase 17, Task 6) ----------

/// The phone app's cookie lifetime: 400 days, the browser cap.
const APP_MAX_AGE: i64 = 34_560_000;
const DAY: Duration = Duration::from_secs(24 * 60 * 60);

/// A sign-in with `device_name` (any JSON value).
fn device_login(username: &str, password: &str, device_name: Value) -> Request<Body> {
    Request::post("/api/login")
        .header("host", LAN)
        .header("origin", LAN_ORIGIN)
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"username": username, "password": password, "device_name": device_name})
                .to_string(),
        ))
        .unwrap()
}

fn post_json(path: &str, cookie: Option<&str>, body: Value) -> Request<Body> {
    let mut b = Request::post(path)
        .header("host", LAN)
        .header("origin", LAN_ORIGIN)
        .header("content-type", "application/json");
    if let Some(c) = cookie {
        b = b.header("cookie", c);
    }
    b.body(Body::from(body.to_string())).unwrap()
}

/// `Max-Age` of the response's `Set-Cookie`.
fn max_age(headers: &HeaderMap) -> i64 {
    set_cookie(headers)
        .split("; ")
        .find_map(|a| a.strip_prefix("Max-Age="))
        .expect("a Max-Age")
        .parse()
        .unwrap()
}

impl Server {
    /// Signs in as the phone app named `name`; returns the `Cookie` value.
    async fn sign_in_app(&self, username: &str, password: &str, name: &str) -> String {
        let (status, headers, body) = self
            .send(device_login(username, password, json!(name)))
            .await;
        assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
        cookie_pair(&headers)
    }

    fn admin(&self, username: &str, password: &str) -> User {
        self.server()
            .accounts
            .create_user(username, "Ada Admin", Some(password), &[UserRole::Admin])
            .unwrap()
    }

    /// `GET /api/account/devices` as `cookie`.
    async fn devices(&self, cookie: &str) -> Vec<Value> {
        let (status, _, list) = self
            .send(get_with("/api/account/devices", Some(cookie)))
            .await;
        assert_eq!(status, StatusCode::OK);
        list.as_array().unwrap().clone()
    }

    fn db(&self) -> rusqlite::Connection {
        rusqlite::Connection::open(self.state.data_dir.join("progress.db")).unwrap()
    }

    /// The session row's `(expires_at, device_id)`.
    fn session_row(&self, cookie: &str) -> Option<(i64, Option<String>)> {
        use rusqlite::OptionalExtension;
        self.db()
            .query_row(
                "SELECT expires_at, device_id FROM sessions WHERE id_digest = ?1",
                [trainer::accounts::token::digest(&secret_of(cookie))],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .unwrap()
    }

    async fn status(&self, path: &str, cookie: &str) -> StatusCode {
        self.send(get_with(path, Some(cookie))).await.0
    }
}

#[tokio::test]
async fn device_login_creates_app_device_and_lasting_session() {
    let s = Server::new();
    let pw = generated();
    s.user("sam", &pw);
    let (status, headers, _) = s
        .send(device_login("sam", &pw, json!("Sam's iPhone")))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let sc = set_cookie(&headers);
    let attrs: Vec<&str> = sc.split("; ").skip(1).collect();
    assert_eq!(
        attrs,
        ["HttpOnly", "SameSite=Strict", "Path=/", "Max-Age=34560000"],
        "app cookie attributes"
    );
    let cookie = cookie_pair(&headers);

    let list = s.devices(&cookie).await;
    assert_eq!(list.len(), 1);
    assert_eq!(list[0]["kind"], "app");
    assert_eq!(list[0]["name"], "Sam's iPhone");
    assert_eq!(list[0]["revoked"], false);
    let device_id = list[0]["id"].as_str().unwrap().to_string();
    assert_eq!(
        s.session_row(&cookie),
        Some((i64::MAX, Some(device_id.clone()))),
        "a session linked to the device that never expires"
    );

    // 90 days later, unused in between: still signed in, nothing slid,
    // and with well over 200 days left the cookie isn't re-sent.
    s.clock.advance(DAY * 90);
    assert_eq!(s.status("/api/progress", &cookie).await, StatusCode::OK);
    let (status, h, _) = s.send(get_with("/api/me", Some(&cookie))).await;
    assert_eq!(status, StatusCode::OK);
    assert!(h.get("set-cookie").is_none(), "no re-send at 90 days");
    assert_eq!(s.session_row(&cookie).unwrap().0, i64::MAX);

    // Under 200 days left on the cookie as first sent: /api/me sends it
    // again, same secret, and keeps sending it on every /api/me (the same
    // header each time), so a re-send that never arrived is made good.
    s.clock.advance(DAY * 111);
    let (status, h, _) = s.send(get_with("/api/me", Some(&cookie))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(max_age(&h), APP_MAX_AGE);
    assert_eq!(cookie_pair(&h), cookie, "the same session");
    let first = set_cookie(&h);
    let (_, h, _) = s.send(get_with("/api/me", Some(&cookie))).await;
    assert_eq!(
        set_cookie(&h),
        first,
        "re-sent on every /api/me, identically"
    );

    // Years on it still works.
    s.clock.advance(DAY * 1000);
    assert_eq!(s.status("/api/progress", &cookie).await, StatusCode::OK);

    // The app's session is no sync credential: Bearer with its secret is
    // refused on the desktop app's routes.
    let req = Request::get("/api/sync/pull")
        .header("host", LAN)
        .header("authorization", format!("Bearer {}", secret_of(&cookie)))
        .body(Body::empty())
        .unwrap();
    assert_eq!(s.send(req).await.0, StatusCode::UNAUTHORIZED);
}

/// The renewed cookie is lost with its response (signal drops): the
/// phone still has the old one, with under 200 days left, and the next
/// `/api/me` sends the 400-day cookie again.
#[tokio::test]
async fn lost_cookie_renewal_is_resent() {
    let s = Server::new();
    let pw = generated();
    s.user("sam", &pw);
    let cookie = s.sign_in_app("sam", &pw, "iPhone").await;
    s.clock.advance(DAY * 250);
    let (status, lost, _) = s.send(get_with("/api/me", Some(&cookie))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(max_age(&lost), APP_MAX_AGE, "renewed, but never delivered");
    s.clock.advance(DAY * 3);
    let (status, h, _) = s.send(get_with("/api/me", Some(&cookie))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(max_age(&h), APP_MAX_AGE, "the next /api/me sends it again");
    assert_eq!(cookie_pair(&h), cookie);
    // Other requests never carry it; only /api/me renews.
    let (_, h, _) = s.send(get_with("/api/progress", Some(&cookie))).await;
    assert!(h.get("set-cookie").is_none());
}

/// After a rollback to 0.15.0, which slides an app session's expiry like a
/// browser session's, rolling forward makes the sign-in lasting again on
/// its next use (final review M6).
#[tokio::test]
async fn app_session_regains_lasting_expiry_after_rollback() {
    let s = Server::new();
    let pw = generated();
    s.user("sam", &pw);
    let cookie = s.sign_in_app("sam", &pw, "iPhone").await;
    // What 0.15.0 leaves behind: a finite expiry 30 days from its last use.
    s.db()
        .execute(
            "UPDATE sessions SET expires_at = last_seen + ?1 WHERE id_digest = ?2",
            rusqlite::params![
                SESSION_TTL_SECS,
                trainer::accounts::token::digest(&secret_of(&cookie))
            ],
        )
        .unwrap();
    s.clock.advance(DAY * 10);
    assert_eq!(s.status("/api/progress", &cookie).await, StatusCode::OK);
    assert_eq!(
        s.session_row(&cookie).unwrap().0,
        i64::MAX,
        "lasting again after its first use"
    );
    // Long past the old 30 days: still signed in.
    s.clock.advance(DAY * 400);
    assert_eq!(s.status("/api/progress", &cookie).await, StatusCode::OK);

    // A browser session is never made lasting.
    let (_, headers, _) = s.send(login("sam", &pw)).await;
    let browser = cookie_pair(&headers);
    s.clock.advance(DAY * 2);
    assert_eq!(s.status("/api/progress", &browser).await, StatusCode::OK);
    assert!(s.session_row(&browser).unwrap().0 < i64::MAX);
}

#[tokio::test]
async fn browser_login_unchanged_30_days() {
    let s = Server::new();
    let pw = generated();
    s.user("sam", &pw);
    for name in [None, Some(Value::Null)] {
        let req = match name {
            None => login("sam", &pw),
            Some(v) => device_login("sam", &pw, v),
        };
        let (status, headers, _) = s.send(req).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        assert_eq!(max_age(&headers), SESSION_TTL_SECS);
        let cookie = cookie_pair(&headers);
        let (expires, device) = s.session_row(&cookie).unwrap();
        assert_eq!(device, None, "no device for a browser sign-in");
        assert!(expires < i64::MAX);
        assert!(s.devices(&cookie).await.is_empty(), "no device row");
        let (_, h, _) = s.send(get_with("/api/me", Some(&cookie))).await;
        assert!(
            h.get("set-cookie").is_none(),
            "/api/me never re-sends a browser cookie"
        );
        // 31 idle days: signed out.
        s.clock.advance(DAY * 31);
        assert_eq!(s.status("/api/me", &cookie).await, StatusCode::UNAUTHORIZED);
    }
}

#[tokio::test]
async fn revoke_app_device_signs_it_out() {
    let s = Server::new();
    let pw = generated();
    s.user("sam", &pw);
    let phone = s.sign_in_app("sam", &pw, "iPhone").await;
    let laptop = s.sign_in("sam", &pw).await;
    let id = s.devices(&laptop).await[0]["id"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(s.status("/api/progress", &phone).await, StatusCode::OK);
    let (status, _, _) = s
        .send(post_with(
            &format!("/api/account/devices/{id}/revoke"),
            Some(&laptop),
        ))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(s.session_row(&phone), None, "its session is deleted");
    assert_eq!(
        s.status("/api/progress", &phone).await,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(s.status("/api/me", &phone).await, StatusCode::UNAUTHORIZED);
    let list = s.devices(&laptop).await;
    assert_eq!(
        (list[0]["kind"].clone(), list[0]["revoked"].clone()),
        (json!("app"), json!(true))
    );
    // The browser session that revoked it is untouched.
    assert_eq!(s.status("/api/progress", &laptop).await, StatusCode::OK);

    // A device marked revoked by any other path is refused even while
    // its session row is still there.
    let tablet = s.sign_in_app("sam", &pw, "iPad").await;
    let (_, tablet_device) = s.session_row(&tablet).unwrap();
    s.db()
        .execute(
            "UPDATE devices SET revoked = 1 WHERE id = ?1",
            [tablet_device.unwrap()],
        )
        .unwrap();
    assert_eq!(
        s.status("/api/progress", &tablet).await,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(s.session_row(&tablet), None, "and its session is deleted");
}

#[tokio::test]
async fn disabled_account_device_session_refused() {
    let s = Server::new();
    let pw = generated();
    let apw = generated();
    let sam = s.user("sam", &pw);
    s.admin("ada", &apw);
    let admin = s.sign_in("ada", &apw).await;

    // Disabled by the admin: refused at once, and re-enabling doesn't
    // bring the app's sign-in back.
    let phone = s.sign_in_app("sam", &pw, "iPhone").await;
    let patch = |disabled: bool| {
        Request::patch(format!("/api/admin/users/{}", sam.id))
            .header("host", LAN)
            .header("origin", LAN_ORIGIN)
            .header("content-type", "application/json")
            .header("cookie", admin.as_str())
            .body(Body::from(json!({ "disabled": disabled }).to_string()))
            .unwrap()
    };
    assert_eq!(s.send(patch(true)).await.0, StatusCode::OK);
    assert_eq!(s.session_row(&phone), None);
    assert_eq!(
        s.status("/api/progress", &phone).await,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(s.send(patch(false)).await.0, StatusCode::OK);
    assert_eq!(
        s.status("/api/progress", &phone).await,
        StatusCode::UNAUTHORIZED
    );

    // Password reset by the admin: once the link is used, the app is
    // signed out too.
    let phone = s.sign_in_app("sam", &pw, "iPhone").await;
    let (status, _, link) = s
        .send(post_with(
            &format!("/api/admin/users/{}/reset", sam.id),
            Some(&admin),
        ))
        .await;
    assert_eq!(status, StatusCode::OK);
    let secret = link["url"]
        .as_str()
        .unwrap()
        .split("#/invite/")
        .nth(1)
        .unwrap();
    let (status, _, _) = s
        .send(post_json(
            "/api/invite/redeem",
            None,
            json!({"secret": secret, "password": generated()}),
        ))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(s.session_row(&phone), None);
    assert_eq!(
        s.status("/api/progress", &phone).await,
        StatusCode::UNAUTHORIZED
    );
    let rows: i64 = s
        .db()
        .query_row(
            "SELECT COUNT(*) FROM devices WHERE user_id = ?1 AND revoked = 0",
            [&sam.id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(rows, 0, "every device of the user is revoked");
}

#[tokio::test]
async fn admin_lists_and_revokes_user_devices() {
    let s = Server::new();
    let pw = generated();
    let apw = generated();
    let sam = s.user("sam", &pw);
    let ada = s.admin("ada", &apw);
    let admin = s.sign_in("ada", &apw).await;
    let phone = s.sign_in_app("sam", &pw, "iPhone").await;
    let ada_phone = s.sign_in_app("ada", &apw, "Ada's phone").await;

    let list_path = format!("/api/admin/users/{}/devices", sam.id);
    let (status, _, list) = s.send(get_with(&list_path, Some(&admin))).await;
    assert_eq!(status, StatusCode::OK);
    let list = list.as_array().unwrap();
    assert_eq!(list.len(), 1, "only sam's devices");
    assert_eq!(list[0]["kind"], "app");
    assert_eq!(list[0]["name"], "iPhone");
    let id = list[0]["id"].as_str().unwrap().to_string();

    // A learner can't use the admin routes.
    assert_eq!(s.status(&list_path, &phone).await, StatusCode::FORBIDDEN);
    let revoke = format!("/api/admin/users/{}/devices/{id}/revoke", sam.id);
    assert_eq!(
        s.send(post_with(&revoke, Some(&phone))).await.0,
        StatusCode::FORBIDDEN
    );
    // A device under the wrong user, and an unknown user, are 404.
    let wrong = format!("/api/admin/users/{}/devices/{id}/revoke", ada.id);
    assert_eq!(
        s.send(post_with(&wrong, Some(&admin))).await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        s.status("/api/admin/users/nobody/devices", &admin).await,
        StatusCode::NOT_FOUND
    );
    assert_eq!(s.status("/api/progress", &phone).await, StatusCode::OK);

    assert_eq!(
        s.send(post_with(&revoke, Some(&admin))).await.0,
        StatusCode::NO_CONTENT
    );
    // The revoke is logged: which device, whose, and by which admin.
    let want = format!("admin \"ada\" revoked device {id} of \"sam\"");
    assert!(
        s.log.lock().unwrap().iter().any(|l| l == &want),
        "the admin's revoke is logged"
    );
    assert_eq!(
        s.status("/api/progress", &phone).await,
        StatusCode::UNAUTHORIZED
    );
    let (_, _, list) = s.send(get_with(&list_path, Some(&admin))).await;
    assert_eq!(list[0]["revoked"], true);
    // The admin's own phone is untouched.
    assert_eq!(s.status("/api/progress", &ada_phone).await, StatusCode::OK);
}

#[tokio::test]
async fn logout_revokes_device() {
    let s = Server::new();
    let pw = generated();
    s.user("sam", &pw);
    let phone = s.sign_in_app("sam", &pw, "iPhone").await;
    let laptop = s.sign_in("sam", &pw).await;
    let (status, h, _) = s.send(post_with("/api/logout", Some(&phone))).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(max_age(&h), 0);
    assert_eq!(s.status("/api/me", &phone).await, StatusCode::UNAUTHORIZED);
    let list = s.devices(&laptop).await;
    assert_eq!(list.len(), 1);
    assert_eq!(list[0]["revoked"], true, "signing out removes the device");
    // A browser sign-out still ends only that browser's session.
    let (status, _, _) = s.send(post_with("/api/logout", Some(&laptop))).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(s.status("/api/me", &laptop).await, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn device_name_validated() {
    let s = Server::new();
    let pw = generated();
    let sam = s.user("sam", &pw);
    let sixty: String = "é".repeat(60);
    let sixty_one: String = "é".repeat(61);
    for bad in [
        json!(""),
        json!("   "),
        json!(sixty_one),
        json!("a\u{7}b"),
        json!(5),
    ] {
        let (status, h, _) = s.send(device_login("sam", &pw, bad.clone())).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{bad}");
        assert!(h.get("set-cookie").is_none(), "{bad}");
    }
    assert_eq!(session_rows(&s, &sam.id), 0, "no session for a bad name");
    let cookie = s.sign_in_app("sam", &pw, &sixty).await;
    let list = s.devices(&cookie).await;
    assert_eq!(list[0]["name"], sixty.as_str());
}

/// Backlog T6/T7: an app device's last use, written at most once an hour,
/// and the asking session's own device marked `this_device`, so a dead
/// "iPhone" can be told from the one in hand.
#[tokio::test]
async fn app_devices_show_last_use_and_this_device() {
    let s = Server::new();
    let pw = generated();
    s.user("sam", &pw);
    let old = s.sign_in_app("sam", &pw, "iPhone").await;
    s.clock.advance(Duration::from_secs(60));
    let new = s.sign_in_app("sam", &pw, "iPhone").await;
    let by_cookie = |list: &[Value]| -> Vec<(String, bool, i64, i64)> {
        list.iter()
            .map(|d| {
                (
                    d["id"].as_str().unwrap().to_string(),
                    d["this_device"].as_bool().unwrap_or(false),
                    d["created_at"].as_i64().unwrap(),
                    d["last_seen"].as_i64().unwrap(),
                )
            })
            .collect()
    };
    let new_id = s.session_row(&new).unwrap().1.unwrap();
    let old_id = s.session_row(&old).unwrap().1.unwrap();

    // Asked from the new phone: only it is "this device"; neither used yet.
    let list = by_cookie(&s.devices(&new).await);
    assert_eq!(list.len(), 2);
    for (id, this, created, seen) in &list {
        assert_eq!(*this, *id == new_id, "{list:?}");
        assert_eq!(seen, created, "not used since signing in: {list:?}");
    }
    // From the old one, the marker moves.
    let list = by_cookie(&s.devices(&old).await);
    assert!(
        list.iter().all(|(id, this, ..)| *this == (*id == old_id)),
        "{list:?}"
    );

    // Used within the hour: not written.
    s.clock.advance(Duration::from_secs(30 * 60));
    assert_eq!(s.status("/api/progress", &new).await, StatusCode::OK);
    let seen = |list: Vec<(String, bool, i64, i64)>, id: &str| {
        list.into_iter().find(|d| d.0 == id).unwrap().3
    };
    let created = 1_800_000_060;
    assert_eq!(seen(by_cookie(&s.devices(&old).await), &new_id), created);
    // Over an hour after signing in: written, once.
    s.clock.advance(Duration::from_secs(31 * 60));
    assert_eq!(s.status("/api/progress", &new).await, StatusCode::OK);
    let used = created + 61 * 60;
    assert_eq!(seen(by_cookie(&s.devices(&old).await), &new_id), used);
    s.clock.advance(Duration::from_secs(10 * 60));
    assert_eq!(s.status("/api/progress", &new).await, StatusCode::OK);
    assert_eq!(seen(by_cookie(&s.devices(&old).await), &new_id), used);
    // A browser session has no device: nothing is marked.
    let browser = s.sign_in("sam", &pw).await;
    assert!(s
        .devices(&browser)
        .await
        .iter()
        .all(|d| d["this_device"] != json!(true)));
}
