//! Role gating and the route inventory (issue #4).
//!
//! Sessions are created straight in the store: no password is needed, and
//! no assertion message prints a session id or a cookie.

#[path = "support/github.rs"]
mod github_stub;
#[path = "support/routes.rs"]
mod routes;
#[path = "support/zips.rs"]
mod zips;

use std::collections::{BTreeSet, HashSet};
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use routes::ALL_ROUTES;
use serde_json::{json, Value};
use tower::ServiceExt;
use trainer::accounts::{SystemClock, User, UserRole};
use trainer::courses::policy::FacilitatorScope;
use trainer::courses::{package, vet, CourseStore, Origin};
use trainer::eventmode::{EventSettings, EventState};
use trainer::module::load_modules;
use trainer::server::{ServerConfig, ServerHooks};
use trainer::theme::ThemeStore;
use trainer::web::auth::SESSION_COOKIE;
use trainer::web::roles::{
    ADMIN_ROUTES, COURSE_ROUTES, FACILITATOR_ROUTES, LEARNER_MUTATIONS, SYNC_ROUTES,
};
use trainer::web::{app, AppState, LibrarySource, SharedModules};

const LAN: &str = "192.0.2.22:8747";
const LAN_ORIGIN: &str = "http://192.0.2.22:8747";
const LOCAL_PORT: u16 = 4800;
const LOCAL: &str = "127.0.0.1:4800";
const LOCAL_ORIGIN: &str = "http://127.0.0.1:4800";
/// A user theme that exists in every test app.
const THEME: &str = "brand";

fn peer() -> SocketAddr {
    "192.168.1.50:50000".parse().unwrap()
}

struct Server {
    app: Router,
    state: AppState,
    admin: User,
    _data: tempfile::TempDir,
    /// GitHub, for the source routes (Plan 2e Task 5): a local fake.
    gh: github_stub::FakeGithub,
}

/// The modules the test server plays: the event fixture (P23).
fn fixtures_events() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures_events")
}

impl Server {
    fn new() -> Self {
        Self::with_scope(FacilitatorScope::default())
    }

    /// The server, its library taking imports (Plan 2e), with facilitators
    /// managing courses by `scope`.
    fn with_scope(scope: FacilitatorScope) -> Self {
        let modules = fixtures_events();
        let data = tempfile::tempdir().unwrap();
        let courses = Arc::new(
            CourseStore::open(&data.path().join("progress.db"), Arc::new(SystemClock)).unwrap(),
        );
        let (shared, _) = SharedModules::library(LibrarySource::Server {
            modules_dir: Some(modules.clone()),
            data_dir: data.path().to_path_buf(),
            courses,
        });
        let errors = shared.snapshot().load_errors.len();
        assert_eq!(errors, 0, "{:?}", shared.snapshot().load_errors);
        let shared = Arc::new(shared);
        let config = ServerConfig {
            bind: "0.0.0.0:8747".parse().unwrap(),
            public_origins: vec![LAN_ORIGIN.parse().unwrap()],
            trusted_proxies: Vec::new(),
            cookie_secure: Default::default(),
            data_dir: data.path().to_path_buf(),
            modules_dir: Some(modules),
            facilitator_course_scope: scope,
            update_check_hours: trainer::server::DEFAULT_UPDATE_CHECK_HOURS,
            downloads_dir: None,
        };
        let gh = github_stub::FakeGithub::new();
        let hooks = ServerHooks {
            github: gh.hooks(),
            ..ServerHooks::default()
        };
        let state = AppState::server_with(shared, config, hooks).unwrap();
        user_theme(data.path());
        let app = app(state.clone()).layer(MockConnectInfo(peer()));
        let mut s = Server {
            app,
            state,
            admin: dummy_user(),
            _data: data,
            gh,
        };
        s.admin = s.user("ada", &[UserRole::Admin]);
        s
    }

    fn user(&self, username: &str, roles: &[UserRole]) -> User {
        self.state
            .server
            .as_deref()
            .unwrap()
            .accounts
            .create_user(username, username, None, roles)
            .unwrap()
    }

    /// A `Cookie` header value for a fresh session of `user`.
    fn cookie(&self, user: &User) -> String {
        let (secret, _) = self
            .state
            .server
            .as_deref()
            .unwrap()
            .sessions
            .create(&user.id)
            .unwrap();
        format!("{SESSION_COOKIE}={secret}")
    }

    fn learner_cookie(&self) -> String {
        let u = self.user("sam", &[UserRole::Learner]);
        self.cookie(&u)
    }

    async fn send(&self, method: &Method, path: &str, cookie: Option<&str>) -> (StatusCode, Value) {
        send(&self.app, LAN, LAN_ORIGIN, method, path, cookie, None).await
    }
}

