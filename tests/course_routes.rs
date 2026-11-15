//! Plan 2e Task 4: the course management routes, the facilitator-scope
//! switch, the library gate and `swap` (live events win, final boards are
//! kept first, drafts follow), uploads and the audit log.
//!
//! The server's bundled folder is `tests/fixtures_events` (the bundled
//! id `events`); imports are the neutral `notes` course, given a second
//! chapter so an event can play it.

#[path = "support/github.rs"]
mod github_stub;
#[path = "support/zips.rs"]
mod zips;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;
use trainer::accounts::{ManualClock, SystemClock, User, UserRole};
use trainer::courses::policy::FacilitatorScope;
use trainer::courses::vet::{Job, JobState, Outcome};
use trainer::courses::CourseStore;
use trainer::server::{ServerConfig, ServerHooks};
use trainer::web::auth::SESSION_COOKIE;
use trainer::web::roles::COURSE_ROUTES;
use trainer::web::{app, AppState, LibrarySource, SharedModules};
use zips::*;

const HOST: &str = "192.168.1.22:8747";
const ORIGIN: &str = "http://192.168.1.22:8747";
const COURSES: &str = "/api/manage/courses";

/// `notes` at `version`, with a second chapter: an event plays the first
/// and gates the second.
fn notes(version: &str) -> Files {
    let lesson = |key: &str, expected: &str| {
        format!(
            "+++\nkey = \"{key}\"\nwork_area = \"answer\"\nproject = true\n\n[check]\n\
             type = \"answer\"\nexpected = \"{expected}\"\n+++\n# {key}\n\n## Concept\n\n\
             A colour.\n\n## Example\n\nGrass is green.\n\n## Try it\n\nType it.\n\n\
             ## Check\n\nYour answer must equal `{expected}`.\n"
        )
    };
    let files = versioned(course("notes"), version);
    let files = with(files, "02-more/_chapter.md", "# More\n");
    let files = with(
        files,
        "02-more/01-shade/lesson.md",
        &lesson("shade", "green"),
    );
    with(files, "solutions/02-more/01-shade/answer.txt", "green\n")
}

fn notes_zip(version: &str) -> Vec<u8> {
    zip_course("notes/", &notes(version))
}

struct Env {
    _tmp: tempfile::TempDir,
    data: PathBuf,
    state: AppState,
    store: Arc<CourseStore>,
    app: Router,
    log: Arc<Mutex<Vec<String>>>,
    clock: Arc<ManualClock>,
    /// An admin (who doesn't hold `facilitator`).
    ada: User,
    /// A facilitator.
    fay: User,
    /// GitHub, for the source routes (Task 5): a local fake.
    gh: github_stub::FakeGithub,
}

impl Env {
    fn new() -> Self {
        Self::with_scope(FacilitatorScope::default())
    }

    fn with_scope(scope: FacilitatorScope) -> Self {
        let bundled = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures_events");
        Self::build(scope, tempfile::tempdir().unwrap(), bundled)
    }

