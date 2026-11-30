//! A server for the phone's answers upload (Phase 17 Task 5): imported
//! courses only, as deployed, so a course can be removed and imported
//! again. Course `larch` has an `answer` lesson (`colour`, whose expected
//! answer is the version's colour) and an `answers` lesson (`boxes`: `one`,
//! `two`).
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;
use trainer::accounts::{SystemClock, User, UserRole};
use trainer::courses::policy::FacilitatorScope;
use trainer::courses::vet::JobState;
use trainer::courses::CourseStore;
use trainer::progress::{Event, EventKind};
use trainer::server::{ServerConfig, ServerHooks};
use trainer::web::auth::SESSION_COOKIE;
use trainer::web::{app, AppState, LibrarySource, SharedModules};

use super::zips::*;

const HOST: &str = "192.0.2.22:8747";
const ORIGIN: &str = "http://192.0.2.22:8747";

/// `larch` at `version`, whose `colour` lesson expects `colour`.
pub fn larch(version: &str, colour: &str) -> Files {
    let colour_lesson = format!(
        "+++\nkey = \"colour\"\nwork_area = \"answer\"\n\n[check]\ntype = \"answer\"\n\
         expected = \"{colour}\"\n+++\n# A colour\n\n## Concept\n\nA colour.\n\n## Example\n\n\
         Grass is green.\n\n## Try it\n\nType it.\n\n## Check\n\nYour answer must equal `{colour}`.\n"
    );
    let boxes_lesson = "+++\nkey = \"boxes\"\nwork_area = \"answer\"\nproject = true\n\n[check]\n\
         type = \"answers\"\n\n[[check.items]]\nlabel = \"First\"\nexpected = \"one\"\n\n\
         [[check.items]]\nlabel = \"Second\"\nexpected = \"two\"\n+++\n# Boxes\n\n## Concept\n\n\
         Two words.\n\n## Example\n\nOne, two.\n\n## Try it\n\nType them.\n\n## Check\n\n\
         The boxes must say `one` and `two`.\n";
    let files = versioned(course("notes"), version);
    let files = with(
        files,
        "module.toml",
        &format!(
            "id = \"larch\"\nversion = \"{version}\"\ntitle = \"Larch Grove Primer\"\nkind = \"tech\"\nsummary = \"s\"\n"
        ),
    );
    let files = with(files, "01-start/01-colour/lesson.md", &colour_lesson);
    let files = with(
        files,
        "solutions/01-start/01-colour/answer.txt",
        &format!("{colour}\n"),
    );
    let files = with(files, "01-start/02-boxes/lesson.md", boxes_lesson);
    with(
        files,
        "solutions/01-start/02-boxes/answers.toml",
        "answers = [\"one\", \"two\"]\n",
    )
}

pub struct Env {
    tmp: tempfile::TempDir,
    pub data: PathBuf,
    scope: FacilitatorScope,
    pub store: Arc<CourseStore>,
    pub state: AppState,
    pub app: Router,
    pub log: Arc<Mutex<Vec<String>>>,
    /// Facilitator (imports and removes courses) and learner.
    pub fay: User,
    pub lee: User,
    pub kim: User,
    pub ada: User,
    /// A second facilitator.
    pub gus: User,
}

/// A bundled course (`--modules`): `fir` 1.0.0: `redo`, an answer lesson at
/// revision 2, then `say`, an answer lesson, then a `tool` lesson (not one a
/// phone checks).
fn fir(modules: &Path) {
    let ch = modules.join("fir/01-ch/01-say");
    std::fs::create_dir_all(&ch).unwrap();
    std::fs::write(
        modules.join("fir/module.toml"),
        "id = \"fir\"\nversion = \"1.0.0\"\ntitle = \"Fir\"\nkind = \"tech\"\nsummary = \"s\"\n",
    )
    .unwrap();
    std::fs::write(modules.join("fir/01-ch/_chapter.md"), "# Ch\n").unwrap();
    std::fs::write(
        ch.join("lesson.md"),
        "+++\nkey = \"say\"\nwork_area = \"answer\"\nproject = true\n\n[check]\ntype = \"answer\"\nexpected = \"red\"\n+++\n\
         # Say\n\n## Concept\n\nC.\n\n## Example\n\nE.\n\n## Try it\n\nT.\n\n## Check\n\nChecked.\n",
    )
    .unwrap();
    // At revision 2: its question changed since a phone may have seen it.
    let redo = modules.join("fir/01-ch/00-redo");
    std::fs::create_dir_all(&redo).unwrap();
    std::fs::write(
        redo.join("lesson.md"),
        "+++\nkey = \"redo\"\nrevision = 2\nwork_area = \"answer\"\n\n[check]\ntype = \"answer\"\nexpected = \"blue\"\n+++\n\
         # Redo\n\n## Concept\n\nC.\n\n## Example\n\nE.\n\n## Try it\n\nT.\n\n## Check\n\nChecked.\n",
    )
    .unwrap();
    let ver = modules.join("fir/01-ch/02-ver");
    std::fs::create_dir_all(&ver).unwrap();
    std::fs::write(
        ver.join("lesson.md"),
        "+++\nkey = \"ver\"\nwork_area = \"answer\"\n\n[check]\ntype = \"tool\"\nname = \"Python\"\n\
         command = [\"python3\", \"--version\"]\nversion = \"(\\\\d+\\\\.\\\\d+)\"\nmin_version = \"3.8\"\n+++\n\
         # Ver\n\n## Concept\n\nC.\n\n## Example\n\nE.\n\n## Try it\n\nT.\n\n## Check\n\nChecked.\n",
    )
    .unwrap();
}