fn dummy_user() -> User {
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

/// A user theme called [`THEME`], copied from a built-in.
fn user_theme(data: &Path) {
    ThemeStore::new(data).duplicate("studio", THEME).unwrap();
}

fn local_app(data: &Path, modules: &Path) -> Router {
    let (loaded, errors) = load_modules(modules);
    let shared = Arc::new(SharedModules::new(loaded, errors));
    user_theme(data);
    app(AppState::local(shared, data, LOCAL_PORT, None).unwrap()).layer(MockConnectInfo(peer()))
}

async fn send(
    app: &Router,
    host: &str,
    origin: &str,
    method: &Method,
    path: &str,
    cookie: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut req = Request::builder()
        .method(method.clone())
        .uri(path)
        .header("host", host)
        .header("origin", origin);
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

/// The values [`concrete_with`] puts in a path's parameters.
struct Params<'a> {
    /// `{id}`: a user, or an event.
    id: &'a str,
    team: &'a str,
    user: &'a str,
    award: &'a str,
    job: &'a str,
    /// `{src}`: a GitHub source.
    src: &'a str,
    /// `{a}`: an assignment (Plan 2e Task 8).
    a: &'a str,
    /// `{g}`: a standing group (Task 8 Step 6).
    g: &'a str,
    /// `{key}`: a lesson of the `{id}` course (Plan 2g Task 7: the
    /// Insights lesson route answers only for a real one).
    key: &'a str,
    /// `{device}`: a device of the `{id}` user (Phase 17 Task 6: revoking
    /// answers only for a real one).
    device: &'a str,
}

/// `path` with each parameter replaced by a value: the test theme, `id`
/// for `{id}` (and `x` for the event-mode ones, for probes that never
/// reach a handler: anonymous, or the local app), a font file name and a
/// lesson file. Probes that reach a handler use [`Server::event_uri`],
/// with a real event, table and member.
fn concrete(path: &str, id: &str) -> String {
    concrete_with(
        path,
        &Params {
            id,
            team: "x",
            user: "x",
            award: "x",
            job: "x",
            src: "x",
            a: "x",
            g: "x",
            key: "k",
            device: "x",
        },
    )
}

/// The version of the course fixture's `notes` with a saved answer.
const SAVED_VERSION: &str = "0.9.0";

fn concrete_with(path: &str, p: &Params<'_>) -> String {
    path.replace("{*name}", "main.py")
        .replace("{name}", THEME)
        .replace("{file}", "brand.woff2")
        .replace("{id}", p.id)
        .replace("{key}", p.key)
        .replace("{team}", p.team)
        .replace("{user}", p.user)
        .replace("{award}", p.award)
        .replace("{job}", p.job)
        .replace("{src}", p.src)
        .replace("{a}", p.a)
        .replace("{g}", p.g)
        .replace("{device}", p.device)
}

#[tokio::test]
async fn every_admin_route_rejects_learner_and_anonymous() {
    let s = Server::new();
    let learner = s.learner_cookie();
    // Facilitator doesn't imply admin.
    let fay = s.user("fay", &[UserRole::Learner, UserRole::Facilitator]);
    let facilitator = s.cookie(&fay);
    for (method, path) in ADMIN_ROUTES {
        let uri = concrete(path, &s.admin.id);
        let (status, _) = s.send(method, &uri, Some(&learner)).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "learner: {method} {path}");
        let (status, _) = s.send(method, &uri, Some(&facilitator)).await;
        assert_eq!(
            status,
            StatusCode::FORBIDDEN,
            "facilitator: {method} {path}"
        );
        let (status, _) = s.send(method, &uri, None).await;
        assert_eq!(
            status,
            StatusCode::UNAUTHORIZED,
            "anonymous: {method} {path}"
        );
    }
}

#[tokio::test]
async fn every_admin_route_admits_admin() {
    let s = Server::new();
    let admin = s.cookie(&s.admin);
    // A real device of the admin's, so revoking one answers 204.
    let (_, device) = s
        .state
        .server
        .as_deref()
        .unwrap()
        .devices
        .add(&s.admin.id, "mac", "Mac")
        .unwrap();
    for (method, path) in ADMIN_ROUTES {
        let uri = concrete_with(
            path,
            &Params {
                id: &s.admin.id,
                team: "x",
                user: "x",
                award: "x",
                job: "x",
                src: "x",
                a: "x",
                g: "x",
                key: "k",
                device: &device.id,
            },
        );
        let (status, _) = s.send(method, &uri, Some(&admin)).await;
        assert!(
            ![
                StatusCode::UNAUTHORIZED,
                StatusCode::FORBIDDEN,
                StatusCode::METHOD_NOT_ALLOWED,
                StatusCode::NOT_FOUND,
            ]
            .contains(&status),
            "admin: {method} {path} gave {status}"
        );
    }
}

/// A real event on the fixture, with one table and one member: the path
/// parameters the facilitator routes are probed with.
struct EventFixture {
    event: String,
    team: String,
    /// The `em_log.seq` of an award on the event.
    award: i64,
    /// A learner on the event's roster, at its table.
    member: User,
}