    /// A server whose bundled folder is a copy in its scratch folder, so a
    /// test can play an image upgrade that bundles another course.
    fn with_own_bundled() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let bundled = tmp.path().join("bundled");
        let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures_events");
        write_tree(&bundled, &read_tree(&fixtures));
        Self::build(FacilitatorScope::default(), tmp, bundled)
    }

    fn build(scope: FacilitatorScope, tmp: tempfile::TempDir, bundled: PathBuf) -> Self {
        let data = tmp.path().join("data");
        std::fs::create_dir_all(&data).unwrap();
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
        let log = Arc::new(Mutex::new(Vec::new()));
        let sink = log.clone();
        let clock = Arc::new(ManualClock::new(SystemTime::now()));
        let gh = github_stub::FakeGithub::new();
        let hooks = ServerHooks {
            clock: clock.clone(),
            log: Arc::new(move |line| sink.lock().unwrap().push(line)),
            github: gh.hooks(),
        };
        let state = AppState::server_with(Arc::new(modules), config, hooks).unwrap();
        let peer: std::net::SocketAddr = "192.168.1.50:50000".parse().unwrap();
        let app = app(state.clone()).layer(MockConnectInfo(peer));
        let mut env = Env {
            _tmp: tmp,
            data,
            state,
            store,
            app,
            log,
            clock,
            ada: dummy(),
            fay: dummy(),
            gh,
        };
        env.ada = env.user("ada", &[UserRole::Admin]);
        env.fay = env.user("fay", &[UserRole::Learner, UserRole::Facilitator]);
        env
    }

    fn server(&self) -> &trainer::server::ServerState {
        self.state.server.as_deref().unwrap()
    }

    fn user(&self, name: &str, roles: &[UserRole]) -> User {
        self.server()
            .accounts
            .create_user(name, name, None, roles)
            .unwrap()
    }

    fn cookie(&self, user: &User) -> String {
        let (secret, _) = self.server().sessions.create(&user.id).unwrap();
        format!("{SESSION_COOKIE}={secret}")
    }

    async fn raw(
        &self,
        user: Option<&User>,
        method: Method,
        path: &str,
        content_type: Option<&str>,
        body: Vec<u8>,
    ) -> (StatusCode, Value) {
        let mut req = Request::builder()
            .method(method)
            .uri(path)
            .header("host", HOST)
            .header("origin", ORIGIN);
        if let Some(u) = user {
            req = req.header("cookie", self.cookie(u));
        }
        if let Some(t) = content_type {
            req = req.header("content-type", t);
        }
        let res = self
            .app
            .clone()
            .oneshot(req.body(Body::from(body)).unwrap())
            .await
            .unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    async fn send(
        &self,
        user: &User,
        method: Method,
        path: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        match body {
            Some(b) => {
                self.raw(
                    Some(user),
                    method,
                    path,
                    Some("application/json"),
                    b.to_string().into_bytes(),
                )
                .await
            }
            None => self.raw(Some(user), method, path, None, Vec::new()).await,
        }
    }

    /// Uploads `zip` as `user`; the upload's answer.
    async fn upload(&self, user: &User, zip: Vec<u8>, query: &str) -> (StatusCode, Value) {
        let path = format!("{COURSES}/upload{query}");
        self.raw(
            Some(user),
            Method::POST,
            &path,
            Some("application/zip"),
            zip,
        )
        .await
    }

    /// Uploads `zip` as `user` and waits for its job: the job as the job
    /// route shows it.
    async fn import(&self, user: &User, zip: Vec<u8>) -> Value {
        let (status, body) = self.upload(user, zip, "").await;
        assert_eq!(status, StatusCode::ACCEPTED, "{body}");
        let job = body["job"].as_str().unwrap().to_string();
        let done: Job = self.server().jobs.wait(&job).await.unwrap();
        assert_eq!(done.state, JobState::Done, "{done:#?}");
        let (status, v) = self
            .send(user, Method::GET, &format!("/api/manage/jobs/{job}"), None)
            .await;
        assert_eq!(status, StatusCode::OK, "{v}");
        v
    }

    /// [`import`](Self::import) of one course: its outcome and diagnostics.
    async fn import_one(&self, user: &User, version: &str) -> (Outcome, Vec<String>) {
        let v = self.import(user, notes_zip(version)).await;
        let c = &v["report"]["courses"][0];
        let outcome = match c["outcome"].as_str().unwrap() {
            "installed" => Outcome::Installed,
            "ready" => Outcome::Ready,
            "noop" => Outcome::Noop,
            "refused" => Outcome::Refused,
            "waiting_for_event" => Outcome::WaitingForEvent,
            other => panic!("{other}"),
        };
        let diags = c["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| d.as_str().unwrap().to_string())
            .collect();
        (outcome, diags)
    }

    fn loaded(&self, id: &str) -> Option<String> {
        self.state
            .modules
            .snapshot()
            .modules
            .iter()
            .find(|m| m.id == id)
            .map(|m| m.version.clone())
    }

    fn active(&self) -> Option<String> {
        self.store.active_map().unwrap().get("notes").cloned()
    }

    async fn activate(&self, user: &User, id: &str, version: &str) -> (StatusCode, Value) {
        self.send(
            user,
            Method::POST,
            &format!("{COURSES}/{id}/activate"),
            Some(json!({ "version": version })),
        )
        .await
    }

    async fn remove(&self, user: &User, id: &str) -> (StatusCode, Value) {
        self.send(user, Method::DELETE, &format!("{COURSES}/{id}"), None)
            .await
    }

    /// A draft event on `notes` called `title`, with one table and `members`
    /// seated at it; its id and table.
    async fn event(&self, title: &str, members: &[&User]) -> (String, String) {
        self.event_with(title, members, json!({})).await
    }

    /// A test event (Plan 2d.1) on `notes`, as [`Self::event`].
    async fn test_event(&self, title: &str, members: &[&User]) -> (String, String) {
        self.event_with(title, members, json!({ "test": true }))
            .await
    }

    async fn event_with(
        &self,
        title: &str,
        members: &[&User],
        settings: Value,
    ) -> (String, String) {
        let (status, body) = self
            .send(
                &self.fay,
                Method::POST,
                "/api/facilitator/events",
                Some(json!({"title": title, "module_id": "notes", "tables": 1,
                            "settings": settings})),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        let id = body["id"].as_str().unwrap().to_string();
        let team = body["teams"][0]["id"].as_str().unwrap().to_string();
        if !members.is_empty() {
            let ids: Vec<&str> = members.iter().map(|u| u.id.as_str()).collect();
            let (status, body) = self
                .send(
                    &self.fay,
                    Method::POST,
                    &format!("/api/facilitator/events/{id}/members"),
                    Some(json!({"user_ids": ids, "team": team})),
                )
                .await;
            assert_eq!(status, StatusCode::OK, "{body}");
        }
        (id, team)
    }

    async fn go(&self, event: &str, to: &str) -> (StatusCode, Value) {
        self.send(
            &self.fay,
            Method::POST,
            &format!("/api/facilitator/events/{event}/transition"),
            Some(json!({ "to": to })),
        )
        .await
    }

    /// Moves `event` through the states to `to`.
    async fn reach(&self, event: &str, to: &str) {
        let path: &[&str] = match to {
            "lobby" => &["lobby"],
            "running" => &["lobby", "running"],
            "paused" => &["lobby", "running", "paused"],
            "revealed" => &["lobby", "running", "revealed"],
            other => panic!("{other}"),
        };
        for step in path {
            let (status, body) = self.go(event, step).await;
            assert_eq!(status, StatusCode::OK, "{step}: {body}");
        }
    }

    fn event_row(&self, id: &str) -> trainer::eventmode::Event {
        self.server().events.get(id).unwrap()
    }

    fn lines(&self) -> Vec<String> {
        self.log.lock().unwrap().clone()
    }

    /// The `source_id` of each `cm_log` row logged as `action`, after the
    /// first `skip` rows.
    fn source_ids(&self, skip: usize, action: &str) -> Vec<Option<String>> {
        let conn = rusqlite::Connection::open(self.data.join("progress.db")).unwrap();
        let mut stmt = conn
            .prepare("SELECT action, source_id FROM cm_log ORDER BY seq")
            .unwrap();
        stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get(1)?)))
            .unwrap()
            .map(Result::unwrap)
            .skip(skip)
            .filter(|(a, _)| a == action)
            .map(|(_, s)| s)
            .collect()
    }

    /// The `cm_log` rows, oldest first.
    fn rows(&self) -> Vec<Row> {
        let conn = rusqlite::Connection::open(self.data.join("progress.db")).unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT action, course_id, actor_user_id, outcome, data_json FROM cm_log ORDER BY seq",
            )
            .unwrap();
        stmt.query_map([], |r| {
            let data: String = r.get(4)?;
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                serde_json::from_str(&data).unwrap_or(Value::Null),
            ))
        })
        .unwrap()
        .map(Result::unwrap)
        .collect()
    }
}

/// A `cm_log` row: action, course, actor, outcome and data.
type Row = (String, Option<String>, Option<String>, String, Value);

fn write_tree(root: &std::path::Path, files: &Files) {
    for (path, bytes) in files {
        let p = root.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, bytes).unwrap();
    }
}