struct Started {
    store: Arc<CourseStore>,
    state: AppState,
    app: Router,
    log: Arc<Mutex<Vec<String>>>,
}

fn start(tmp: &Path, scope: FacilitatorScope) -> Started {
    let data = tmp.join("data");
    let modules = tmp.join("modules");
    std::fs::create_dir_all(&data).unwrap();
    let modules_dir = modules.is_dir().then_some(modules);
    let store =
        Arc::new(CourseStore::open(&data.join("progress.db"), Arc::new(SystemClock)).unwrap());
    let (shared, errors) = SharedModules::library(LibrarySource::Server {
        modules_dir: modules_dir.clone(),
        data_dir: data.clone(),
        courses: store.clone(),
    });
    assert!(shared.snapshot().load_errors.is_empty(), "{errors:?}");
    let config = ServerConfig {
        bind: "0.0.0.0:8747".parse().unwrap(),
        public_origins: vec![ORIGIN.parse().unwrap()],
        trusted_proxies: Vec::new(),
        cookie_secure: Default::default(),
        data_dir: data,
        modules_dir,
        facilitator_course_scope: scope,
        update_check_hours: trainer::server::DEFAULT_UPDATE_CHECK_HOURS,
        downloads_dir: None,
    };
    let log = Arc::new(Mutex::new(Vec::<String>::new()));
    let sink = log.clone();
    let hooks = ServerHooks {
        clock: Arc::new(SystemClock),
        log: Arc::new(move |line| sink.lock().unwrap().push(line)),
        ..ServerHooks::default()
    };
    let state = AppState::server_with(Arc::new(shared), config, hooks).unwrap();
    let peer: std::net::SocketAddr = "192.168.1.50:50000".parse().unwrap();
    let app = app(state.clone()).layer(MockConnectInfo(peer));
    Started {
        store,
        state,
        app,
        log,
    }
}

impl Env {
    pub fn new() -> Self {
        Self::build(FacilitatorScope::default(), false)
    }

    /// With `--facilitator-course-scope`.
    pub fn with_scope(scope: FacilitatorScope) -> Self {
        Self::build(scope, false)
    }

    /// With a `--modules` folder holding `fir`.
    pub fn with_bundled() -> Self {
        Self::build(FacilitatorScope::default(), true)
    }

    fn build(scope: FacilitatorScope, bundled: bool) -> Self {
        let tmp = tempfile::tempdir().unwrap();
        if bundled {
            fir(&tmp.path().join("modules"));
        }
        let s = start(tmp.path(), scope);
        let server = s.state.server.clone().unwrap();
        let user = |name: &str, roles: &[UserRole]| {
            server
                .accounts
                .create_user(name, name, None, roles)
                .unwrap()
        };
        Env {
            fay: user("fay", &[UserRole::Learner, UserRole::Facilitator]),
            lee: user("lee", &[UserRole::Learner]),
            kim: user("kim", &[UserRole::Learner]),
            ada: user("ada", &[UserRole::Admin]),
            gus: user("gus", &[UserRole::Learner, UserRole::Facilitator]),
            data: tmp.path().join("data"),
            tmp,
            scope,
            store: s.store,
            state: s.state,
            app: s.app,
            log: s.log,
        }
    }

    /// The server started again on the same data, as after a restart.
    pub fn restart(self) -> Self {
        let s = start(self.tmp.path(), self.scope);
        Env {
            store: s.store,
            state: s.state,
            app: s.app,
            log: s.log,
            ..self
        }
    }

    pub fn server(&self) -> &trainer::server::ServerState {
        self.state.server.as_deref().unwrap()
    }

    fn cookie(&self, user: &User) -> String {
        let (secret, _) = self.server().sessions.create(&user.id).unwrap();
        format!("{SESSION_COOKIE}={secret}")
    }

