//! Phase 18 Task 2: the authoring guide and the starter module at
//! `/api/help/...`, readable by every signed-in person (and always in the
//! local app), with the old `/api/manage/...` paths unchanged.

use std::net::SocketAddr;
use std::sync::Arc;

use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{header, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;
use trainer::accounts::{SystemClock, UserRole};
use trainer::courses::CourseStore;
use trainer::module::load_modules;
use trainer::server::{ServerConfig, ServerHooks};
use trainer::web::auth::SESSION_COOKIE;
use trainer::web::{app, AppState, LibrarySource, SharedModules};

const HOST: &str = "192.168.1.22:8747";
const ORIGIN: &str = "http://192.168.1.22:8747";
const LOCAL_HOST: &str = "127.0.0.1:4800";
const LOCAL_ORIGIN: &str = "http://127.0.0.1:4800";

fn peer() -> SocketAddr {
    "192.168.1.50:50000".parse().unwrap()
}

/// What `GET` answered: status, content type, body bytes.
type Answer = (StatusCode, Option<String>, Vec<u8>);

async fn fetch(app: &Router, host: &str, origin: &str, path: &str, cookie: Option<&str>) -> Answer {
    let mut req = Request::builder()
        .uri(path)
        .header("host", host)
        .header("origin", origin);
    if let Some(c) = cookie {
        req = req.header("cookie", c);
    }
    let res = app
        .clone()
        .oneshot(req.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let ctype = res
        .headers()
        .get(header::CONTENT_TYPE)
        .map(|v| v.to_str().unwrap().to_string());
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, ctype, bytes.to_vec())
}

/// The server role on a scratch data folder, with no bundled modules.
struct Env {
    _tmp: tempfile::TempDir,
    state: AppState,
    app: Router,
}

impl Env {
    fn new() -> Self {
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
        let config = ServerConfig {
            bind: "0.0.0.0:8747".parse().unwrap(),
            public_origins: vec![ORIGIN.parse().unwrap()],
            trusted_proxies: Vec::new(),
            cookie_secure: Default::default(),
            data_dir: data,
            modules_dir: Some(bundled),
            facilitator_course_scope: Default::default(),
            update_check_hours: trainer::server::DEFAULT_UPDATE_CHECK_HOURS,
            downloads_dir: None,
        };
        let state =
            AppState::server_with(Arc::new(modules), config, ServerHooks::default()).unwrap();
        let app = app(state.clone()).layer(MockConnectInfo(peer()));
        Env {
            _tmp: tmp,
            state,
            app,
        }
    }

    /// `GET path` as a new user holding `roles`.
    async fn get(&self, path: &str, roles: &[UserRole]) -> Answer {
        let server = self.state.server.as_ref().unwrap();
        let name = format!("u{}", server.accounts.list().unwrap().len());
        let user = server
            .accounts
            .create_user(&name, &name, None, roles)
            .unwrap();
        let (secret, _) = server.sessions.create(&user.id).unwrap();
        let cookie = format!("{SESSION_COOKIE}={secret}");
        fetch(&self.app, HOST, ORIGIN, path, Some(&cookie)).await
    }

    async fn signed_out(&self, path: &str) -> Answer {
        fetch(&self.app, HOST, ORIGIN, path, None).await
    }
}

/// The local app (role `local`, which reports admin) on a scratch folder.
fn local() -> (tempfile::TempDir, Router) {
    let data = tempfile::tempdir().unwrap();
    let modules = data.path().join("modules");
    std::fs::create_dir_all(&modules).unwrap();
    let (loaded, errors) = load_modules(&modules);
    let shared = Arc::new(SharedModules::new(loaded, errors));
    let state = AppState::local(shared, data.path(), 4800, None).unwrap();
    (data, app(state).layer(MockConnectInfo(peer())))
}

async fn local_get(app: &Router, path: &str) -> Answer {
    fetch(app, LOCAL_HOST, LOCAL_ORIGIN, path, None).await
}

/// Every signed-in role case the server has.
fn role_cases() -> [(&'static str, Vec<UserRole>); 6] {
    [
        ("learner", vec![UserRole::Learner]),
        ("facilitator only", vec![UserRole::Facilitator]),
        (
            "facilitator and learner",
            vec![UserRole::Learner, UserRole::Facilitator],
        ),
        ("admin only", vec![UserRole::Admin]),
        (
            "admin and learner",
            vec![UserRole::Learner, UserRole::Admin],
        ),
        (
            "admin and facilitator",
            vec![UserRole::Admin, UserRole::Facilitator],
        ),
    ]
}

fn guide(body: &[u8]) -> Value {
    serde_json::from_slice(body).unwrap()
}

fn assert_guide(who: &str, answer: &Answer) {
    let (status, _, body) = answer;
    assert_eq!(*status, StatusCode::OK, "{who}");
    let v = guide(body);
    assert!(!v["html"].as_str().unwrap_or("").is_empty(), "{who}: html");
    assert!(
        !v["toc"].as_array().is_none_or(|t| t.is_empty()),
        "{who}: toc"
    );
}

#[tokio::test]
async fn help_authoring_for_every_signed_in_role() {
    let env = Env::new();
    for (who, roles) in role_cases() {
        assert_guide(who, &env.get("/api/help/authoring", &roles).await);
    }
    let (_data, local) = local();
    assert_guide("local", &local_get(&local, "/api/help/authoring").await);
}

#[tokio::test]
async fn help_starter_zip_for_every_signed_in_role() {
    let env = Env::new();
    let (status, _, expected) = env.get("/api/manage/starter.zip", &[UserRole::Admin]).await;
    assert_eq!(status, StatusCode::OK);
    assert!(!expected.is_empty());
    for (who, roles) in role_cases() {
        let (status, ctype, body) = env.get("/api/help/starter.zip", &roles).await;
        assert_eq!(status, StatusCode::OK, "{who}");
        assert_eq!(ctype.as_deref(), Some("application/zip"), "{who}");
        assert_eq!(body, expected, "{who}");
    }
    let (_data, local) = local();
    let (status, ctype, body) = local_get(&local, "/api/help/starter.zip").await;
    assert_eq!(status, StatusCode::OK, "local");
    assert_eq!(ctype.as_deref(), Some("application/zip"), "local");
    assert_eq!(body, expected, "local");
}

#[tokio::test]
async fn help_routes_need_a_session_on_the_server() {
    let env = Env::new();
    for path in ["/api/help/authoring", "/api/help/starter.zip"] {
        let (status, _, _) = env.signed_out(path).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{path}");
    }
}

#[tokio::test]
async fn old_manage_authoring_paths_unchanged() {
    let env = Env::new();
    for path in ["/api/manage/authoring", "/api/manage/starter.zip"] {
        let (status, _, _) = env.get(path, &[UserRole::Learner]).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "learner {path}");
        for role in [UserRole::Facilitator, UserRole::Admin] {
            let (status, _, _) = env.get(path, &[role]).await;
            assert_eq!(status, StatusCode::OK, "{role:?} {path}");
        }
    }
    let (_data, local) = local();
    for path in ["/api/manage/authoring", "/api/manage/starter.zip"] {
        let (status, _, _) = local_get(&local, path).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "local {path}");
    }
}

#[tokio::test]
async fn authoring_has_the_hand_over_section() {
    let env = Env::new();
    let (_, _, body) = env.get("/api/help/authoring", &[UserRole::Learner]).await;
    let v = guide(&body);
    let toc = v["toc"].as_array().unwrap();
    assert!(
        toc.iter()
            .any(|t| t["title"] == "16. Handing a course over" && t["level"] == 2),
        "{toc:?}"
    );
    // Sections 1 to 15 keep their numbers, so `?s=N` links still land.
    for n in 1..=15 {
        let prefix = format!("{n}. ");
        assert_eq!(
            toc.iter()
                .filter(|t| t["level"] == 2
                    && t["title"].as_str().is_some_and(|s| s.starts_with(&prefix)))
                .count(),
            1,
            "section {n}"
        );
    }
}