fn dummy() -> User {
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

fn error_of(v: &Value) -> &str {
    v["error"].as_str().unwrap_or_default()
}

// ----------------------------------------------------------------- rights

#[tokio::test(flavor = "multi_thread")]
async fn facilitator_scope_switch_both_ways() {
    for scope in [FacilitatorScope::Own, FacilitatorScope::All] {
        let env = Env::with_scope(scope);
        // Fay (A) imports the course; Gus (B) is another facilitator.
        let gus = env.user("gus", &[UserRole::Learner, UserRole::Facilitator]);
        assert_eq!(
            env.import_one(&env.fay, "1.0.0").await.0,
            Outcome::Installed
        );
        assert_eq!(
            env.import_one(&env.fay, "1.1.0").await.0,
            Outcome::Installed
        );
        let own = scope == FacilitatorScope::Own;

        // Reading needs only the role.
        let (status, list) = env.send(&gus, Method::GET, COURSES, None).await;
        assert_eq!(status, StatusCode::OK, "{list}");
        let row = list["courses"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == "notes")
            .unwrap()
            .clone();
        assert_eq!(row["can_manage"], !own, "{scope:?} {row}");
        assert_eq!(row["imported_by"], "fay");
        let (status, _) = env
            .send(&gus, Method::GET, &format!("{COURSES}/notes"), None)
            .await;
        assert_eq!(status, StatusCode::OK);

        // B on A's course: activate, a new version by upload, remove.
        let (status, body) = env.activate(&gus, "notes", "1.0.0").await;
        let (up, up_body) = env.upload(&gus, notes_zip("1.2.0"), "").await;
        if own {
            assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
            assert_eq!(up, StatusCode::FORBIDDEN, "{up_body}");
            let (status, body) = env.remove(&gus, "notes").await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
            assert_eq!(env.active().as_deref(), Some("1.1.0"), "nothing changed");
            assert!(!env.store.has_version("notes", "1.2.0").unwrap());
            // A new course needs only the role, under either scope.
            let other = zip_course(
                "notes2/",
                &with(
                    notes("1.0.0"),
                    "module.toml",
                    "id = \"notes2\"\nversion = \"1.0.0\"\ntitle = \"Notes 2\"\nkind = \"tech\"\nsummary = \"s\"\n",
                ),
            );
            let job = env.import(&gus, other).await;
            assert_eq!(job["report"]["courses"][0]["outcome"], "installed", "{job}");
        } else {
            assert_eq!(status, StatusCode::OK, "{body}");
            assert_eq!(up, StatusCode::ACCEPTED, "{up_body}");
            env.server()
                .jobs
                .wait(up_body["job"].as_str().unwrap())
                .await
                .unwrap();
            assert_eq!(env.active().as_deref(), Some("1.2.0"));
            let (status, body) = env.remove(&gus, "notes").await;
            assert_eq!(status, StatusCode::OK, "{body}");
        }

        // Admins pass under both.
        let env = Env::with_scope(scope);
        env.import_one(&env.fay, "1.0.0").await;
        env.import_one(&env.fay, "1.1.0").await;
        let (status, body) = env.activate(&env.ada, "notes", "1.0.0").await;
        assert_eq!(status, StatusCode::OK, "{scope:?} {body}");
        let (status, body) = env.remove(&env.ada, "notes").await;
        assert_eq!(status, StatusCode::OK, "{scope:?} {body}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn bundled_courses_read_only() {
    let env = Env::new();
    assert_eq!(env.loaded("events").as_deref(), Some("0.1.0"));
    for user in [&env.ada, &env.fay] {
        let (status, body) = env.activate(user, "events", "0.1.0").await;
        assert_eq!(status, StatusCode::CONFLICT, "{body}");
        assert!(error_of(&body).contains("--modules folder"), "{body}");
        let (status, body) = env.remove(user, "events").await;
        assert_eq!(status, StatusCode::CONFLICT, "{body}");
        assert!(error_of(&body).contains("--modules folder"), "{body}");
    }
    // Listed and shown as read-only; still loaded.
    let (_, list) = env.send(&env.ada, Method::GET, COURSES, None).await;
    let row = &list["courses"][0];
    assert_eq!(row["id"], "events");
    assert_eq!(row["read_only"], true);
    assert_eq!(row["can_manage"], false);
    let (status, detail) = env
        .send(&env.fay, Method::GET, &format!("{COURSES}/events"), None)
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(detail["kind"], "bundled");
    assert_eq!(env.loaded("events").as_deref(), Some("0.1.0"));
    // An unknown id is 404.
    let (status, _) = env.activate(&env.ada, "nope", "1.0.0").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

// ---------------------------------------------------------------- uploads

#[tokio::test(flavor = "multi_thread")]
async fn upload_over_cap_is_413() {
    let env = Env::new();
    let big = vec![0u8; 25 * 1024 * 1024 + 1];
    let (status, body) = env.upload(&env.ada, big, "").await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE, "{body}");
    assert!(error_of(&body).contains("25 MB"), "{body}");
    // Over axum's 2 MB default and under the cap: read, then refused as
    // not a zip, not as too large.
    let (status, body) = env.upload(&env.ada, vec![0u8; 3 * 1024 * 1024], "").await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
}

#[tokio::test(flavor = "multi_thread")]
async fn upload_wrong_content_type_is_415() {
    let env = Env::new();
    for t in [Some("application/json"), Some("multipart/form-data"), None] {
        let (status, body) = env
            .raw(
                Some(&env.ada),
                Method::POST,
                &format!("{COURSES}/upload"),
                t,
                notes_zip("1.0.0"),
            )
            .await;
        assert_eq!(status, StatusCode::UNSUPPORTED_MEDIA_TYPE, "{t:?}: {body}");
    }
    assert!(env.store.courses().unwrap().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn upload_reports_progress_and_dry_run_installs_nothing() {
    let env = Env::new();
    let (status, body) = env
        .upload(&env.fay, notes_zip("1.0.0"), "?dry_run=true")
        .await;
    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    let job = body["job"].as_str().unwrap();
    env.server().jobs.wait(job).await.unwrap();
    let (status, v) = env
        .send(
            &env.fay,
            Method::GET,
            &format!("/api/manage/jobs/{job}"),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(v["state"], "done", "{v}");
    assert_eq!(v["progress"], "checked 2 of 2 lessons", "{v}");
    assert_eq!(v["report"]["courses"][0]["outcome"], "installed");
    assert_eq!(v["report"]["courses"][0]["dry_run"], true);
    assert!(env.store.courses().unwrap().is_empty());
    let (status, _) = env
        .send(&env.fay, Method::GET, "/api/manage/jobs/nope", None)
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    // Not a zip: 422 with what's wrong. A visibility rule isn't built yet.
    let (status, body) = env.upload(&env.fay, b"hello".to_vec(), "").await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert!(body["diagnostics"]
        .as_array()
        .is_some_and(|d| !d.is_empty()));
    let (status, _) = env
        .upload(&env.fay, notes_zip("1.0.0"), "?visibility=hidden")
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

// ------------------------------------------------------- swaps and events

#[tokio::test(flavor = "multi_thread")]
async fn activate_and_remove_refused_while_event_live() {
    for state in ["lobby", "running", "paused", "revealed"] {
        let env = Env::new();
        let mel = env.user("mel", &[UserRole::Learner]);
        env.import_one(&env.ada, "1.0.0").await;
        assert_eq!(
            env.import_one(&env.ada, "1.1.0").await.0,
            Outcome::Installed
        );
        let (event, _) = env.event("Friday quiz", &[&mel]).await;
        env.reach(&event, state).await;

        let (status, body) = env.activate(&env.ada, "notes", "1.0.0").await;
        assert_eq!(status, StatusCode::CONFLICT, "{state}: {body}");
        assert_eq!(
            error_of(&body),
            "In use by the live event Friday quiz; try again after it closes",
            "{state}"
        );
        let (status, body) = env.remove(&env.ada, "notes").await;
        assert_eq!(status, StatusCode::CONFLICT, "{state}: {body}");
        assert!(error_of(&body).contains("Friday quiz"), "{state}: {body}");
        // An upload's update waits, naming the event.
        let (outcome, diags) = env.import_one(&env.ada, "1.2.0").await;
        assert_eq!(outcome, Outcome::WaitingForEvent, "{state}: {diags:?}");
        assert!(diags[0].contains("Friday quiz"), "{diags:?}");
        assert!(env.store.has_version("notes", "1.2.0").unwrap());
        assert_eq!(env.active().as_deref(), Some("1.1.0"), "{state}");
        assert_eq!(env.loaded("notes").as_deref(), Some("1.1.0"), "{state}");
        assert_eq!(env.event_row(&event).module_version, "1.1.0");

        // Allowed once it closes.
        let (status, body) = env.go(&event, "closed").await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let (status, body) = env.activate(&env.ada, "notes", "1.2.0").await;
        assert_eq!(status, StatusCode::OK, "{state}: {body}");
        assert_eq!(env.loaded("notes").as_deref(), Some("1.2.0"));
        let (status, body) = env.remove(&env.ada, "notes").await;
        assert_eq!(status, StatusCode::OK, "{state}: {body}");
        assert_eq!(env.loaded("notes"), None);
    }
}

/// Plan 2d.1 x 2e: a test event is a live event like any other, so a
/// course change waits for it, as it waits for a real one.
#[tokio::test(flavor = "multi_thread")]
async fn a_live_test_event_holds_a_course_change_too() {
    for state in ["lobby", "running", "paused", "revealed"] {
        let env = Env::new();
        let mel = env.user("mel", &[UserRole::Learner]);
        env.import_one(&env.ada, "1.0.0").await;
        env.import_one(&env.ada, "1.1.0").await;
        let (event, _) = env.test_event("Rehearsal", &[&mel]).await;
        assert!(env.event_row(&event).settings.test);
        env.reach(&event, state).await;

        let (status, body) = env.activate(&env.ada, "notes", "1.0.0").await;
        assert_eq!(status, StatusCode::CONFLICT, "{state}: {body}");
        assert_eq!(
            error_of(&body),
            "In use by the live event Rehearsal; try again after it closes",
            "{state}"
        );
        let (status, body) = env.remove(&env.ada, "notes").await;
        assert_eq!(status, StatusCode::CONFLICT, "{state}: {body}");
        let (outcome, diags) = env.import_one(&env.ada, "1.2.0").await;
        assert_eq!(outcome, Outcome::WaitingForEvent, "{state}: {diags:?}");
        assert!(diags[0].contains("Rehearsal"), "{diags:?}");
        assert_eq!(env.loaded("notes").as_deref(), Some("1.1.0"), "{state}");

        let (status, body) = env.go(&event, "closed").await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let (status, body) = env.activate(&env.ada, "notes", "1.2.0").await;
        assert_eq!(status, StatusCode::OK, "{state}: {body}");
    }
}

/// Plan 2d.1 x 2e: a deleted test event is gone for a course change too.
/// Its final board went with it, so a swap that still listed it would try
/// to keep a board for an event nothing can open, and refuse every change
/// to the course from then on.
#[tokio::test(flavor = "multi_thread")]
async fn a_deleted_test_event_never_holds_a_course_change() {
    let env = Env::new();
    let mel = env.user("mel", &[UserRole::Learner]);
    env.import_one(&env.ada, "1.0.0").await;
    // Closed after play (its board kept at the close, then deleted with
    // it), and deleted in draft (closed by the delete).
    let (played, _) = env.test_event("Played rehearsal", &[&mel]).await;
    env.reach(&played, "running").await;
    let (status, body) = env.go(&played, "closed").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (draft, _) = env.test_event("Draft rehearsal", &[]).await;
    for id in [&played, &draft] {
        let (status, body) = env
            .send(
                &env.fay,
                Method::DELETE,
                &format!("/api/facilitator/events/{id}"),
                None,
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }
    let (_, list) = env.send(&env.fay, Method::GET, COURSES, None).await;
    let row = list["courses"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == "notes")
        .unwrap()
        .clone();
    assert_eq!(row["drafts_following"], json!([]), "{row}");
    assert_eq!(row["live_events"], json!([]), "{row}");

    let (outcome, diags) = env.import_one(&env.ada, "1.1.0").await;
    assert_eq!(outcome, Outcome::Installed, "{diags:?}");
    let (status, body) = env.activate(&env.ada, "notes", "1.0.0").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["boards_kept"], json!([]), "{body}");
    assert_eq!(body["drafts_following"], json!([]), "{body}");
    let (status, body) = env.remove(&env.ada, "notes").await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

/// Plan 2d.1 x 2e: deleting a test event that closed by itself (no board
/// kept) while a course change keeps that board. The delete reads the
/// library gate, so the change sees the event either whole or gone, and
/// both always succeed.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_test_event_delete_cannot_race_a_course_change() {
    let env = Arc::new(Env::new());
    let mel = env.user("mel", &[UserRole::Learner]);
    env.import_one(&env.ada, "1.0.0").await;
    env.import_one(&env.ada, "1.1.0").await;
    for round in 0..42 {
        let (event, _) = env.test_event(&format!("Rehearsal {round}"), &[&mel]).await;
        env.reach(&event, "running").await;
        env.clock.advance(Duration::from_secs(2 * 86_400));
        assert!(env.server().events.final_board(&event).unwrap().is_none());
        let target = if env.loaded("notes").as_deref() == Some("1.1.0") {
            "1.0.0"
        } else {
            "1.1.0"
        };
        let offset = (round % 21) as i64 - 10;
        let (swap_delay, delete_delay) = if offset < 0 {
            (STEP * (-offset) as u32, Duration::ZERO)
        } else {
            (Duration::ZERO, STEP * offset as u32)
        };
        let barrier = Arc::new(std::sync::Barrier::new(2));
        let (e1, b1) = (env.clone(), barrier.clone());
        let swap = tokio::spawn(async move {
            b1.wait();
            spin(swap_delay);
            e1.activate(&e1.ada, "notes", target).await
        });
        let (e2, b2, ev) = (env.clone(), barrier.clone(), event.clone());
        let delete = tokio::spawn(async move {
            b2.wait();
            spin(delete_delay);
            e2.send(
                &e2.fay,
                Method::DELETE,
                &format!("/api/facilitator/events/{ev}"),
                None,
            )
            .await
        });
        let (swap, delete) = (swap.await.unwrap(), delete.await.unwrap());
        assert_eq!(delete.0, StatusCode::OK, "round {round}: {}", delete.1);
        assert_eq!(swap.0, StatusCode::OK, "round {round}: {}", swap.1);
        assert_eq!(env.loaded("notes").as_deref(), Some(target));
    }
}

/// E1: a swap and an event's lobby opening released together, many
/// times. The event never opens on a version other than the loaded one:
/// either it opens first and the swap is refused, or the swap lands first
/// and the event opens on the new version.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn swap_cannot_race_an_event_opening() {
    let env = Arc::new(Env::new());
    env.import_one(&env.ada, "1.0.0").await;
    env.import_one(&env.ada, "1.1.0").await;
    // One uncontested swap there and back, to size the offsets: a swap
    // takes about 3 ms on Linux but over 100 ms on a Windows runner, where
    // fixed 400 us steps left every opening ahead of every swap (ci-measure-4:
    // opened first 84, swapped first 0). The steps span about one and a
    // quarter swaps either way, never finer than STEP.
    let now = env.loaded("notes").unwrap();
    let other = if now == "1.1.0" { "1.0.0" } else { "1.1.0" };
    let started = std::time::Instant::now();
    for target in [other, now.as_str()] {
        let (status, body) = env.activate(&env.ada, "notes", target).await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }
    let step = STEP.max(started.elapsed() / 16);
    let (mut opened_first, mut swapped_first) = (0, 0);
    let mut longest = Duration::ZERO;
    for round in 0..84 {
        let (event, _) = env.event(&format!("Round {round}"), &[]).await;
        let target = if env.loaded("notes").as_deref() == Some("1.1.0") {
            "1.0.0"
        } else {
            "1.1.0"
        };
        // Each round starts one side a little later than the other, from
        // the swap well ahead to the opening well ahead, so the opening's
        // snapshot and write land at every point of the swap.
        let offset = (round % 21) as i64 - 10;
        let (swap_delay, open_delay) = if offset < 0 {
            (step * (-offset) as u32, Duration::ZERO)
        } else {
            (Duration::ZERO, step * offset as u32)
        };
        let barrier = Arc::new(std::sync::Barrier::new(2));
        let (e1, b1) = (env.clone(), barrier.clone());
        let swap = tokio::spawn(async move {
            b1.wait();
            spin(swap_delay);
            let t = std::time::Instant::now();
            let r = e1.activate(&e1.ada, "notes", target).await;
            (r, t.elapsed())
        });
        let (e2, b2, ev) = (env.clone(), barrier.clone(), event.clone());
        let open = tokio::spawn(async move {
            b2.wait();
            spin(open_delay);
            e2.go(&ev, "lobby").await
        });
        let ((swap, took), open) = (swap.await.unwrap(), open.await.unwrap());
        longest = longest.max(took);
        let row = env.event_row(&event);
        let loaded = env.loaded("notes").unwrap();
        assert_eq!(open.0, StatusCode::OK, "round {round}: {}", open.1);
        assert_eq!(
            row.module_version, loaded,
            "round {round}: the event opened on {} while {loaded} is loaded (swap {:?})",
            row.module_version, swap
        );
        match swap.0 {
            StatusCode::OK => {
                swapped_first += 1;
                assert_eq!(loaded, target);
            }
            StatusCode::CONFLICT => {
                opened_first += 1;
                assert!(
                    error_of(&swap.1).contains(&format!("Round {round}")),
                    "{:?}",
                    swap
                );
            }
            other => panic!("round {round}: swap gave {other} {}", swap.1),
        }
        let (status, body) = env.go(&event, "closed").await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }
    println!(
        "opened first {opened_first}, swapped first {swapped_first}, longest swap {longest:?}, step {step:?}"
    );
    assert!(
        opened_first > 0 && swapped_first > 0,
        "both orders were tried"
    );
}

/// The smallest offset between the two sides of a round in
/// [`swap_cannot_race_an_event_opening`], which scales it to the machine.
const STEP: Duration = Duration::from_micros(400);

/// Busy-waits `d` (finer than a timer), holding the worker thread.
fn spin(d: Duration) {
    let until = std::time::Instant::now() + d;
    while std::time::Instant::now() < until {
        std::hint::spin_loop();
    }
}

/// E2: an event closed by itself (no board read since) keeps the board of
/// the version it played when an update lands.
#[tokio::test(flavor = "multi_thread")]
async fn swap_keeps_unkept_final_boards_first() {
    let env = Env::new();
    let mel = env.user("mel", &[UserRole::Learner]);
    env.import_one(&env.ada, "1.0.0").await;
    let (event, _) = env.event("Friday quiz", &[&mel]).await;
    env.reach(&event, "running").await;
    let (status, body) = env
        .send(
            &mel,
            Method::POST,
            "/api/lessons/notes/colour/check",
            Some(json!({ "answer": "blue" })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["passed"], true, "{body}");
    // A day and more without a change: it closes itself, keeping nothing.
    env.clock.advance(Duration::from_secs(2 * 86_400));
    assert_eq!(
        env.event_row(&event).state,
        trainer::eventmode::EventState::Closed
    );
    assert!(env.server().events.final_board(&event).unwrap().is_none());

    // The update: the board is kept first, as the version it played.
    let (outcome, diags) = env.import_one(&env.ada, "1.1.0").await;
    assert_eq!(outcome, Outcome::Installed, "{diags:?}");
    assert_eq!(env.loaded("notes").as_deref(), Some("1.1.0"));
    let kept = env.server().events.final_board(&event).unwrap().unwrap();
    let (status, board) = env
        .send(
            &env.fay,
            Method::GET,
            &format!("/api/facilitator/events/{event}/leaderboard"),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{board}");
    assert_eq!(board["rows"], json!(kept.rows));
    let total = board["rows"][0]["total"].as_i64().unwrap();
    assert!(total > 0, "the table's answer scored: {board}");

    // And through the activate route: a roll back keeps the boards of the
    // version loaded now (none here, as this event played 1.0.0).
    let (status, body) = env.activate(&env.ada, "notes", "1.0.0").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["boards_kept"], json!([]));
}

#[tokio::test(flavor = "multi_thread")]
async fn draft_events_follow_and_are_named() {
    let env = Env::new();
    env.import_one(&env.ada, "1.0.0").await;
    env.import_one(&env.ada, "1.1.0").await;
    let (event, _) = env.event("Friday quiz", &[]).await;
    assert_eq!(env.event_row(&event).module_version, "1.1.0");
    // The list names the drafts an update would carry along.
    let (_, list) = env.send(&env.fay, Method::GET, COURSES, None).await;
    let row = list["courses"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == "notes")
        .unwrap()
        .clone();
    assert_eq!(row["drafts_following"][0]["title"], "Friday quiz", "{row}");
    assert_eq!(row["live_events"], json!([]));

    let (status, body) = env.activate(&env.fay, "notes", "1.0.0").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["from"], "1.1.0");
    assert_eq!(body["to"], "1.0.0");
    assert_eq!(
        body["drafts_following"],
        json!([{"id": event, "title": "Friday quiz"}])
    );
    // The draft follows on its next read.
    let (status, detail) = env
        .send(
            &env.fay,
            Method::GET,
            &format!("/api/facilitator/events/{event}"),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{detail}");
    assert_eq!(detail["module_version"], "1.0.0", "{detail}");
    // And opens on it.
    let (status, body) = env.go(&event, "lobby").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(env.event_row(&event).module_version, "1.0.0");
}

#[tokio::test(flavor = "multi_thread")]
async fn removed_course_unloads_and_reimport_restores_it() {
    let env = Env::new();
    env.import_one(&env.ada, "1.0.0").await;
    let (status, body) = env.remove(&env.ada, "notes").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["to"], Value::Null);
    assert_eq!(env.loaded("notes"), None);
    // Versions stay; a roll back on a removed course is refused.
    assert!(env.store.has_version("notes", "1.0.0").unwrap());
    let (status, body) = env.activate(&env.ada, "notes", "1.0.0").await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    let (status, _) = env.remove(&env.ada, "notes").await;
    assert_eq!(status, StatusCode::CONFLICT);
    // The same upload again restores it.
    let (outcome, diags) = env.import_one(&env.ada, "1.0.0").await;
    assert_eq!(outcome, Outcome::Installed, "{diags:?}");
    assert_eq!(env.loaded("notes").as_deref(), Some("1.0.0"));
    // So does a newer one, after another removal.
    env.remove(&env.ada, "notes").await;
    let (outcome, diags) = env.import_one(&env.ada, "1.1.0").await;
    assert_eq!(outcome, Outcome::Installed, "{diags:?}");
    assert_eq!(env.loaded("notes").as_deref(), Some("1.1.0"));
}

// ------------------------------------------------------------------ audit

/// The `cm_log` action each mutating course route is audited as.
fn audited_action(method: &Method, path: &str) -> &'static str {
    match (method.as_str(), path) {
        ("POST", "/api/manage/courses/upload") => "upload",
        ("POST", "/api/manage/courses/{id}/activate") => "activate",
        ("DELETE", "/api/manage/courses/{id}") => "remove",
        ("POST", "/api/manage/sources") => "source_add",
        ("DELETE", "/api/manage/sources/{src}") => "source_remove",
        ("PUT", "/api/manage/sources/{src}/secret") => "secret_set",
        ("DELETE", "/api/manage/sources/{src}/secret") => "secret_clear",
        ("POST", "/api/manage/sources/{src}/import") => "source_import",
        ("PUT", "/api/manage/courses/{id}/visibility") => "visibility",
        ("POST", "/api/manage/updates/check") => "update_check",
        ("POST", "/api/manage/updates/apply") => "update_apply",
        ("POST", "/api/manage/assignments") => "assign",
        ("PATCH", "/api/manage/assignments/{a}") => "assign_change",
        ("DELETE", "/api/manage/assignments/{a}") => "unassign",
        ("POST", "/api/manage/groups") => "group_create",
        ("PATCH", "/api/manage/groups/{g}") => "group_change",
        ("DELETE", "/api/manage/groups/{g}") => "group_remove",
        ("POST", "/api/manage/insights/refresh") => "insights_refresh",
        ("POST", "/api/manage/courses/offline-saved/{id}/{version}/purge") => "offline_purge",
        _ => panic!("say how {method} {path} is audited"),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn every_course_mutation_logged() {
    for (method, path) in COURSE_ROUTES.iter().filter(|(m, _)| m != Method::GET) {
        let action = audited_action(method, path);
        let env = Env::new();
        env.import_one(&env.ada, "1.0.0").await;
        env.import_one(&env.ada, "1.1.0").await;
        // A source route acts on a source ada added, whose (fake)
        // repository holds `greet`.
        let about_source = path.starts_with("/api/manage/sources");
        let src = if about_source {
            let sha = github_stub::sha('a');
            env.gh.add(github_stub::FakeRepo {
                owner: "alexdavisau".into(),
                repo: "trainersaurus".into(),
                token: None,
                sha: sha.clone(),
                zip: github_stub::zipball(
                    "alexdavisau",
                    "trainersaurus",
                    &sha,
                    &[("greet", &course("greet"))],
                    &[],
                ),
            });
            env.store
                .add_source(
                    "alexdavisau",
                    "trainersaurus",
                    None,
                    None,
                    Some(&env.ada.id),
                )
                .unwrap()
                .id
        } else {
            String::new()
        };
        // An assignment route acts on a live assignment of `notes` (Task 8),
        // and assigns it to someone without one.
        let (assignment, unassigned) = if path.starts_with("/api/manage/assignments") {
            let lee = env.user("lee", &[UserRole::Learner]);
            let kim = env.user("kim", &[UserRole::Learner]);
            let a = env
                .store
                .assign(
                    "notes",
                    None,
                    &[trainer::courses::targets::Target::User(lee.id)],
                    None,
                    Some(&env.ada.id),
                )
                .unwrap()
                .remove(0)
                .id;
            (a, kim.id)
        } else {
            (String::new(), String::new())
        };
        // A group route acts on a group nothing names (Task 8 Step 6).
        let about_group = path.starts_with("/api/manage/groups");
        let group = if about_group {
            env.store
                .create_group("Readers", Some(&env.ada.id))
                .unwrap()
                .id
        } else {
            String::new()
        };
        // A purge acts on answers a phone sent for a version not here
        // (Phase 17).
        if action == "offline_purge" {
            let saved = trainer::offline::saved::SavedAnswer {
                change_id: "c1".into(),
                user_id: env.ada.id.clone(),
                module_id: "notes".into(),
                module_version: "0.9.0".into(),
                lesson_key: "colour".into(),
                revision: 1,
                given: json!("blue"),
                phone_passed: true,
                at: 1_800_000_000,
                received_at: 1_800_000_000,
            };
            env.server().offline_saved.save(&saved, None).unwrap();
        }
        let rows_before = env.rows().len();
        let lines_before = env.lines().len();
        let uri = path
            .replace("{version}", "0.9.0")
            .replace("{g}", &group)
            .replace("{id}", "notes")
            .replace("{src}", &src)
            .replace("{a}", &assignment);
        let (status, body) = match action {
            "upload" => env.upload(&env.fay, notes_zip("1.2.0"), "").await,
            "activate" => env.activate(&env.fay, "notes", "1.0.0").await,
            "source_add" => {
                let repo = json!({"repo": "alexdavisau/trainersaurus-private"});
                env.send(&env.fay, Method::POST, &uri, Some(repo)).await
            }
            "secret_set" => {
                env.raw(
                    Some(&env.fay),
                    Method::PUT,
                    &uri,
                    Some("text/plain"),
                    b"github_pat_audited".to_vec(),
                )
                .await
            }
            "visibility" => {
                let rule = json!({"mode": "only", "targets": []});
                env.send(&env.fay, method.clone(), &uri, Some(rule)).await
            }
            "update_apply" => {
                let body = json!({"courses": [{"course": "notes", "version": "1.1.0"}]});
                env.send(&env.fay, method.clone(), &uri, Some(body)).await
            }
            "assign" => {
                let body = json!({"course": "notes", "targets": [{"user": unassigned}]});
                env.send(&env.fay, Method::POST, &uri, Some(body)).await
            }
            "group_create" | "group_change" => {
                let body = json!({"name": "Writers"});
                env.send(&env.fay, method.clone(), &uri, Some(body)).await
            }
            "assign_change" => {
                let body = json!({"due_on": "2026-12-01"});
                env.send(&env.fay, Method::PATCH, &uri, Some(body)).await
            }
            _ => env.send(&env.fay, method.clone(), &uri, None).await,
        };
        assert!(status.is_success(), "{method} {path}: {status} {body}");
        if let Some(job) = body["job"].as_str() {
            env.server().jobs.wait(job).await.unwrap();
        }
        let new_rows: Vec<_> = env.rows().split_off(rows_before);
        let audited: Vec<_> = new_rows.iter().filter(|r| r.0 == action).collect();
        assert_eq!(audited.len(), 1, "{method} {path}: {new_rows:#?}");
        let (_, course, actor, outcome, data) = audited[0];
        assert_eq!(
            actor.as_deref(),
            Some(env.fay.id.as_str()),
            "{method} {path}"
        );
        if about_source {
            // About the source: its id (a new one for an add), and the
            // course only when an import names exactly one.
            let ids = env.source_ids(rows_before, action);
            assert_eq!(ids.len(), 1, "{method} {path}: {ids:?}");
            match action {
                "source_add" => assert!(ids[0].as_ref().is_some_and(|i| i != &src)),
                _ => assert_eq!(ids[0].as_deref(), Some(src.as_str()), "{method} {path}"),
            }
            let expected = (action == "source_import").then_some("greet");
            assert_eq!(course.as_deref(), expected, "{method} {path}");
        } else if action == "update_check" || action == "insights_refresh" {
            // About every source, or every course, not one course.
            assert_eq!(course.as_deref(), None, "{method} {path}");
        } else if about_group {
            // About a group, not a course: its id in the data.
            assert_eq!(course.as_deref(), None, "{method} {path}");
            assert!(data["group"].is_string(), "{method} {path}: {data}");
        } else {
            assert_eq!(course.as_deref(), Some("notes"), "{method} {path}");
        }
        assert!(["ok", "started"].contains(&outcome.as_str()), "{outcome}");
        if action == "upload" {
            assert_eq!(data["courses"], json!(["notes@1.2.0"]));
        }
        let lines: Vec<String> = env.lines().split_off(lines_before);
        let mine: Vec<&String> = lines
            .iter()
            .filter(|l| l.starts_with(&format!("courses: action {action} ")))
            .collect();
        assert_eq!(mine.len(), 1, "{method} {path}: {lines:#?}");
        let target = if about_source {
            "alexdavisau/"
        } else if action == "update_check" {
            "updates"
        } else if action == "insights_refresh" {
            "insights"
        } else if about_group && action == "group_remove" {
            "Readers"
        } else if about_group {
            "Writers"
        } else {
            "notes"
        };
        assert!(
            mine[0].contains(target) && mine[0].contains(&format!("actor {}", env.fay.id)),
            "{}",
            mine[0]
        );
    }

    // A refusal is audited too: one row, one line.
    let env = Env::with_scope(FacilitatorScope::Own);
    env.import_one(&env.ada, "1.0.0").await;
    let before = env.rows().len();
    let (status, _) = env.remove(&env.fay, "notes").await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let rows: Vec<_> = env.rows().split_off(before);
    assert_eq!(rows.len(), 1, "{rows:#?}");
    assert_eq!(
        (rows[0].0.as_str(), rows[0].3.as_str()),
        ("remove", "forbidden")
    );
    assert!(env.lines().iter().any(|l| l
        == &format!(
            "courses: action remove target \"notes\" actor {} outcome forbidden",
            env.fay.id
        )));
}

/// Task 2 re-review N2: a `cm_log` row this version can't read makes the
/// course page a clear 500, never a panic.
#[tokio::test(flavor = "multi_thread")]
async fn unreadable_log_row_is_a_clear_500() {
    let env = Env::new();
    env.import_one(&env.ada, "1.0.0").await;
    let (status, detail) = env
        .send(&env.fay, Method::GET, &format!("{COURSES}/notes"), None)
        .await;
    assert_eq!(status, StatusCode::OK, "{detail}");
    assert_eq!(detail["versions"][0]["version"], "1.0.0");
    assert!(detail["log"].as_array().is_some_and(|l| !l.is_empty()));
    let conn = rusqlite::Connection::open(env.data.join("progress.db")).unwrap();
    conn.execute(
        "INSERT INTO cm_log (at, actor_user_id, action, course_id, source_id, outcome, data_json) \
         VALUES (0, NULL, 'future', 'notes', NULL, 'ok', 'not json')",
        [],
    )
    .unwrap();
    let (status, body) = env
        .send(&env.fay, Method::GET, &format!("{COURSES}/notes"), None)
        .await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        error_of(&body),
        "The course log has a row this version can't read"
    );
}

// ------------------------------------------------- Task 4 review N1–N3

/// N1 (E2): a closed event's final board that can't be kept refuses the
/// change, naming the event: nothing is activated or reloaded, the
/// refusal is a row, and an upload's update waits as `ready`, saying why.
#[tokio::test(flavor = "multi_thread")]
async fn a_board_that_cant_be_kept_refuses_the_change() {
    let env = Env::new();
    let mel = env.user("mel", &[UserRole::Learner]);
    env.import_one(&env.ada, "1.0.0").await;
    let (event, _) = env.event("Friday quiz", &[&mel]).await;
    env.reach(&event, "running").await;
    let (status, body) = env
        .send(
            &mel,
            Method::POST,
            "/api/lessons/notes/colour/check",
            Some(json!({ "answer": "blue" })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    env.clock.advance(Duration::from_secs(2 * 86_400));
    assert_eq!(
        env.event_row(&event).state,
        trainer::eventmode::EventState::Closed
    );
    // The seam: the event can no longer be read, so its board can't be kept.
    let conn = rusqlite::Connection::open(env.data.join("progress.db")).unwrap();
    conn.execute(
        "UPDATE em_events SET settings_json = 'not json' WHERE id = ?1",
        [&event],
    )
    .unwrap();
    let why = trainer::courses::swap::board_not_kept("Friday quiz");

    let (outcome, diags) = env.import_one(&env.ada, "1.1.0").await;
    assert_eq!(outcome, Outcome::Ready, "{diags:?}");
    assert!(diags.iter().any(|d| d.contains(&why)), "{diags:?}");
    assert_eq!(env.active().as_deref(), Some("1.0.0"));
    assert_eq!(env.loaded("notes").as_deref(), Some("1.0.0"));

    let before = env.rows().len();
    let (status, body) = env.activate(&env.ada, "notes", "1.1.0").await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(error_of(&body), why, "{body}");
    assert_eq!(env.active().as_deref(), Some("1.0.0"));
    assert_eq!(env.loaded("notes").as_deref(), Some("1.0.0"));
    let rows: Vec<_> = env.rows().split_off(before);
    assert_eq!(rows.len(), 1, "{rows:#?}");
    let (action, course, actor, outcome, data) = &rows[0];
    assert_eq!(
        (
            action.as_str(),
            course.as_deref(),
            actor.as_deref(),
            outcome.as_str()
        ),
        (
            "activate",
            Some("notes"),
            Some(env.ada.id.as_str()),
            "refused"
        )
    );
    assert_eq!(data["reason"], json!(why), "{data}");
}

/// One door refusal: the audited action, the request (method, path,
/// content type, body) and the status it gets.
type DoorCase<'a> = (
    &'a str,
    Method,
    String,
    Option<&'a str>,
    Vec<u8>,
    StatusCode,
);

/// N2: the upload and activate requests refused at the door (the query,
/// the type, the size, the visibility, the body) leave one row and one
/// line each, with the actor and the outcome, and never the body.
#[tokio::test(flavor = "multi_thread")]
async fn door_refusals_are_audited() {
    let env = Env::new();
    env.import_one(&env.ada, "1.0.0").await;
    let big = vec![b'x'; trainer::courses::package::MAX_PACKAGE_BYTES + 1];
    let upload = format!("{COURSES}/upload");
    let activate = format!("{COURSES}/notes/activate");
    let cases: Vec<DoorCase<'_>> = vec![
        (
            "upload",
            Method::POST,
            format!("{upload}?colour=red"),
            Some("application/zip"),
            notes_zip("1.1.0"),
            StatusCode::BAD_REQUEST,
        ),
        (
            "upload",
            Method::POST,
            upload.clone(),
            Some("text/plain"),
            notes_zip("1.1.0"),
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
        ),
        (
            "upload",
            Method::POST,
            format!("{upload}?dry_run=maybe"),
            Some("application/zip"),
            notes_zip("1.1.0"),
            StatusCode::BAD_REQUEST,
        ),
        (
            "upload",
            Method::POST,
            format!("{upload}?visibility=hidden"),
            Some("application/zip"),
            notes_zip("1.1.0"),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            "upload",
            Method::POST,
            upload.clone(),
            Some("application/zip"),
            big,
            StatusCode::PAYLOAD_TOO_LARGE,
        ),
        (
            "activate",
            Method::POST,
            activate.clone(),
            Some("application/json"),
            b"{\"version\": ".to_vec(),
            StatusCode::BAD_REQUEST,
        ),
        (
            "activate",
            Method::POST,
            activate.clone(),
            Some("application/json"),
            br#"{"version": "1.0.0", "secret": "s3cr3t"}"#.to_vec(),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            "activate",
            Method::POST,
            activate.clone(),
            Some("text/plain"),
            b"1.0.0".to_vec(),
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
        ),
    ];
    for (action, method, path, ty, body, want) in cases {
        let rows_before = env.rows().len();
        let lines_before = env.lines().len();
        let (status, answer) = env.raw(Some(&env.fay), method, &path, ty, body).await;
        assert_eq!(status, want, "{path}: {answer}");
        let rows: Vec<_> = env.rows().split_off(rows_before);
        assert_eq!(rows.len(), 1, "{path}: {rows:#?}");
        let (a, course, actor, outcome, data) = &rows[0];
        assert_eq!(a, action, "{path}");
        assert_eq!(actor.as_deref(), Some(env.fay.id.as_str()), "{path}");
        assert_eq!(outcome, "refused", "{path}");
        assert_eq!(data["status"], json!(want.as_u16()), "{path}: {data}");
        assert_eq!(data["reason"], answer["error"], "{path}: {data}");
        if action == "activate" {
            assert_eq!(course.as_deref(), Some("notes"));
        }
        assert!(!data.to_string().contains("s3cr3t"), "{data}");
        let lines: Vec<String> = env.lines().split_off(lines_before);
        let mine: Vec<&String> = lines
            .iter()
            .filter(|l| l.starts_with(&format!("courses: action {action} ")))
            .collect();
        assert_eq!(mine.len(), 1, "{path}: {lines:#?}");
        assert!(
            mine[0].ends_with(&format!("actor {} outcome refused", env.fay.id)),
            "{}",
            mine[0]
        );
        assert!(!mine[0].contains("s3cr3t"), "{}", mine[0]);
    }
}

/// N3: after an image upgrade bundles an id already imported, the
/// imported course (not loaded: bundled ids win) can still be removed,
/// and the bundled one keeps serving. Changing it otherwise stays 409.
#[tokio::test(flavor = "multi_thread")]
async fn a_course_shadowed_by_a_bundled_id_can_be_removed() {
    let env = Env::with_own_bundled();
    env.import_one(&env.ada, "1.0.0").await;
    env.import_one(&env.ada, "1.1.0").await;
    assert_eq!(env.loaded("notes").as_deref(), Some("1.1.0"));
    // The new image ships its own `notes`.
    let bundled = env._tmp.path().join("bundled/notes");
    write_tree(&bundled, &versioned(course("notes"), "7.0.0"));
    env.state.modules.reload();
    assert_eq!(env.loaded("notes").as_deref(), Some("7.0.0"));

    let (status, body) = env.activate(&env.ada, "notes", "1.0.0").await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert!(error_of(&body).contains("--modules folder"), "{body}");

    let before = env.rows().len();
    let (status, body) = env.remove(&env.ada, "notes").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let row = env.store.course("notes").unwrap().unwrap();
    assert_eq!(row.state, trainer::courses::CourseState::Removed);
    assert_eq!(env.loaded("notes").as_deref(), Some("7.0.0"));
    let rows: Vec<_> = env.rows().split_off(before);
    assert!(
        rows.iter()
            .any(|r| r.0 == "remove" && r.2.as_deref() == Some(env.ada.id.as_str())),
        "{rows:#?}"
    );
    // Removed once; a second removal is refused as for any course.
    let (status, _) = env.remove(&env.ada, "notes").await;
    assert_eq!(status, StatusCode::CONFLICT);
}