impl Server {
    fn event_fixture(&self, by: &User) -> EventFixture {
        let server = self.state.server.as_deref().unwrap();
        let set = self.state.modules.snapshot();
        let m = &set.modules[0];
        let event = server
            .events
            .create_with_tables(
                "Probe",
                m,
                EventSettings::default_for(m, false),
                false,
                &["Table 1".to_string()],
                &by.id,
            )
            .unwrap()
            .0;
        let team = server.events.teams(&event.id).unwrap()[0].id.clone();
        let member = self.user("mel", &[UserRole::Learner]);
        server
            .events
            .add_members(&event.id, &[&member.id], Some(&team), &by.id)
            .unwrap();
        // Running, with one award to void, so the prize routes have a real
        // `{award}` to probe with (Task 2 review carry).
        for to in [EventState::Lobby, EventState::Running] {
            server
                .events
                .transition(&event.id, to, Some(m), false, &by.id)
                .unwrap();
        }
        let award = server
            .events
            .award(&event.id, &team, 10, "Probe", &by.id)
            .unwrap();
        EventFixture {
            event: event.id,
            team,
            award,
            member,
        }
    }

    fn event_uri(&self, path: &str, f: &EventFixture) -> String {
        concrete_with(
            path,
            &Params {
                id: &f.event,
                team: &f.team,
                user: &f.member.id,
                award: &f.award.to_string(),
                job: "x",
                src: "x",
                a: "x",
                g: "x",
                key: "k",
                device: "x",
            },
        )
    }
}

#[tokio::test]
async fn every_facilitator_route_rejects_learners_members_and_anonymous() {
    let s = Server::new();
    let fay = s.user("fay", &[UserRole::Learner, UserRole::Facilitator]);
    let f = s.event_fixture(&fay);
    let learner = s.learner_cookie();
    let member = s.cookie(&f.member);
    for (method, path) in FACILITATOR_ROUTES {
        let uri = s.event_uri(path, &f);
        let (status, _) = s.send(method, &uri, None).await;
        assert_eq!(
            status,
            StatusCode::UNAUTHORIZED,
            "anonymous: {method} {path}"
        );
        for (who, cookie) in [("learner", &learner), ("member of the event", &member)] {
            let (status, _) = s.send(method, &uri, Some(cookie)).await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{who}: {method} {path}");
        }
    }
}

#[tokio::test]
async fn every_facilitator_route_admits_facilitator() {
    let s = Server::new();
    let fay = s.user("fay", &[UserRole::Learner, UserRole::Facilitator]);
    let f = s.event_fixture(&fay);
    let facilitator = s.cookie(&fay);
    let events = &s.state.server.as_deref().unwrap().events;
    for (method, path) in FACILITATOR_ROUTES {
        // The member is on the roster for every probe, whatever an earlier
        // one (a removal) did: `{user}` is always a real member (Task 2
        // review).
        events
            .add_members(&f.event, &[&f.member.id], Some(&f.team), &fay.id)
            .unwrap();
        let uri = s.event_uri(path, &f);
        let (status, body) = s.send(method, &uri, Some(&facilitator)).await;
        assert!(
            ![
                StatusCode::UNAUTHORIZED,
                StatusCode::FORBIDDEN,
                StatusCode::NOT_IMPLEMENTED,
                StatusCode::NOT_FOUND,
                StatusCode::METHOD_NOT_ALLOWED,
            ]
            .contains(&status),
            "facilitator: {method} {path} gave {status} {body}"
        );
    }
}

/// Roles are additive: an admin with no facilitator role is admitted to
/// every facilitator route.
#[tokio::test]
async fn every_facilitator_route_admits_admin_without_facilitator() {
    let s = Server::new();
    let fay = s.user("fay", &[UserRole::Learner, UserRole::Facilitator]);
    let f = s.event_fixture(&fay);
    let ada = s.cookie(&s.admin);
    let events = &s.state.server.as_deref().unwrap().events;
    for (method, path) in FACILITATOR_ROUTES {
        events
            .add_members(&f.event, &[&f.member.id], Some(&f.team), &fay.id)
            .unwrap();
        let uri = s.event_uri(path, &f);
        let (status, body) = s.send(method, &uri, Some(&ada)).await;
        assert!(
            ![
                StatusCode::UNAUTHORIZED,
                StatusCode::FORBIDDEN,
                StatusCode::NOT_IMPLEMENTED,
                StatusCode::NOT_FOUND,
                StatusCode::METHOD_NOT_ALLOWED,
            ]
            .contains(&status),
            "admin: {method} {path} gave {status} {body}"
        );
    }
}

/// The signed-in server role cases every role test covers (the local app
/// and signed out are tested beside them).
const ROLE_CASES: [(&str, &[UserRole]); 6] = [
    ("learner", &[UserRole::Learner]),
    ("facilitator only", &[UserRole::Facilitator]),
    (
        "facilitator and learner",
        &[UserRole::Learner, UserRole::Facilitator],
    ),
    ("admin only", &[UserRole::Admin]),
    ("admin and learner", &[UserRole::Learner, UserRole::Admin]),
    (
        "admin and facilitator",
        &[UserRole::Admin, UserRole::Facilitator],
    ),
];

