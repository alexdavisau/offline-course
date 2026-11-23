//! Plan 2e Task 7: course visibility. Default visible to all; overrides
//! at import and later; hidden means absent from the library, search,
//! the progress page, a paired device's list and every direct link,
//! which answers exactly as an unknown id does. Admins and facilitators
//! always see every course, and a live event's members its course.
//!
//! The server's bundled folder is `tests/fixtures_events` (the bundled id
//! `events`); the import is `larch`, a copy of the neutral `notes` course
//! with a lesson image and a second chapter (so an event can play it).

#[path = "support/routes.rs"]
mod routes;
#[path = "support/zips.rs"]
mod zips;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use routes::ALL_ROUTES;
use serde_json::{json, Value};
use tower::ServiceExt;
use trainer::accounts::{SystemClock, User, UserRole};
use trainer::courses::vet::{Job, JobState};
use trainer::courses::visibility::{Mode, Visibility};
use trainer::courses::CourseStore;
use trainer::server::{ServerConfig, ServerHooks};
use trainer::web::auth::SESSION_COOKIE;
use trainer::web::roles::{
    ADMIN_ROUTES, COURSE_ROUTES, FACILITATOR_ROUTES, LEARNER_MUTATIONS, SYNC_ROUTES,
};
use trainer::web::{app, AppState, LibrarySource, SharedModules};
use zips::*;

const HOST: &str = "192.168.1.22:8747";
const ORIGIN: &str = "http://192.168.1.22:8747";
/// The imported course and its title: neither may reach someone it's
/// hidden from.
const ID: &str = "larch";
const TITLE: &str = "Larch Grove Primer";
/// An id never imported, as long as [`ID`], so a hidden course's answer
/// can be compared with its byte for byte.
const UNKNOWN: &str = "larcx";
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR";

fn larch(version: &str) -> Files {
    let lesson = |key: &str, expected: &str, extra: &str| {
        format!(
            "+++\nkey = \"{key}\"\nwork_area = \"answer\"\nproject = true\n\n[check]\n\
             type = \"answer\"\nexpected = \"{expected}\"\n+++\n# {key}\n\n## Concept\n\n\
             A colour.{extra}\n\n## Example\n\nGrass is green.\n\n## Try it\n\nType it.\n\n\
             ## Check\n\nYour answer must equal `{expected}`.\n"
        )
    };
    let files = versioned(course("notes"), version);
    let files = with(
        files,
        "module.toml",
        &format!(
            "id = \"{ID}\"\nversion = \"{version}\"\ntitle = \"{TITLE}\"\nkind = \"tech\"\nsummary = \"s\"\n"
        ),
    );
    let files = with(
        files,
        "01-start/01-colour/lesson.md",
        &lesson("colour", "blue", "\n\n![a leaf](assets/leaf.png)"),
    );
    let files = with(files, "02-more/_chapter.md", "# More\n");
    let files = with(
        files,
        "02-more/01-shade/lesson.md",
        &lesson("shade", "green", ""),
    );
    let mut files = with(files, "solutions/02-more/01-shade/answer.txt", "green\n");
    files.push(("assets/leaf.png".into(), PNG.to_vec()));
    files.sort();
    files
}

fn larch_zip() -> Vec<u8> {
    zip_course(&format!("{ID}/"), &larch("1.0.0"))
}

struct Env {
    _tmp: tempfile::TempDir,
    data: PathBuf,
    state: AppState,
    store: Arc<CourseStore>,
    app: Router,
    ada: User,
    fay: User,
    /// A learner the course is hidden from.
    lee: User,
    /// A learner allowed to see it.
    kim: User,
}

/// A response: status, the headers that describe the body, and its bytes.
type Answer = (StatusCode, Vec<(String, String)>, Vec<u8>);

impl Env {
    fn new() -> Self {
        Self::with_scope(Default::default())
    }

