//! Every `/api` error is `{"error": ...}`, including a body of the wrong
//! shape or type on the older learner routes, and a wrong method; the SPA
//! shell answers only `GET` and `HEAD` (both roles).

use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;
use trainer::accounts::UserRole;
use trainer::module::load_modules;
use trainer::server::ServerConfig;
use trainer::web::auth::SESSION_COOKIE;
use trainer::web::{app, AppState, SharedModules};

const MODULES: &str = "tests/fixtures_sync";

fn modules() -> Arc<SharedModules> {
    let (loaded, errors) = load_modules(Path::new(MODULES));
    Arc::new(SharedModules::new(loaded, errors))
}

struct App {
    app: Router,
    host: &'static str,
    origin: &'static str,
    cookie: String,
    server: bool,
    _data: tempfile::TempDir,
}

fn peer() -> SocketAddr {
    "192.168.1.50:50000".parse().unwrap()
}

fn local() -> App {
    let data = tempfile::tempdir().unwrap();
    let state = AppState::local(modules(), data.path(), 4814, None).unwrap();
    let who = state.store.create_learner("Alex").unwrap();
    App {
        app: app(state).layer(MockConnectInfo(peer())),
        host: "127.0.0.1:4814",
        origin: "http://127.0.0.1:4814",
        cookie: format!("trainer_profile={}", who.id),
        server: false,
        _data: data,
    }
}

fn server() -> App {
    let data = tempfile::tempdir().unwrap();
    let config = ServerConfig {
        bind: "0.0.0.0:8747".parse().unwrap(),
        public_origins: vec!["http://192.168.1.22:8747".parse().unwrap()],
        trusted_proxies: vec![],
        cookie_secure: Default::default(),
        data_dir: data.path().to_path_buf(),
        modules_dir: Some(MODULES.into()),
        facilitator_course_scope: Default::default(),
        update_check_hours: trainer::server::DEFAULT_UPDATE_CHECK_HOURS,
        downloads_dir: None,
    };
    let state = AppState::server(modules(), config).unwrap();
    let srv = state.server.as_deref().unwrap();
    let sam = srv
        .accounts
        .create_user("sam", "Sam", None, &[UserRole::Learner])
        .unwrap();
    let (secret, _) = srv.sessions.create(&sam.id).unwrap();
    App {
        app: app(state).layer(MockConnectInfo(peer())),
        host: "192.168.1.22:8747",
        origin: "http://192.168.1.22:8747",
        cookie: format!("{SESSION_COOKIE}={secret}"),
        server: true,
        _data: data,
    }
}

impl App {
    async fn send(
        &self,
        method: &str,
        path: &str,
        body: Option<(&str, &str)>,
    ) -> (StatusCode, Option<Value>, Vec<u8>) {
        let req = Request::builder()
            .method(method)
            .uri(path)
            .header("host", self.host)
            .header("origin", self.origin)
            .header("cookie", &self.cookie);
        let req = match body {
            Some((ty, text)) => req
                .header("content-type", ty)
                .body(Body::from(text.to_string())),
            None => req.body(Body::empty()),
        }
        .unwrap();
        let res = self.app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes().to_vec();
        (status, serde_json::from_slice(&bytes).ok(), bytes)
    }

    /// The answer is a JSON error with `want`.
    async fn json_error(
        &self,
        method: &str,
        path: &str,
        body: Option<(&str, &str)>,
        want: StatusCode,
    ) {
        let (status, v, raw) = self.send(method, path, body).await;
        let role = if self.server { "server" } else { "local" };
        assert_eq!(
            status,
            want,
            "{role} {method} {path} {body:?}: {}",
            String::from_utf8_lossy(&raw)
        );
        assert!(
            v.as_ref().is_some_and(|v| v["error"].is_string()),
            "{role} {method} {path}: not a JSON error: {}",
            String::from_utf8_lossy(&raw)
        );
    }
}

const JSON: &str = "application/json";
const TEXT: &str = "text/plain";

#[tokio::test]
async fn older_routes_answer_json_errors() {
    for a in [local(), server()] {
        let file = "/api/lessons/sync/01-code/files/main.py";
        a.json_error(
            "PUT",
            file,
            Some((JSON, r#"{"x":1}"#)),
            StatusCode::UNPROCESSABLE_ENTITY,
        )
        .await;
        a.json_error(
            "PUT",
            file,
            Some((TEXT, "hello")),
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
        )
        .await;
        a.json_error("PUT", file, Some((JSON, "{nope")), StatusCode::BAD_REQUEST)
            .await;

        let answers = "/api/lessons/sync/03-boxes/answers";
        a.json_error(
            "PUT",
            answers,
            Some((JSON, r#"{"x":1}"#)),
            StatusCode::UNPROCESSABLE_ENTITY,
        )
        .await;
        a.json_error(
            "PUT",
            answers,
            Some((TEXT, "x")),
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
        )
        .await;

        let check = "/api/lessons/sync/02-answer/check";
        a.json_error(
            "POST",
            check,
            Some((JSON, r#"{"bogus":1}"#)),
            StatusCode::UNPROCESSABLE_ENTITY,
        )
        .await;
        a.json_error(
            "POST",
            check,
            Some((JSON, "not json")),
            StatusCode::BAD_REQUEST,
        )
        .await;
        a.json_error(
            "POST",
            check,
            Some((TEXT, "hello")),
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
        )
        .await;
        // No body at all is still a check (the working copy's answer).
        let (status, v, _) = a.send("POST", check, None).await;
        assert_eq!(status, StatusCode::OK, "{v:?}");
        let (status, v, _) = a
            .send("POST", check, Some((JSON, r#"{"answer":"hello"}"#)))
            .await;
        assert_eq!(status, StatusCode::OK, "{v:?}");
        assert_eq!(v.unwrap()["passed"], true);

        // A wrong method is a JSON 405 in both roles.
        a.json_error(
            "PATCH",
            "/api/progress",
            None,
            StatusCode::METHOD_NOT_ALLOWED,
        )
        .await;
    }
    let a = local();
    a.json_error(
        "POST",
        "/api/learner",
        Some((JSON, r#"{"nope":1}"#)),
        StatusCode::UNPROCESSABLE_ENTITY,
    )
    .await;
    a.json_error(
        "POST",
        "/api/learner",
        Some((TEXT, "Alex")),
        StatusCode::UNSUPPORTED_MEDIA_TYPE,
    )
    .await;
}

#[tokio::test]
async fn spa_fallback_answers_get_and_head_only() {
    for a in [local(), server()] {
        a.json_error("PUT", "/foo", None, StatusCode::METHOD_NOT_ALLOWED)
            .await;
        a.json_error(
            "DELETE",
            "/index.html",
            None,
            StatusCode::METHOD_NOT_ALLOWED,
        )
        .await;
        a.json_error("POST", "/", None, StatusCode::METHOD_NOT_ALLOWED)
            .await;
        let (status, _, raw) = a.send("GET", "/some/route", None).await;
        assert_eq!(status, StatusCode::OK);
        assert!(String::from_utf8_lossy(&raw).contains("<html"), "the shell");
        let (status, _, _) = a.send("HEAD", "/some/route", None).await;
        assert_eq!(status, StatusCode::OK);
        // Unrouted API paths stay a 404, whatever the method.
        a.json_error("PUT", "/api/nope", None, StatusCode::NOT_FOUND)
            .await;
    }
}