/// Every signed-in role case has the learner functions, and so does the
/// local app (role `local`, which reports admin).
#[tokio::test]
async fn every_role_case_has_the_learner_functions() {
    let s = Server::new();
    let cases = ROLE_CASES;
    let reads = [
        "/api/modules",
        "/api/modules/events",
        "/api/lessons/events/first",
        "/api/progress",
        "/api/me",
    ];
    for (i, (who, roles)) in cases.iter().enumerate() {
        let u = s.user(&format!("case{i}"), roles);
        let cookie = s.cookie(&u);
        for path in reads {
            let (status, body) = s.send(&Method::GET, path, Some(&cookie)).await;
            assert_eq!(status, StatusCode::OK, "{who}: GET {path} {body}");
        }
        let (status, body) = send(
            &s.app,
            LAN,
            LAN_ORIGIN,
            &Method::PUT,
            "/api/prefs",
            Some(&cookie),
            Some(json!({})),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{who}: PUT /api/prefs {body}");
    }
    let data = tempfile::tempdir().unwrap();
    let app = local_app(data.path(), &fixtures_events());
    // The local app has no accounts: progress and prefs live in its own
    // profile files, not behind `/api/progress` or `/api/prefs`.
    for path in reads.iter().filter(|p| **p != "/api/progress") {
        let (status, body) = send(&app, LOCAL, LOCAL_ORIGIN, &Method::GET, path, None, None).await;
        assert_eq!(status, StatusCode::OK, "local: GET {path} {body}");
    }
}

/// One `ADMIN_TABS` row of `web/nav.js`: `[key, label, href, role, method, probe]`.
struct AdminTab {
    key: String,
    role: UserRole,
    method: Method,
    probe: String,
}

/// The `ADMIN_TABS` rows of `web/nav.js`, one array literal per line.
fn admin_tabs() -> Vec<AdminTab> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("web/nav.js");
    let text = std::fs::read_to_string(path).unwrap();
    let s = r#""([^"]*)""#;
    let row = regex::Regex::new(&format!(
        r#"(?m)^\s*\[{s}, {s}, {s}, {s}, {s}, {s}\],?\s*$"#
    ))
    .unwrap();
    row.captures_iter(&text)
        .map(|c| AdminTab {
            key: c[1].to_string(),
            role: match &c[4] {
                "admin" => UserRole::Admin,
                "facilitator" => UserRole::Facilitator,
                other => panic!("{}: unknown role {other}", &c[1]),
            },
            method: c[5].parse().unwrap(),
            probe: c[6].replace("{name}", THEME),
        })
        .collect()
}

/// Each Admin tab's probe (`web/nav.js` `ADMIN_TABS`) answers every role
/// case the tab is shown to, and refuses every other signed-in case: the
/// tabs follow the server's real role checks (spec section 1's anti-goal).
#[tokio::test]
async fn admin_tab_probes_match_roles() {
    let tabs = admin_tabs();
    assert_eq!(tabs.len(), 8, "ADMIN_TABS rows");
    let s = Server::new();
    for (i, (who, roles)) in ROLE_CASES.iter().enumerate() {
        let u = s.user(&format!("tab{i}"), roles);
        let cookie = s.cookie(&u);
        for tab in &tabs {
            let body = (tab.method == Method::PUT).then(|| json!({}));
            let (status, answer) = send(
                &s.app,
                LAN,
                LAN_ORIGIN,
                &tab.method,
                &tab.probe,
                Some(&cookie),
                body,
            )
            .await;
            let what = format!(
                "{who}: {} {} {} -> {status} {answer}",
                tab.key, tab.method, tab.probe
            );
            if u.at_least(tab.role) {
                assert!(
                    status != StatusCode::UNAUTHORIZED && status != StatusCode::FORBIDDEN,
                    "{what}"
                );
            } else {
                assert_eq!(status, StatusCode::FORBIDDEN, "{what}");
            }
        }
    }
}

#[tokio::test]
async fn facilitator_routes_not_mounted_in_local_role() {
    let data = tempfile::tempdir().unwrap();
    let app = local_app(data.path(), &fixtures_events());
    for (method, path) in FACILITATOR_ROUTES {
        let uri = concrete(path, "x");
        let (status, body) = send(&app, LOCAL, LOCAL_ORIGIN, method, &uri, None, None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "local: {method} {path}");
        assert_eq!(body["error"], "no such endpoint", "local: {method} {path}");
    }
}