    fn with_scope(scope: trainer::courses::policy::FacilitatorScope) -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let data = tmp.path().join("data");
        std::fs::create_dir_all(&data).unwrap();
        let bundled = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures_events");
        let store =
            Arc::new(CourseStore::open(&data.join("progress.db"), Arc::new(SystemClock)).unwrap());
        let (modules, _) = SharedModules::library(LibrarySource::Server {
            modules_dir: Some(bundled.clone()),
            data_dir: data.clone(),
            courses: store.clone(),
        });
        let config = ServerConfig {
            bind: "0.0.0.0:8747".parse().unwrap(),
            public_origins: vec![ORIGIN.parse().unwrap()],
            trusted_proxies: Vec::new(),
            cookie_secure: Default::default(),
            data_dir: data.clone(),
            modules_dir: Some(bundled),
            facilitator_course_scope: scope,
            update_check_hours: trainer::server::DEFAULT_UPDATE_CHECK_HOURS,
            downloads_dir: None,
        };
        let log = Arc::new(Mutex::new(Vec::<String>::new()));
        let hooks = ServerHooks {
            clock: Arc::new(SystemClock),
            log: Arc::new(move |line| log.lock().unwrap().push(line)),
            ..ServerHooks::default()
        };
        let state = AppState::server_with(Arc::new(modules), config, hooks).unwrap();
        let peer: std::net::SocketAddr = "192.168.1.50:50000".parse().unwrap();
        let app = app(state.clone()).layer(MockConnectInfo(peer));
        let server = state.server.clone().unwrap();
        let user = |name: &str, roles: &[UserRole]| {
            server
                .accounts
                .create_user(name, name, None, roles)
                .unwrap()
        };
        Env {
            ada: user("ada", &[UserRole::Admin]),
            fay: user("fay", &[UserRole::Learner, UserRole::Facilitator]),
            lee: user("lee", &[UserRole::Learner]),
            kim: user("kim", &[UserRole::Learner]),
            _tmp: tmp,
            data,
            state,
            store,
            app,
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

    fn cookie(&self, user: &User) -> String {
        let (secret, _) = self.server().sessions.create(&user.id).unwrap();
        format!("{SESSION_COOKIE}={secret}")
    }

    /// One request; `auth` is a session's user or a device's bearer token.
    async fn call(
        &self,
        method: Method,
        path: &str,
        user: Option<&User>,
        bearer: Option<&str>,
        body: Option<(&str, Vec<u8>)>,
    ) -> Answer {
        let mut req = Request::builder()
            .method(method)
            .uri(path)
            .header("host", HOST)
            .header("origin", ORIGIN);
        if let Some(u) = user {
            req = req.header("cookie", self.cookie(u));
        }
        if let Some(t) = bearer {
            req = req.header("authorization", format!("Bearer {t}"));
        }
        let body = match body {
            Some((ty, bytes)) => {
                req = req.header("content-type", ty);
                Body::from(bytes)
            }
            None => Body::empty(),
        };
        let res = self
            .app
            .clone()
            .oneshot(req.body(body).unwrap())
            .await
            .unwrap();
        let status = res.status();
        let headers = res
            .headers()
            .iter()
            .filter(|(k, _)| k.as_str() != "date")
            .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or_default().to_string()))
            .collect();
        let bytes = res.into_body().collect().await.unwrap().to_bytes().to_vec();
        (status, headers, bytes)
    }

    async fn json(
        &self,
        method: Method,
        path: &str,
        user: Option<&User>,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let body = body.map(|b| ("application/json", b.to_string().into_bytes()));
        let (status, _, bytes) = self.call(method, path, user, None, body).await;
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    async fn get(&self, path: &str, user: &User) -> (StatusCode, Value) {
        self.json(Method::GET, path, Some(user), None).await
    }

    /// Uploads `larch` with `query` as Fay; the upload's answer.
    async fn upload(&self, query: &str) -> (StatusCode, Value) {
        let path = format!("/api/manage/courses/upload{query}");
        let body = Some(("application/zip", larch_zip()));
        let (status, _, bytes) = self
            .call(Method::POST, &path, Some(&self.fay), None, body)
            .await;
        (status, serde_json::from_slice(&bytes).unwrap())
    }

    /// Imports `larch` with `query` and waits for it to be installed.
    async fn import(&self, query: &str) {
        let (status, body) = self.upload(query).await;
        assert_eq!(status, StatusCode::ACCEPTED, "{body}");
        let job: Job = self
            .server()
            .jobs
            .wait(body["job"].as_str().unwrap())
            .await
            .unwrap();
        assert_eq!(job.state, JobState::Done, "{job:#?}");
        let c = &job.report.courses[0];
        assert_eq!(
            serde_json::to_value(c.outcome).unwrap(),
            "installed",
            "{c:#?}"
        );
    }

    async fn set(&self, by: &User, rule: Value) -> (StatusCode, Value) {
        let path = format!("/api/manage/courses/{ID}/visibility");
        self.json(Method::PUT, &path, Some(by), Some(rule)).await
    }

    async fn hide_from_all_but(&self, users: &[&User]) {
        let targets: Vec<Value> = users.iter().map(|u| json!({"user": u.id})).collect();
        let (status, body) = self
            .set(&self.fay, json!({"mode": "only", "targets": targets}))
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }

    /// Whether `user`'s library lists the course.
    async fn listed(&self, user: &User) -> bool {
        let (status, list) = self.get("/api/modules", user).await;
        assert_eq!(status, StatusCode::OK, "{list}");
        list.as_array().unwrap().iter().any(|m| m["id"] == ID)
    }

    /// A paired device's bearer token for `user`.
    async fn device(&self, user: &User) -> String {
        let (status, v) = self
            .json(Method::POST, "/api/account/pairing-keys", Some(user), None)
            .await;
        assert_eq!(status, StatusCode::OK, "{v}");
        let key = v["key"].as_str().unwrap();
        let req = Request::builder()
            .method(Method::POST)
            .uri("/api/sync/pair")
            .header("host", HOST)
            .header("authorization", format!("Pairing {key}"))
            .header("content-type", "application/json")
            .body(Body::from(
                json!({"device_id": format!("install-{}", user.username),
                       "device_name": "A laptop",
                       "local_learner_id": format!("local-{}", user.username)})
                .to_string(),
            ))
            .unwrap();
        let res = self.app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        v["device_token"].as_str().unwrap().to_string()
    }

    /// The `cm_log` rows with `action`, as (outcome, data), oldest first.
    fn log_rows(&self, action: &str) -> Vec<(String, Value)> {
        let conn = rusqlite::Connection::open(self.data.join("progress.db")).unwrap();
        let mut stmt = conn
            .prepare("SELECT outcome, data_json FROM cm_log WHERE action = ?1 ORDER BY seq")
            .unwrap();
        stmt.query_map([action], |r| {
            let data: String = r.get(1)?;
            Ok((r.get(0)?, serde_json::from_str(&data).unwrap()))
        })
        .unwrap()
        .map(Result::unwrap)
        .collect()
    }
}

/// `path` with its parameters filled in for course `id`.
fn concrete(path: &str, id: &str) -> String {
    let uri = path
        .replace("{*name}", "answer.txt")
        .replace("{name}", "x")
        .replace("{file}", "leaf.png")
        .replace("{id}", id)
        .replace("{key}", "colour")
        .replace("{version}", "1.0.0")
        .replace("{src}", "0123456789ab")
        .replace("{job}", "00000000-0000-0000-0000-000000000000")
        .replace("{device}", "00000000-0000-0000-0000-00000000000d")
        .replace("{user}", "u-nobody")
        .replace("{team}", "t-nobody")
        .replace("{award}", "a-nobody")
        .replace("{a}", "00000000-0000-0000-0000-00000000000a")
        .replace("{g}", "00000000-0000-0000-0000-00000000000b");
    // A parameter left unfilled would 404 for both ids and pass vacuously.
    assert!(!uri.contains('{'), "fill every parameter of {path}");
    uri
}