    pub async fn call(
        &self,
        method: Method,
        path: &str,
        user: Option<&User>,
        body: Option<(&str, Vec<u8>)>,
    ) -> (StatusCode, Vec<u8>) {
        let mut req = Request::builder()
            .method(method)
            .uri(path)
            .header("host", HOST)
            .header("origin", ORIGIN);
        if let Some(u) = user {
            req = req.header("cookie", self.cookie(u));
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
        let bytes = res.into_body().collect().await.unwrap().to_bytes().to_vec();
        (status, bytes)
    }

    pub async fn json(
        &self,
        method: Method,
        path: &str,
        user: Option<&User>,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let body = body.map(|b| ("application/json", b.to_string().into_bytes()));
        let (status, bytes) = self.call(method, path, user, body).await;
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    /// Imports `files` as Fay and waits for the job to finish: each
    /// course installed (loaded).
    pub async fn import(&self, files: &Files) {
        for o in self.import_as(&self.fay, files).await {
            assert!(
                matches!(o, trainer::courses::vet::Outcome::Installed),
                "{o:?}"
            );
        }
    }

    /// Imports `files` as `user`: each course's outcome.
    pub async fn import_as(
        &self,
        user: &User,
        files: &Files,
    ) -> Vec<trainer::courses::vet::Outcome> {
        let body = Some(("application/zip", zip_course("larch/", files)));
        let (status, bytes) = self
            .call(Method::POST, "/api/manage/courses/upload", Some(user), body)
            .await;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(status, StatusCode::ACCEPTED, "{v}");
        let job = self
            .server()
            .jobs
            .wait(v["job"].as_str().unwrap())
            .await
            .unwrap();
        assert_eq!(job.state, JobState::Done, "{job:#?}");
        job.report.courses.iter().map(|c| c.outcome).collect()
    }

    /// Removes `larch` as Fay.
    pub async fn remove(&self) {
        let (status, v) = self
            .json(
                Method::DELETE,
                "/api/manage/courses/larch",
                Some(&self.fay),
                None,
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{v}");
    }

    /// The loaded version of `larch`, if any.
    pub fn loaded(&self) -> Option<String> {
        let set = self.state.modules.snapshot();
        set.modules
            .iter()
            .find(|m| m.id == "larch")
            .map(|m| m.version.clone())
    }

    /// `POST /api/offline/answers` as `user`.
    pub async fn upload(&self, user: &User, changes: Value) -> (StatusCode, Value) {
        self.json(
            Method::POST,
            "/api/offline/answers",
            Some(user),
            Some(json!({ "changes": changes })),
        )
        .await
    }

    /// [`upload`](Self::upload), which must be 200: each change's status.
    pub async fn statuses(&self, user: &User, changes: Value) -> Vec<Value> {
        let (status, v) = self.upload(user, changes).await;
        assert_eq!(status, StatusCode::OK, "{v}");
        v["results"].as_array().unwrap().clone()
    }

    pub fn events(&self, user: &User) -> Vec<Event> {
        self.state.store.events_for(&user.id).unwrap()
    }

    pub fn passes(&self, user: &User) -> Vec<Event> {
        self.events(user)
            .into_iter()
            .filter(|e| e.kind == EventKind::Passed)
            .collect()
    }

    pub fn log_has(&self, text: &str) -> bool {
        self.log.lock().unwrap().iter().any(|l| l.contains(text))
    }

    pub fn log_lines(&self, text: &str) -> Vec<String> {
        self.log
            .lock()
            .unwrap()
            .iter()
            .filter(|l| l.contains(text))
            .cloned()
            .collect()
    }

    /// `GET /api/manage/courses/offline-saved` as `user`.
    pub async fn notice(&self, user: &User) -> (StatusCode, Value) {
        self.json(
            Method::GET,
            "/api/manage/courses/offline-saved",
            Some(user),
            None,
        )
        .await
    }

    /// The purge of `larch` `version` as `user`.
    pub async fn purge(&self, user: &User, version: &str) -> (StatusCode, Value) {
        self.json(
            Method::POST,
            &format!("/api/manage/courses/offline-saved/larch/{version}/purge"),
            Some(user),
            None,
        )
        .await
    }
}

/// One change as the phone sends it.
pub fn change(
    id: &str,
    version: &str,
    key: &str,
    given: Value,
    phone_passed: bool,
    at: i64,
) -> Value {
    json!({
        "change_id": id,
        "module_id": "larch",
        "module_version": version,
        "lesson_key": key,
        "revision": 1,
        "given": given,
        "phone_passed": phone_passed,
        "at": at,
    })
}

/// Unix seconds now.
pub fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64
}