/// The Task 4 review's live finds: a learner could duplicate, activate and
/// export themes. Each now answers 403 and changes nothing.
#[tokio::test]
async fn learner_cannot_duplicate_activate_or_export_a_theme() {
    let s = Server::new();
    let learner = s.learner_cookie();
    let dup = send(
        &s.app,
        LAN,
        LAN_ORIGIN,
        &Method::POST,
        &format!("/api/themes/{THEME}/duplicate"),
        Some(&learner),
        Some(json!({"new_name": "copy"})),
    )
    .await;
    assert_eq!(dup.0, StatusCode::FORBIDDEN);
    let act = send(
        &s.app,
        LAN,
        LAN_ORIGIN,
        &Method::POST,
        "/api/themes/active",
        Some(&learner),
        Some(json!({"name": THEME})),
    )
    .await;
    assert_eq!(act.0, StatusCode::FORBIDDEN);
    let (status, _) = s
        .send(
            &Method::GET,
            &format!("/api/themes/{THEME}/export"),
            Some(&learner),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let store = ThemeStore::new(&s.state.data_dir);
    assert!(store.get("copy").is_err(), "the duplicate must not exist");
    assert_ne!(
        store.active().name,
        THEME,
        "the active theme must not change"
    );
}

#[tokio::test]
async fn public_theme_get_still_anonymous() {
    let s = Server::new();
    // The default theme reads without a session (the sign-in page is
    // themed); a theme the person may not use (Phase 15: [`THEME`] is
    // unapproved) answers as an unknown one, for anyone but an admin.
    let (status, _) = s.send(&Method::GET, "/api/themes/arcade", None).await;
    assert_eq!(status, StatusCode::OK);
    let path = format!("/api/themes/{THEME}");
    let (status, _) = s.send(&Method::GET, &path, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let admin = s.cookie(&s.admin);
    let (status, _) = s.send(&Method::GET, &path, Some(&admin)).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = s.send(&Method::PUT, &path, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    // A method the path never had is still a 405, for anyone.
    let (status, _) = s.send(&Method::DELETE, &path, None).await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    let learner = s.learner_cookie();
    let (status, _) = s.send(&Method::DELETE, &path, Some(&learner)).await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
}

#[tokio::test]
async fn learner_library_reads_still_work_on_the_server() {
    let s = Server::new();
    let learner = s.learner_cookie();
    for path in ["/api/modules", "/api/progress", "/api/me", "/api/learner"] {
        let (status, _) = s.send(&Method::GET, path, Some(&learner)).await;
        assert_eq!(status, StatusCode::OK, "learner: GET {path}");
    }
}

/// The local app is one learner on 127.0.0.1: every admin route is open.
#[tokio::test]
async fn local_role_theme_mutations_still_work() {
    let data = tempfile::tempdir().unwrap();
    let modules = tempfile::tempdir().unwrap();
    let app = local_app(data.path(), modules.path());
    for (method, path) in ADMIN_ROUTES {
        let uri = concrete(path, "x");
        let (status, _) = send(&app, LOCAL, LOCAL_ORIGIN, method, &uri, None, None).await;
        assert!(
            ![StatusCode::UNAUTHORIZED, StatusCode::FORBIDDEN].contains(&status),
            "local: {method} {path} gave {status}"
        );
    }
    let (status, body) = send(
        &app,
        LOCAL,
        LOCAL_ORIGIN,
        &Method::POST,
        &format!("/api/themes/{THEME}/duplicate"),
        None,
        Some(json!({"new_name": "copy"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, _) = send(
        &app,
        LOCAL,
        LOCAL_ORIGIN,
        &Method::POST,
        "/api/themes/active",
        None,
        Some(json!({"name": "copy"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(ThemeStore::new(data.path()).active().name, "copy");
}

/// Path-like string literals in route-building source that are not
/// routes, each with its reason. Anything else that starts with `/` must be
/// in `ALL_ROUTES`.
const NOT_ROUTES: &[(&str, &str)] = &[
    (
        "/",
        "server.rs: an origin URL's empty path, when parsing public_origin; \
         web/mod.rs: the web manifest's start_url and scope",
    ),
    (
        "/icons/icon-180.png",
        "web/mod.rs: a manifest icon, a static file in web/icons",
    ),
    (
        "/icons/icon-192.png",
        "web/mod.rs: a manifest icon, a static file in web/icons",
    ),
    (
        "/icons/icon-512.png",
        "web/mod.rs: a manifest icon, a static file in web/icons",
    ),
    (
        "/icons/icon-maskable-512.png",
        "web/mod.rs: a manifest icon, a static file in web/icons",
    ),
    ("/data", "server.rs: the container's default data directory"),
    (
        "/style.css",
        "main.rs: text matched in an older app's page on a busy port (static file, not a route)",
    ),
    (
        "/app/modules",
        "server.rs: the container's default modules directory",
    ),
    (
        "/theme-assets/{}/logo",
        "theme.rs: a format! string building a logo URL",
    ),
    (
        "/module-assets/{}/",
        "offline.rs: a format! string building the prefix of a lesson image URL",
    ),
    ("/odd'path/sh", "web/pty.rs: a shell path in a unit test"),
    (
        "/api/sync/",
        "web/mod.rs: the prefix the guard's device-request exemption matches",
    ),
    (
        "/api",
        "web/mod.rs: matched by reads_courses, which holds course reads while they load",
    ),
    (
        "/api/",
        "web/mod.rs: the prefix reads_courses matches to hold course reads while they load",
    ),
    (
        "/module-assets/",
        "web/mod.rs: the prefix reads_courses matches to hold lesson images while courses load",
    ),
];

/// Every plain string literal starting with `/` in `text`: a route path
/// however it is mounted (inside `.route("…")`, from a const, or from a
/// `(Method, path, handler)` tuple). Literals inside an escaped string
/// (`\"/x\"`) are skipped; they are markup, not paths.
fn path_literals(text: &str) -> BTreeSet<String> {
    let re = regex::Regex::new(r#"(?:^|[^\\])"(/[^"\\\s]*)""#).unwrap();
    re.captures_iter(text).map(|c| c[1].to_string()).collect()
}

/// The found literals that are neither a route in `ALL_ROUTES` nor an
/// allowlisted non-route.
fn unlisted(found: &BTreeSet<String>) -> Vec<String> {
    let known: HashSet<&str> = ALL_ROUTES
        .iter()
        .map(|(_, p)| *p)
        .chain(NOT_ROUTES.iter().map(|(p, _)| *p))
        .collect();
    found
        .iter()
        .filter(|p| !known.contains(p.as_str()))
        .cloned()
        .collect()
}

/// Path literals in every source file that can build routes: all of
/// `src/web`, `src/server.rs`, and any other file under `src` that uses axum.
fn registered_paths() -> BTreeSet<String> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut found = BTreeSet::new();
    let mut dirs = vec![src.clone()];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let p = entry.unwrap().path();
            if p.is_dir() {
                dirs.push(p);
            } else if p.extension().is_some_and(|e| e == "rs") {
                let text = std::fs::read_to_string(&p).unwrap();
                let builds_routes = p.starts_with(src.join("web"))
                    || p == src.join("server.rs")
                    || text.contains("axum");
                if builds_routes {
                    found.extend(path_literals(&text));
                }
            }
        }
    }
    found
}

/// The scan sees a path however it is mounted: the review's break (an
/// unlisted `POST /api/wipe` mounted from a const) and a tuple-mounted
/// path both fail; listed paths and escaped markup do not.
#[test]
fn inventory_scan_catches_non_literal_paths() {
    let fixture = r#"
        const WIPE: &str = "/api/wipe";
        fn routes() -> Router<AppState> {
            Router::new()
                .route(WIPE, post(reset))
                .route("/api/progress", get(progress))
        }
        fn admin() -> Handlers {
            vec![(Method::POST, "/api/users", post(create_user))]
        }
        const HTML: &str = "<img src=\"/module-assets/m/d.png\">";
    "#;
    let found = path_literals(fixture);
    assert!(found.contains("/api/wipe"), "{found:?}");
    assert_eq!(unlisted(&found), ["/api/users", "/api/wipe"]);
}

/// Whether the router answers `method` on `path` itself, rather than with
/// a 405 (path without this method) or the fallback's 404 (no such path).
fn answered(status: StatusCode, body: &Value) -> bool {
    let unrouted = status == StatusCode::NOT_FOUND && body["error"] == "no such endpoint";
    status != StatusCode::METHOD_NOT_ALLOWED && !unrouted
}

/// Every `(method, path)` the real routers of both roles answer, probed
/// anonymously over `paths` with each common method.
async fn answered_routes(paths: &BTreeSet<&'static str>) -> HashSet<(Method, &'static str)> {
    let methods = [
        Method::GET,
        Method::POST,
        Method::PUT,
        Method::PATCH,
        Method::DELETE,
        Method::OPTIONS,
        Method::TRACE,
    ];
    // HEAD is left out: axum answers it on every GET route by itself.
    let server = Server::new();
    let data = tempfile::tempdir().unwrap();
    let modules = tempfile::tempdir().unwrap();
    let local = local_app(data.path(), modules.path());
    let mut found = HashSet::new();
    for path in paths {
        let uri = concrete(path, "x");
        for method in &methods {
            let (status, body) = server.send(method, &uri, None).await;
            if answered(status, &body) {
                found.insert((method.clone(), *path));
            }
            let (status, body) = send(&local, LOCAL, LOCAL_ORIGIN, method, &uri, None, None).await;
            if answered(status, &body) {
                found.insert((method.clone(), *path));
            }
        }
    }
    found
}

#[tokio::test]
async fn no_unlisted_mutating_route() {
    let all: HashSet<(Method, &str)> = ALL_ROUTES.iter().cloned().collect();
    let all_paths: BTreeSet<&str> = ALL_ROUTES.iter().map(|(_, p)| *p).collect();

    // Every path literal in route-building source is a listed route or an
    // allowlisted non-route, however the route is mounted.
    let unlisted = unlisted(&registered_paths());
    assert!(
        unlisted.is_empty(),
        "add to ALL_ROUTES and classify: {unlisted:?}"
    );
    // The allowlist holds no real route.
    for (p, why) in NOT_ROUTES {
        assert!(!all_paths.contains(p), "{p} is a route, not {why}");
    }

    // Every classified row is a real route.
    let tables = [
        ADMIN_ROUTES,
        FACILITATOR_ROUTES,
        COURSE_ROUTES,
        LEARNER_MUTATIONS,
        SYNC_ROUTES,
    ];
    for row in tables.iter().flat_map(|t| t.iter()) {
        assert!(
            all.contains(row),
            "classified but not in ALL_ROUTES: {row:?}"
        );
    }

    // The real routers answer exactly ALL_ROUTES: a new method on an
    // existing path, or a route mounted from a variable, shows up here.
    let answered = answered_routes(&all_paths).await;
    let mut extra: Vec<_> = answered.difference(&all).collect();
    extra.sort_by_key(|(m, p)| (p.to_string(), m.to_string()));
    assert!(
        extra.is_empty(),
        "answered but not in ALL_ROUTES: {extra:?}"
    );
    let mut stale: Vec<_> = all.difference(&answered).collect();
    stale.sort_by_key(|(m, p)| (p.to_string(), m.to_string()));
    assert!(
        stale.is_empty(),
        "in ALL_ROUTES but answered by neither role: {stale:?}"
    );

    // Every mutating route is classified.
    let classified: HashSet<&(Method, &str)> = tables.iter().flat_map(|t| t.iter()).collect();
    for row in ALL_ROUTES.iter().filter(|(m, _)| *m != Method::GET) {
        assert!(
            classified.contains(row),
            "unclassified mutating route: {row:?}"
        );
    }
}

// ------------------------------------------------- course routes (Plan 2e)

/// An imported course and a finished job on it: the path parameters the
/// course routes are probed with.
struct CourseFixture {
    course: String,
    job: String,
    /// A GitHub source `by` added, whose (fake) repository holds `greet`.
    source: String,
    /// A live assignment of the course (Task 8), and a learner with none,
    /// for the probe that assigns it.
    assignment: String,
    unassigned: String,
    /// A group nothing names, so the probe may remove it.
    group: String,
    /// The course's first lesson, by key (the Insights lesson route).
    lesson: String,
}

impl Server {
    /// Imports the neutral `notes` course as `by`'s upload and waits for
    /// its job.
    async fn course_fixture(&self, by: &User) -> CourseFixture {
        let zip = zips::zip_course("notes/", &zips::course("notes"));
        let p = package::read(&zip).unwrap();
        let job = vet::run(&self.state, p, Origin::Upload, Some(&by.id), false).unwrap();
        let done = self
            .state
            .server
            .as_ref()
            .unwrap()
            .jobs
            .wait(&job)
            .await
            .unwrap();
        assert_eq!(
            done.report.courses[0].outcome,
            vet::Outcome::Installed,
            "{done:#?}"
        );
        let sha = github_stub::sha('a');
        self.gh.add(github_stub::FakeRepo {
            owner: "alexdavisau".into(),
            repo: "trainersaurus".into(),
            token: None,
            sha: sha.clone(),
            zip: github_stub::zipball(
                "alexdavisau",
                "trainersaurus",
                &sha,
                &[("greet", &zips::course("greet"))],
                &[],
            ),
        });
        let store = trainer::courses::swap::course_store(&self.state).unwrap();
        let source = store
            .add_source("alexdavisau", "trainersaurus", None, None, Some(&by.id))
            .unwrap()
            .id;
        let assignee = self.user("assignee", &[UserRole::Learner]);
        let unassigned = self.user("unassigned", &[UserRole::Learner]).id;
        let assignment = store
            .assign(
                "notes",
                None,
                &[trainer::courses::targets::Target::User(assignee.id)],
                None,
                Some(&by.id),
            )
            .unwrap()
            .remove(0)
            .id;
        let group = store.create_group("Probe group", Some(&by.id)).unwrap().id;
        // An answer a phone sent for a version of `notes` not here, for
        // the purge (Phase 17).
        let saved = trainer::offline::saved::SavedAnswer {
            change_id: "probe".into(),
            user_id: by.id.clone(),
            module_id: "notes".into(),
            module_version: SAVED_VERSION.into(),
            lesson_key: "colour".into(),
            revision: 1,
            given: json!("blue"),
            phone_passed: true,
            at: 1_800_000_000,
            received_at: 1_800_000_000,
        };
        let server = self.state.server.as_deref().unwrap();
        server.offline_saved.save(&saved, None).unwrap();
        let set = self.state.modules.snapshot();
        let notes = set.modules.iter().find(|m| m.id == "notes").unwrap();
        let lesson = notes.lessons().next().unwrap().key.clone();
        CourseFixture {
            course: "notes".into(),
            job,
            source,
            assignment,
            unassigned,
            group,
            lesson,
        }
    }

    /// A course route's request with real parameters and, where it takes
    /// one, a real body: an upload of `notes` 1.1.0, an activate of 1.0.0.
    async fn course_probe(
        &self,
        method: &Method,
        path: &str,
        f: &CourseFixture,
        cookie: Option<&str>,
    ) -> (StatusCode, Value) {
        let uri = concrete_with(
            path,
            &Params {
                id: &f.course,
                team: "x",
                user: "x",
                award: "x",
                job: &f.job,
                src: &f.source,
                a: &f.assignment,
                g: &f.group,
                key: &f.lesson,
                device: "x",
            },
        )
        // The version of `notes` with an answer saved (Phase 17).
        .replace("{version}", SAVED_VERSION);
        let mut req = Request::builder()
            .method(method.clone())
            .uri(&uri)
            .header("host", LAN)
            .header("origin", LAN_ORIGIN);
        if let Some(c) = cookie {
            req = req.header("cookie", c);
        }
        let body = if path.ends_with("/upload") {
            req = req.header("content-type", "application/zip");
            let files = zips::versioned(zips::course("notes"), "1.1.0");
            Body::from(zips::zip_course("notes/", &files))
        } else if path.ends_with("/activate") {
            req = req.header("content-type", "application/json");
            Body::from(json!({"version": "1.0.0"}).to_string())
        } else if *method == Method::POST && path == "/api/manage/sources" {
            req = req.header("content-type", "application/json");
            Body::from(json!({"repo": "alexdavisau/trainersaurus-private"}).to_string())
        } else if *method == Method::PUT && path.ends_with("/secret") {
            req = req.header("content-type", "text/plain");
            Body::from("github_pat_rolesprobe")
        } else if path.ends_with("/updates/apply") {
            req = req.header("content-type", "application/json");
            Body::from(json!({"all": true}).to_string())
        } else if *method == Method::POST && path == "/api/manage/assignments" {
            req = req.header("content-type", "application/json");
            Body::from(json!({"course": f.course, "targets": [{"user": f.unassigned}]}).to_string())
        } else if *method == Method::POST && path == "/api/manage/groups" {
            req = req.header("content-type", "application/json");
            Body::from(json!({"name": "New group"}).to_string())
        } else if *method == Method::PATCH && path == "/api/manage/groups/{g}" {
            req = req.header("content-type", "application/json");
            Body::from(json!({"name": "Probe renamed"}).to_string())
        } else if *method == Method::PATCH && path == "/api/manage/assignments/{a}" {
            req = req.header("content-type", "application/json");
            Body::from(json!({"due_on": "2026-12-01"}).to_string())
        } else if path.ends_with("/visibility") {
            req = req.header("content-type", "application/json");
            Body::from(json!({"mode": "all"}).to_string())
        } else {
            Body::empty()
        };
        let res = self
            .app
            .clone()
            .oneshot(req.body(body).unwrap())
            .await
            .unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }
}

#[tokio::test]
async fn every_course_route_rejects_learner_member_and_anonymous() {
    let s = Server::new();
    let course = s.course_fixture(&s.admin).await;
    let fay = s.user("fay", &[UserRole::Learner, UserRole::Facilitator]);
    let event = s.event_fixture(&fay);
    let learner = s.learner_cookie();
    let member = s.cookie(&event.member);
    for (method, path) in COURSE_ROUTES {
        let (status, _) = s.course_probe(method, path, &course, None).await;
        assert_eq!(
            status,
            StatusCode::UNAUTHORIZED,
            "anonymous: {method} {path}"
        );
        for (who, cookie) in [("learner", &learner), ("member of an event", &member)] {
            let (status, _) = s.course_probe(method, path, &course, Some(cookie)).await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{who}: {method} {path}");
        }
    }
    // Nothing changed: the course is still 1.0.0 and active.
    let store = trainer::courses::swap::course_store(&s.state).unwrap();
    assert_eq!(store.active_map().unwrap()["notes"], "1.0.0");
    assert_eq!(store.versions("notes").unwrap().len(), 1);
}

#[tokio::test]
async fn every_course_route_admits_admin_and_facilitator() {
    for scope in [FacilitatorScope::All, FacilitatorScope::Own] {
        for who in ["admin", "facilitator"] {
            for (method, path) in COURSE_ROUTES {
                // A fresh server for each probe, so a removal or an
                // upload never changes what the next one sees.
                let s = Server::with_scope(scope);
                let user = match who {
                    "admin" => s.admin.clone(),
                    _ => s.user("fay", &[UserRole::Learner, UserRole::Facilitator]),
                };
                // Their own course, so the `own` scope admits them too.
                let course = s.course_fixture(&user).await;
                let cookie = s.cookie(&user);
                let (status, body) = s.course_probe(method, path, &course, Some(&cookie)).await;
                assert!(
                    ![
                        StatusCode::UNAUTHORIZED,
                        StatusCode::FORBIDDEN,
                        StatusCode::NOT_IMPLEMENTED,
                        StatusCode::NOT_FOUND,
                        StatusCode::METHOD_NOT_ALLOWED,
                    ]
                    .contains(&status),
                    "{scope:?} {who}: {method} {path} gave {status} {body}"
                );
                assert!(
                    status.is_success(),
                    "{scope:?} {who}: {method} {path} gave {status} {body}"
                );
            }
        }
    }
}

#[tokio::test]
async fn course_routes_not_mounted_in_local_role() {
    let data = tempfile::tempdir().unwrap();
    let app = local_app(data.path(), &fixtures_events());
    for (method, path) in COURSE_ROUTES {
        let uri = concrete(path, "x");
        let (status, body) = send(&app, LOCAL, LOCAL_ORIGIN, method, &uri, None, None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "local: {method} {path}");
        assert_eq!(body["error"], "no such endpoint", "local: {method} {path}");
    }
}