/// `answer` for `UNKNOWN`, written as if for `ID`: what a hidden course's
/// answer must be, byte for byte.
fn as_if_hidden(answer: Answer) -> Answer {
    let (status, headers, bytes) = answer;
    let text = String::from_utf8(bytes).unwrap();
    (status, headers, text.replace(UNKNOWN, ID).into_bytes())
}

fn leaks(bytes: &[u8]) -> bool {
    let text = String::from_utf8_lossy(bytes);
    text.contains(ID) || text.contains(TITLE)
}

/// Whether `(method, path)` is a manager's, device's or admin's route.
fn not_a_learner_route(method: &Method, path: &str) -> bool {
    [ADMIN_ROUTES, FACILITATOR_ROUTES, COURSE_ROUTES, SYNC_ROUTES]
        .iter()
        .any(|t| t.iter().any(|(m, p)| m == method && *p == path))
}

#[tokio::test(flavor = "multi_thread")]
async fn hidden_course_absent_from_every_learner_get() {
    let env = Env::new();
    env.import("").await;
    // Lee passes a lesson while it is visible, so his progress page would
    // name it if it counted.
    let check = format!("/api/lessons/{ID}/colour/check");
    let (status, body) = env
        .json(
            Method::POST,
            &check,
            Some(&env.lee),
            Some(json!({"answer": "blue"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (_, progress) = env.get("/api/progress", &env.lee).await;
    assert!(progress.to_string().contains(ID), "{progress}");
    env.hide_from_all_but(&[&env.kim]).await;

    // Kim still has it: the probes below look where it would show.
    assert!(env.listed(&env.kim).await);
    let (status, _) = env
        .get(&concrete("/api/lessons/{id}/{key}", ID), &env.kim)
        .await;
    assert_eq!(status, StatusCode::OK);

    let gets: Vec<&str> = ALL_ROUTES
        .iter()
        .filter(|(m, p)| m == Method::GET && !not_a_learner_route(m, p))
        .map(|(_, p)| *p)
        .collect();
    assert!(gets.len() >= 15, "{gets:?}");
    for path in gets {
        let hidden = env
            .call(Method::GET, &concrete(path, ID), Some(&env.lee), None, None)
            .await;
        if path.contains("{id}") {
            let unknown = env
                .call(
                    Method::GET,
                    &concrete(path, UNKNOWN),
                    Some(&env.lee),
                    None,
                    None,
                )
                .await;
            assert_eq!(hidden, as_if_hidden(unknown), "GET {path}");
            assert!(
                !String::from_utf8_lossy(&hidden.2).contains(TITLE),
                "GET {path}"
            );
        } else {
            assert!(
                !leaks(&hidden.2),
                "GET {path}: {}",
                String::from_utf8_lossy(&hidden.2)
            );
        }
    }
}

/// Avatar unlocks (Avatars_Design section 2) come from the courses the
/// person can see: finishing a course unlocks the detective, and hiding
/// that course from them locks it again, while a choice made stays.
#[tokio::test(flavor = "multi_thread")]
async fn avatar_unlocks_count_only_visible_courses() {
    let env = Env::new();
    env.import("").await;
    let detective = |p: &Value| {
        p["avatars"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["id"] == "detective")
            .unwrap()["unlocked"]
            .clone()
    };
    let check = |key: &str| format!("/api/lessons/{ID}/{key}/check");
    let (status, v) = env
        .json(
            Method::POST,
            &check("colour"),
            Some(&env.lee),
            Some(json!({"answer": "blue"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert!(v.get("new_avatars").is_none(), "{v}");
    let (status, v) = env
        .json(
            Method::POST,
            &check("shade"),
            Some(&env.lee),
            Some(json!({"answer": "green"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["new_avatars"][0]["id"], "detective", "{v}");
    let (_, progress) = env.get("/api/progress", &env.lee).await;
    assert_eq!(detective(&progress), true, "{progress}");
    let (status, v) = env
        .json(
            Method::PUT,
            "/api/prefs",
            Some(&env.lee),
            Some(json!({"avatar": "detective"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");

    env.hide_from_all_but(&[&env.kim]).await;
    let (_, progress) = env.get("/api/progress", &env.lee).await;
    assert_eq!(detective(&progress), false, "{progress}");
    assert_eq!(progress["avatar"], "detective");
    // Kim, who can see it but hasn't finished it, can't choose it.
    let (status, v) = env
        .json(
            Method::PUT,
            "/api/prefs",
            Some(&env.kim),
            Some(json!({"avatar": "detective"})),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
}

#[tokio::test(flavor = "multi_thread")]
async fn hidden_course_acting_routes_404() {
    let env = Env::new();
    env.import("").await;
    env.hide_from_all_but(&[]).await;
    let lesson_routes: Vec<&(Method, &str)> = LEARNER_MUTATIONS
        .iter()
        .filter(|(_, p)| p.starts_with("/api/lessons/{id}/"))
        .collect();
    assert_eq!(lesson_routes.len(), 11, "{lesson_routes:?}");
    for (method, path) in lesson_routes {
        // A body each route would take, so only the id decides.
        let body = match path.rsplit('/').next().unwrap() {
            "check" => Some(json!({"answer": "blue"})),
            "answers" => Some(json!({"answers": ["blue"]})),
            "story" => Some(json!({"path": []})),
            "{*name}" if method == Method::PUT => Some(json!({"content": "x"})),
            _ => None,
        };
        let encode = |b: &Option<Value>| {
            b.as_ref()
                .map(|b| ("application/json", b.to_string().into_bytes()))
        };
        let hidden = env
            .call(
                method.clone(),
                &concrete(path, ID),
                Some(&env.lee),
                None,
                encode(&body),
            )
            .await;
        let unknown = env
            .call(
                method.clone(),
                &concrete(path, UNKNOWN),
                Some(&env.lee),
                None,
                encode(&body),
            )
            .await;
        assert_eq!(hidden.0, StatusCode::NOT_FOUND, "{method} {path}");
        assert_eq!(hidden, as_if_hidden(unknown), "{method} {path}");
    }
    // Nothing was recorded for Lee.
    assert!(env.state.store.events_for(&env.lee.id).unwrap().is_empty());
}

/// A hidden course's certificate (Certificates_Design section 6) answers
/// as an unknown course's does: 404, byte for byte, without its title.
#[tokio::test(flavor = "multi_thread")]
async fn hidden_course_certificate_is_404() {
    let env = Env::new();
    env.import("").await;
    let path = format!("/api/certificate/{ID}");
    let (status, body) = env.get(&path, &env.lee).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["complete"], false, "{body}");
    env.hide_from_all_but(&[]).await;
    let hidden = env
        .call(Method::GET, &path, Some(&env.lee), None, None)
        .await;
    let unknown = env
        .call(
            Method::GET,
            &format!("/api/certificate/{UNKNOWN}"),
            Some(&env.lee),
            None,
            None,
        )
        .await;
    assert_eq!(hidden.0, StatusCode::NOT_FOUND);
    assert_eq!(hidden, as_if_hidden(unknown));
    assert!(!String::from_utf8_lossy(&hidden.2).contains(TITLE));
}

#[tokio::test(flavor = "multi_thread")]
async fn direct_link_to_hidden_course_matches_missing() {
    let env = Env::new();
    env.import("").await;
    let page = format!("/api/modules/{ID}");
    let lesson = format!("/api/lessons/{ID}/colour");
    let (status, _) = env.get(&page, &env.lee).await;
    assert_eq!(status, StatusCode::OK, "visible to all by default");
    env.hide_from_all_but(&[&env.kim]).await;
    for path in [&page, &lesson] {
        let hidden = env
            .call(Method::GET, path, Some(&env.lee), None, None)
            .await;
        let unknown = env
            .call(
                Method::GET,
                &path.replace(ID, UNKNOWN),
                Some(&env.lee),
                None,
                None,
            )
            .await;
        assert_eq!(hidden.0, StatusCode::NOT_FOUND, "{path}");
        assert_eq!(hidden, as_if_hidden(unknown), "{path}");
        let (status, _) = env.get(path, &env.kim).await;
        assert_eq!(status, StatusCode::OK, "{path}");
    }
    assert!(!env.listed(&env.lee).await);
}

#[tokio::test(flavor = "multi_thread")]
async fn hidden_course_assets_refused() {
    let env = Env::new();
    env.import("").await;
    env.hide_from_all_but(&[&env.kim]).await;
    let asset = format!("/module-assets/{ID}/leaf.png");
    let missing = format!("/module-assets/{UNKNOWN}/leaf.png");
    for who in [None, Some(&env.lee)] {
        let hidden = env.call(Method::GET, &asset, who, None, None).await;
        let unknown = env.call(Method::GET, &missing, who, None, None).await;
        assert_eq!(hidden.0, StatusCode::NOT_FOUND, "{who:?}");
        assert_eq!(hidden, as_if_hidden(unknown), "{who:?}");
    }
    // Someone who can see it gets it, from their own session.
    for who in [&env.kim, &env.ada] {
        let (status, _, bytes) = env.call(Method::GET, &asset, Some(who), None, None).await;
        assert_eq!((status, bytes.as_slice()), (StatusCode::OK, PNG));
    }
    // "Everyone except" still needs a session.
    let (status, body) = env
        .set(
            &env.fay,
            json!({"mode": "except", "targets": [{"user": env.lee.id}]}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, _, _) = env.call(Method::GET, &asset, None, None, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _, _) = env
        .call(Method::GET, &asset, Some(&env.kim), None, None)
        .await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test(flavor = "multi_thread")]
async fn visible_course_assets_still_public() {
    let env = Env::new();
    env.import("").await;
    let asset = format!("/module-assets/{ID}/leaf.png");
    let (status, _, bytes) = env.call(Method::GET, &asset, None, None, None).await;
    assert_eq!((status, bytes.as_slice()), (StatusCode::OK, PNG));
    // A bundled course's assets stay public too: hiding an import changes
    // nothing for them.
    env.hide_from_all_but(&[]).await;
    let (status, _) = env.get("/api/modules/events", &env.lee).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test(flavor = "multi_thread")]
async fn hidden_course_not_offered_to_paired_device() {
    let env = Env::new();
    env.import("").await;
    let (lee, kim) = (env.device(&env.lee).await, env.device(&env.kim).await);
    let offered = |answer: Answer| -> Vec<String> {
        assert_eq!(answer.0, StatusCode::OK);
        let v: Value = serde_json::from_slice(&answer.2).unwrap();
        v.as_array()
            .unwrap()
            .iter()
            .map(|m| m["id"].as_str().unwrap().to_string())
            .collect()
    };
    let list = |token: String| {
        let env = &env;
        async move {
            env.call(Method::GET, "/api/sync/modules", None, Some(&token), None)
                .await
        }
    };
    // Built and cached while it is visible to all.
    assert!(offered(list(lee.clone()).await).contains(&ID.to_string()));
    env.hide_from_all_but(&[&env.kim]).await;
    // The cache is shared by every device; the filter is per device user.
    let lee_list = list(lee.clone()).await;
    assert!(
        !leaks(&lee_list.2),
        "{}",
        String::from_utf8_lossy(&lee_list.2)
    );
    assert!(offered(lee_list).contains(&"events".to_string()));
    assert!(offered(list(kim.clone()).await).contains(&ID.to_string()));
    let bundle = format!("/api/sync/modules/{ID}/1.0.0");
    let hidden = env.call(Method::GET, &bundle, None, Some(&lee), None).await;
    let unknown = env
        .call(
            Method::GET,
            &bundle.replace(ID, UNKNOWN),
            None,
            Some(&lee),
            None,
        )
        .await;
    assert_eq!(hidden.0, StatusCode::NOT_FOUND);
    assert_eq!(hidden, as_if_hidden(unknown));
    let (status, _, _) = env.call(Method::GET, &bundle, None, Some(&kim), None).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test(flavor = "multi_thread")]
async fn only_and_except_rules() {
    let env = Env::new();
    env.import("").await;
    let ned = env.user("ned");
    let sees = |u: &User| {
        let u = u.clone();
        let env = &env;
        async move { env.listed(&u).await }
    };
    // Default: everyone.
    for u in [&env.lee, &env.kim, &ned] {
        assert!(sees(u).await, "{}", u.username);
    }
    let (status, detail) = env
        .get(&format!("/api/manage/courses/{ID}"), &env.fay)
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(detail["visibility"], json!({"mode": "all"}));

    // Only Kim.
    let only = json!({"mode": "only", "targets": [{"user": env.kim.id}]});
    let (status, body) = env.set(&env.fay, only.clone()).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["visibility"], only);
    assert!(sees(&env.kim).await && !sees(&env.lee).await && !sees(&ned).await);

    // Everyone but Lee.
    let except = json!({"mode": "except", "targets": [{"user": env.lee.id}]});
    let (status, _) = env.set(&env.ada, except.clone()).await;
    assert_eq!(status, StatusCode::OK);
    assert!(sees(&env.kim).await && sees(&ned).await && !sees(&env.lee).await);
    assert_eq!(
        env.store.visibility(ID).unwrap(),
        Some(Some(Visibility {
            mode: Mode::Except(vec![trainer::courses::targets::Target::User(
                env.lee.id.clone()
            )]),
        }))
    );
    let (_, detail) = env
        .get(&format!("/api/manage/courses/{ID}"), &env.fay)
        .await;
    assert_eq!(detail["visibility"], except);

    // Back to everyone.
    let (status, _) = env.set(&env.fay, json!({"mode": "all"})).await;
    assert_eq!(status, StatusCode::OK);
    assert!(sees(&env.lee).await);

    // Refusals: no such person, a malformed rule, a bundled or unknown
    // course; a learner can't reach the route at all.
    let (status, body) = env
        .set(
            &env.fay,
            json!({"mode": "only", "targets": [{"user": "nobody"}]}),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert!(body["error"].as_str().unwrap().contains("nobody"), "{body}");
    let (status, _) = env.set(&env.fay, json!({"mode": "hidden"})).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    for (course, want) in [
        ("events", StatusCode::CONFLICT),
        ("nope", StatusCode::NOT_FOUND),
    ] {
        let (status, body) = env
            .json(
                Method::PUT,
                &format!("/api/manage/courses/{course}/visibility"),
                Some(&env.fay),
                Some(json!({"mode": "only", "targets": []})),
            )
            .await;
        assert_eq!(status, want, "{course}: {body}");
    }
    let (status, _) = env.set(&env.lee, json!({"mode": "all"})).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert!(sees(&env.lee).await, "nothing changed");

    // Each change is one `visibility` row; refusals are rows too.
    let rows = env.log_rows("visibility");
    let outcomes: Vec<&str> = rows.iter().map(|(o, _)| o.as_str()).collect();
    assert_eq!(
        outcomes,
        [
            "ok",
            "ok",
            "ok",
            "refused",
            "refused",
            "refused",
            "not_found"
        ],
        "{rows:#?}"
    );
    assert_eq!(rows[0].1["from"], json!({"mode": "all"}));
    assert_eq!(rows[0].1["to"], only);
}

#[tokio::test(flavor = "multi_thread")]
async fn managers_always_see() {
    let env = Env::new();
    env.import("").await;
    env.hide_from_all_but(&[]).await;
    assert!(!env.listed(&env.lee).await);
    for who in [&env.ada, &env.fay] {
        assert!(env.listed(who).await, "{}", who.username);
        for path in [
            format!("/api/modules/{ID}"),
            format!("/api/lessons/{ID}/colour"),
        ] {
            let (status, body) = env.get(&path, who).await;
            assert_eq!(status, StatusCode::OK, "{} {path}: {body}", who.username);
        }
        let (status, _, _) = env
            .call(
                Method::GET,
                &format!("/module-assets/{ID}/leaf.png"),
                Some(who),
                None,
                None,
            )
            .await;
        assert_eq!(status, StatusCode::OK);
    }
    // The facilitator's event form lists every course, as before.
    let (status, list) = env.get("/api/facilitator/modules", &env.fay).await;
    assert_eq!(status, StatusCode::OK);
    assert!(list.to_string().contains(ID), "{list}");
}

/// Seats `member` at the one table of an event on the import, as a
/// draft (checking it is still hidden from them), then opens its lobby.
async fn seat_in_live_event(env: &Env, member: &User) {
    // A draft event on the hidden course, with the member seated at its table.
    let (status, body) = env
        .json(
            Method::POST,
            "/api/facilitator/events",
            Some(&env.fay),
            Some(json!({"title": "Larch day", "module_id": ID, "tables": 1, "settings": {}})),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let event = body["id"].as_str().unwrap().to_string();
    let team = body["teams"][0]["id"].as_str().unwrap().to_string();
    let (status, body) = env
        .json(
            Method::POST,
            &format!("/api/facilitator/events/{event}/members"),
            Some(&env.fay),
            Some(json!({"user_ids": [member.id], "team": team})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    // A draft isn't live: still hidden.
    assert!(!env.listed(member).await);
    let (status, body) = env
        .json(
            Method::POST,
            &format!("/api/facilitator/events/{event}/transition"),
            Some(&env.fay),
            Some(json!({"to": "lobby"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

#[tokio::test(flavor = "multi_thread")]
async fn event_member_sees_event_course_when_hidden() {
    let env = Env::new();
    env.import("").await;
    let mel = env.user("mel");
    env.hide_from_all_but(&[]).await;
    seat_in_live_event(&env, &mel).await;
    // Live: Mel sees it everywhere she needs it; Lee still doesn't.
    assert!(env.listed(&mel).await);
    assert!(!env.listed(&env.lee).await);
    for path in [
        format!("/api/modules/{ID}"),
        format!("/api/lessons/{ID}/colour"),
    ] {
        let (status, body) = env.get(&path, &mel).await;
        assert_eq!(status, StatusCode::OK, "{path}: {body}");
    }
    let (status, _, _) = env
        .call(
            Method::GET,
            &format!("/module-assets/{ID}/leaf.png"),
            Some(&mel),
            None,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
}

/// M4: the live-event exemption is for playing in the web app only. A
/// member the course is hidden from isn't offered it on a paired device,
/// and its bundle is 404 there, as for an unknown course, while web play
/// during the event still works.
#[tokio::test(flavor = "multi_thread")]
async fn event_member_cannot_download_hidden_event_course() {
    let env = Env::new();
    env.import("").await;
    let mel = env.user("mel");
    let device = env.device(&mel).await;
    env.hide_from_all_but(&[]).await;
    seat_in_live_event(&env, &mel).await;
    // Web play works.
    assert!(env.listed(&mel).await);
    let (status, body) = env.get(&format!("/api/lessons/{ID}/colour"), &mel).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    // The device is neither offered nor given it.
    let list = env
        .call(Method::GET, "/api/sync/modules", None, Some(&device), None)
        .await;
    assert_eq!(list.0, StatusCode::OK);
    assert!(!leaks(&list.2), "{}", String::from_utf8_lossy(&list.2));
    let bundle = format!("/api/sync/modules/{ID}/1.0.0");
    let hidden = env
        .call(Method::GET, &bundle, None, Some(&device), None)
        .await;
    let unknown = env
        .call(
            Method::GET,
            &bundle.replace(ID, UNKNOWN),
            None,
            Some(&device),
            None,
        )
        .await;
    assert_eq!(hidden.0, StatusCode::NOT_FOUND);
    assert_eq!(hidden, as_if_hidden(unknown));
    // Once it is visible to her, the device gets it.
    env.hide_from_all_but(&[&mel]).await;
    let (status, _, _) = env
        .call(Method::GET, &bundle, None, Some(&device), None)
        .await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test(flavor = "multi_thread")]
async fn visibility_set_at_upload() {
    let env = Env::new();
    // A rule naming nobody who exists, or that doesn't parse, is refused
    // before anything is read.
    let bad = format!(
        "?visibility={}",
        urlencode(r#"{"mode":"only","targets":[{"user":"nobody"}]}"#)
    );
    let (status, body) = env.upload(&bad).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    let (status, _) = env.upload("?visibility=hidden").await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(env.store.course(ID).unwrap().is_none());

    // A dry run checks the rule and sets nothing.
    let rule = json!({"mode": "only", "targets": [{"user": env.kim.id}]});
    let query = format!("?visibility={}", urlencode(&rule.to_string()));
    let (status, body) = env.upload(&format!("{query}&dry_run=true")).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    env.server()
        .jobs
        .wait(body["job"].as_str().unwrap())
        .await
        .unwrap();
    assert!(env.store.course(ID).unwrap().is_none());

    // The import: hidden from Lee from its first moment, shown to Kim.
    env.import(&query).await;
    assert!(env.listed(&env.kim).await);
    assert!(!env.listed(&env.lee).await);
    let (_, detail) = env
        .get(&format!("/api/manage/courses/{ID}"), &env.fay)
        .await;
    assert_eq!(detail["visibility"], rule);
    let rows = env.log_rows("visibility");
    assert_eq!(rows.len(), 1, "{rows:#?}");
    assert_eq!(rows[0].1["to"], rule);
    // Its `install` row comes before its rule, and its `activate` after:
    // it was never loaded visible to all.
    let conn = rusqlite::Connection::open(env.data.join("progress.db")).unwrap();
    let order: Vec<String> = conn
        .prepare("SELECT action FROM cm_log WHERE course_id = ?1 AND action IN ('install', 'visibility', 'activate') ORDER BY seq")
        .unwrap()
        .query_map([ID], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(order, ["install", "visibility", "activate"]);

    // An upload's rule is for a new course: another rule for an imported
    // one is refused, not ignored; the same rule is fine.
    let (status, body) = env.upload("?visibility=all").await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert!(
        body["error"].as_str().unwrap().contains("course's page"),
        "{body}"
    );
    let (status, body) = env.upload(&query).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    env.server()
        .jobs
        .wait(body["job"].as_str().unwrap())
        .await
        .unwrap();
}

fn urlencode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// The files a device would push for `id`'s lesson `colour`, keeping
/// `name` at `revision`.
fn push_body(id: &str, name: &str, revision: i64) -> Value {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    json!({"files": [{"module_id": id, "lesson_key": "colour", "revision": revision,
                      "name": name, "content": "blue", "edited_at": now}]})
}

#[tokio::test(flavor = "multi_thread")]
async fn hidden_course_push_matches_missing() {
    let env = Env::new();
    env.import("").await;
    env.hide_from_all_but(&[&env.kim]).await;
    let (lee, kim) = (env.device(&env.lee).await, env.device(&env.kim).await);
    let push = |token: &str, body: Value| {
        let (env, token) = (&env, token.to_string());
        async move {
            let body = Some(("application/json", body.to_string().into_bytes()));
            env.call(Method::POST, "/api/sync/push", None, Some(&token), body)
                .await
        }
    };
    // Whatever a probe names (a file the lesson keeps or not, any
    // revision), a hidden course answers as an unknown one.
    for (name, revision) in [("answer.txt", 0), ("answers.toml", 0), ("answer.txt", 9)] {
        let hidden = push(&lee, push_body(ID, name, revision)).await;
        let unknown = push(&lee, push_body(UNKNOWN, name, revision)).await;
        assert_eq!(
            hidden.0,
            StatusCode::UNPROCESSABLE_ENTITY,
            "{name} {revision}"
        );
        assert_eq!(hidden, as_if_hidden(unknown), "{name} {revision}");
    }
    // Nothing was stored for Lee; Kim, who sees it, can push the same file.
    let server = env.server();
    assert!(server.files.since(&env.lee.id, 0, 100).unwrap().is_empty());
    let (status, _, bytes) = push(&kim, push_body(ID, "answer.txt", 0)).await;
    assert_eq!(
        status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&bytes)
    );
    assert_eq!(server.files.since(&env.kim.id, 0, 100).unwrap().len(), 1);
}

/// Every other route that names a course in its path (the local app's,
/// the pty preflight, the sync bundle): a hidden course answers as an
/// unknown one, for a session and for a paired device.
#[tokio::test(flavor = "multi_thread")]
async fn every_other_route_naming_a_course_matches_missing() {
    let env = Env::new();
    env.import("").await;
    env.hide_from_all_but(&[]).await;
    let token = env.device(&env.lee).await;
    let rows: Vec<&(Method, &str)> = LEARNER_MUTATIONS
        .iter()
        .chain(SYNC_ROUTES)
        .filter(|(_, p)| p.contains("{id}") && !p.starts_with("/api/lessons/"))
        .collect();
    // The rows that reach course logic, by name (the others answer before
    // any course lookup on the server role, and pass trivially).
    const BUNDLE: (Method, &str) = (Method::GET, "/api/sync/modules/{id}/{version}");
    assert!(
        rows.iter().any(|(m, p)| *m == BUNDLE.0 && *p == BUNDLE.1),
        "the walk must reach the sync bundle: {rows:?}"
    );
    // `POST /api/sync/push` names its course in the body, not the path,
    // so this walk can't drive it: `hidden_course_push_matches_missing`
    // covers it. Pinned here so a renamed push row is noticed.
    assert!(SYNC_ROUTES
        .iter()
        .any(|(m, p)| *m == Method::POST && *p == "/api/sync/push" && !p.contains("{id}")));
    let mut bundle_checked = false;
    for (method, path) in rows {
        let sync = path.starts_with("/api/sync/");
        let (user, bearer) = if sync {
            (None, Some(token.as_str()))
        } else {
            (Some(&env.lee), None)
        };
        let hidden = env
            .call(method.clone(), &concrete(path, ID), user, bearer, None)
            .await;
        let unknown = env
            .call(method.clone(), &concrete(path, UNKNOWN), user, bearer, None)
            .await;
        assert_eq!(hidden, as_if_hidden(unknown), "{method} {path}");
        assert!(
            !String::from_utf8_lossy(&hidden.2).contains(TITLE),
            "{method} {path}"
        );
        if *method == BUNDLE.0 && *path == BUNDLE.1 {
            // Not an inert answer: the bundle route's own "no module".
            assert_eq!(hidden.0, StatusCode::NOT_FOUND);
            assert!(
                String::from_utf8_lossy(&hidden.2).contains("The server has no module"),
                "{}",
                String::from_utf8_lossy(&hidden.2)
            );
            bundle_checked = true;
        }
    }
    assert!(bundle_checked);
}

/// `concrete` fills every parameter of every route in the inventory, so a
/// walk over any table never meets an unfilled one.
#[test]
fn concrete_fills_every_inventoried_parameter() {
    for (_, path) in ALL_ROUTES {
        concrete(path, ID);
    }
}

/// Minor 2: a new course's rule is in its row from the transaction that
/// records it, before anything could activate it.
#[tokio::test(flavor = "multi_thread")]
async fn upload_rule_recorded_with_the_course_row() {
    use trainer::courses::{InstallPlan, Origin};
    let env = Env::new();
    let rule = Visibility {
        mode: Mode::Only(vec![trainer::courses::targets::Target::User(
            env.kim.id.clone(),
        )]),
    };
    env.store
        .record_install_with_visibility(
            "fern",
            "1.0.0",
            &InstallPlan::New { digest: "d".into() },
            &Origin::Upload,
            &json!({}),
            Some(&env.fay.id),
            Some(&rule),
        )
        .unwrap();
    let c = env.store.course("fern").unwrap().unwrap();
    assert_eq!(c.active_version, None);
    assert_eq!(Visibility::parse(&c.visibility_json), Some(rule.clone()));
    let rows = env.log_rows("visibility");
    assert_eq!(rows.len(), 1, "{rows:#?}");
    assert_eq!(rows[0].1["to"], json!(rule));
    // Without a rule, the default.
    env.store
        .record_install(
            "moss",
            "1.0.0",
            &InstallPlan::New { digest: "d".into() },
            &Origin::Upload,
            &json!({}),
            None,
        )
        .unwrap();
    let c = env.store.course("moss").unwrap().unwrap();
    assert_eq!(Visibility::parse(&c.visibility_json), Some(Visibility::ALL));
    assert_eq!(env.log_rows("visibility").len(), 1);
}

/// Minor 3: the job itself refuses an upload rule for an imported course
/// with another rule, even past the route's check.
#[tokio::test(flavor = "multi_thread")]
async fn job_refuses_upload_rule_for_an_imported_course() {
    use trainer::courses::{package, vet, Origin};
    let env = Env::new();
    env.import("").await;
    let pkg = package::read(&zip_course(&format!("{ID}/"), &larch("1.1.0"))).unwrap();
    let rule = Visibility {
        mode: Mode::Only(vec![]),
    };
    let job = vet::run_with_visibility(
        &env.state,
        pkg,
        Origin::Upload,
        Some(&env.fay.id),
        false,
        Some(rule),
    )
    .unwrap();
    let job = env.server().jobs.wait(&job).await.unwrap();
    let c = &job.report.courses[0];
    assert_eq!(
        serde_json::to_value(c.outcome).unwrap(),
        "refused",
        "{c:#?}"
    );
    assert!(
        c.diagnostics.iter().any(|d| d.contains("course's page")),
        "{c:#?}"
    );
    assert!(!env.store.has_version(ID, "1.1.0").unwrap());
    assert_eq!(
        env.store.visibility(ID).unwrap(),
        Some(Some(Visibility::ALL))
    );
    assert!(env.listed(&env.lee).await);
}

/// Minor 6: under `--facilitator-course-scope own`, another facilitator's
/// course is 403 on the visibility route, and nothing changes.
#[tokio::test(flavor = "multi_thread")]
async fn own_scope_facilitator_cannot_change_anothers_visibility() {
    let env = Env::with_scope(trainer::courses::policy::FacilitatorScope::Own);
    // Fay imports it; Gus is another facilitator.
    env.import("").await;
    let gus = env
        .server()
        .accounts
        .create_user(
            "gus",
            "gus",
            None,
            &[UserRole::Learner, UserRole::Facilitator],
        )
        .unwrap();
    let (status, body) = env.set(&gus, json!({"mode": "only", "targets": []})).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    assert_eq!(
        env.store.visibility(ID).unwrap(),
        Some(Some(Visibility::ALL))
    );
    assert!(env.listed(&env.lee).await);
    let rows = env.log_rows("visibility");
    assert_eq!(rows.len(), 1, "{rows:#?}");
    assert_eq!(rows[0].0, "forbidden");
    // Fay and admins still can.
    let (status, _) = env
        .set(&env.fay, json!({"mode": "only", "targets": []}))
        .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = env.set(&env.ada, json!({"mode": "all"})).await;
    assert_eq!(status, StatusCode::OK);
}

/// A module whose files can't be read answers the device's list and its
/// bundle with a fixed 500: the io error, which can name the server's
/// paths, goes to the server log only.
#[tokio::test(flavor = "multi_thread")]
async fn unreadable_module_files_answer_a_fixed_500() {
    let env = Env::new();
    env.import("").await;
    let kim = env.device(&env.kim).await;
    let root = env
        .state
        .modules
        .snapshot()
        .modules
        .iter()
        .find(|m| m.id == ID)
        .unwrap()
        .root
        .clone();
    std::fs::remove_dir_all(&root).unwrap();
    let data = env.data.display().to_string();
    for path in [
        "/api/sync/modules".to_string(),
        format!("/api/sync/modules/{ID}/1.0.0"),
    ] {
        let (status, _, body) = env.call(Method::GET, &path, None, Some(&kim), None).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{path}");
        let v: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(
            v["error"], "The server couldn't read the module's files",
            "{path}: {v}"
        );
        assert!(!v.to_string().contains(&data), "{path}: {v}");
        assert!(!v.to_string().contains("os error"), "{path}: {v}");
    }
}

/// Passes both of the import's lessons as `user`.
async fn pass_larch(env: &Env, user: &User) {
    for (key, answer) in [("colour", "blue"), ("shade", "green")] {
        let (status, body) = env
            .json(
                Method::POST,
                &format!("/api/lessons/{ID}/{key}/check"),
                Some(user),
                Some(json!({"answer": answer})),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{key}: {body}");
        assert_eq!(body["passed"], true, "{key}: {body}");
    }
}

/// On the server a certificate names the learner by their account's
/// display name, not their username (Certificates_Design section 3).
#[tokio::test(flavor = "multi_thread")]
async fn server_certificate_names_the_display_name() {
    let env = Env::new();
    env.import("").await;
    let nia = env
        .server()
        .accounts
        .create_user("nia", "Nia Okafor", None, &[UserRole::Learner])
        .unwrap();
    pass_larch(&env, &nia).await;
    let (status, body) = env.get(&format!("/api/certificate/{ID}"), &nia).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["complete"], true, "{body}");
    assert_eq!(body["name"], "Nia Okafor", "{body}");
}

/// A member's event view of a course has no certificate banner, even
/// when they have earned its certificate on their own (section 5).
#[tokio::test(flavor = "multi_thread")]
async fn event_course_view_has_no_certificate() {
    let env = Env::new();
    env.import("").await;
    let mel = env.user("mel");
    pass_larch(&env, &mel).await;
    let path = format!("/api/modules/{ID}");
    let (status, own) = env.get(&path, &mel).await;
    assert_eq!(status, StatusCode::OK, "{own}");
    assert_eq!(own["certificate"], json!({"phrase": "completed"}), "{own}");
    env.hide_from_all_but(&[]).await;
    seat_in_live_event(&env, &mel).await;
    let (status, seated) = env.get(&path, &mel).await;
    assert_eq!(status, StatusCode::OK, "{seated}");
    assert!(seated["chapters"][0].get("part").is_some(), "{seated}");
    assert_eq!(seated["certificate"], Value::Null, "{seated}");
}
