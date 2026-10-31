//! Plan 2e Task 6: the daily course update check, its optional Kuma push,
//! and Update / Update all.
//!
//! No test reaches the network. GitHub is the plain-HTTP fake of
//! `support/github.rs` (E12); Kuma is a stub of the same kind on
//! 127.0.0.1, reached through the push URL, which only `trainer secret
//! set` (or, here, the secret store itself) can set. The scheduler's clock
//! is injected: a sleeper that records each wait and returns only when
//! the test lets it.

#[path = "support/github.rs"]
mod github_stub;
#[path = "support/routes.rs"]
mod routes;
#[path = "support/zips.rs"]
mod zips;

use std::future::Future;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use github_stub::*;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;
use trainer::accounts::{ManualClock, SystemClock, User, UserRole};
use trainer::courses::github::{SourceError, REJECTED};
use trainer::courses::policy::FacilitatorScope;
use trainer::courses::secrets::{Secret, SecretStore};
use trainer::courses::updates::{
    self, Failure, Sleeper, FIRST_CHECK_AFTER, NO_PUSH_LINE, PUSH_SECRET,
};
use trainer::courses::vet::{Job, JobState, Outcome};
use trainer::courses::CourseStore;
use trainer::server::{ServerConfig, ServerHooks};
use trainer::web::auth::SESSION_COOKIE;
use trainer::web::roles::COURSE_ROUTES;
use trainer::web::{app, AppState, LibrarySource, SharedModules};
use zips::*;

const HOST: &str = "192.168.1.22:8747";
const ORIGIN: &str = "http://192.168.1.22:8747";
const SOURCES: &str = "/api/manage/sources";
const UPDATES: &str = "/api/manage/updates";
/// The private repository's token, planted to be looked for.
const TOKEN: &str = "github_pat_PLANTEDTOKEN11AAAA_0123456789abcdefghij";
/// The push token Kuma puts in the path of its push URL: the whole URL
/// is a secret.
const PUSH_TOKEN: &str = "PLANTEDPUSHTOKEN0123abcd";
const OWNER: &str = "alexdavisau";
const PUBLIC: &str = "trainersaurus";
const PRIVATE: &str = "trainersaurus-private";

struct Env {
    _tmp: tempfile::TempDir,
    data: PathBuf,
    state: AppState,
    app: Router,
    log: Arc<Mutex<Vec<String>>>,
    clock: Arc<ManualClock>,
    gh: FakeGithub,
    ada: User,
    fay: User,
}

impl Env {
    fn new() -> Self {
        Self::with_scope(FacilitatorScope::default())
    }

    fn with_scope(scope: FacilitatorScope) -> Self {
        let gh = FakeGithub::new();
        let tmp = tempfile::tempdir().unwrap();
        let data = tmp.path().join("data");
        std::fs::create_dir_all(&data).unwrap();
        let bundled = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures_events");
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
            data_dir: data.clone(),
            modules_dir: Some(bundled),
            facilitator_course_scope: scope,
            update_check_hours: trainer::server::DEFAULT_UPDATE_CHECK_HOURS,
            downloads_dir: None,
        };
        let log = Arc::new(Mutex::new(Vec::new()));
        let sink = log.clone();
        let clock = Arc::new(ManualClock::new(SystemTime::now()));
        let hooks = ServerHooks {
            clock: clock.clone(),
            log: Arc::new(move |line| sink.lock().unwrap().push(line)),
            github: gh.hooks(),
        };
        let state = AppState::server_with(Arc::new(modules), config, hooks).unwrap();
        let peer: SocketAddr = "192.168.1.50:50000".parse().unwrap();
        let app = app(state.clone()).layer(MockConnectInfo(peer));
        let mut env = Env {
            _tmp: tmp,
            data,
            state,
            app,
            log,
            clock,
            gh,
            ada: dummy(),
            fay: dummy(),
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

    /// One request: its status, its body as JSON (or null) and its whole
    /// answer as text.
    async fn raw(
        &self,
        user: Option<&User>,
        method: Method,
        path: &str,
        content_type: Option<&str>,
        body: Vec<u8>,
    ) -> (StatusCode, Value, String) {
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
        let mut text = format!("{:?}", res.headers());
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        text.push_str(&String::from_utf8_lossy(&bytes));
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
            text,
        )
    }

    async fn send(
        &self,
        user: &User,
        method: Method,
        path: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let (s, v, _) = match body {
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
        };
        (s, v)
    }

    async fn add_source(&self, user: &User, repo: &str) -> String {
        let (status, v) = self
            .send(
                user,
                Method::POST,
                SOURCES,
                Some(json!({ "repo": format!("{OWNER}/{repo}") })),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED, "{v}");
        v["source"]["id"].as_str().unwrap().to_string()
    }

    async fn set_token(&self, src: &str, token: &str) {
        let (s, v, _) = self
            .raw(
                Some(&self.ada),
                Method::PUT,
                &format!("{SOURCES}/{src}/secret"),
                Some("text/plain"),
                token.as_bytes().to_vec(),
            )
            .await;
        assert_eq!(s, StatusCode::OK, "{v}");
    }

    /// Imports from `src` as fay and waits for the job.
    async fn import_done(&self, src: &str) -> Job {
        let (status, v) = self
            .send(
                &self.fay,
                Method::POST,
                &format!("{SOURCES}/{src}/import"),
                None,
            )
            .await;
        assert_eq!(status, StatusCode::ACCEPTED, "{v}");
        let job = v["job"].as_str().unwrap();
        let done = self.server().jobs.wait(job).await.unwrap();
        assert_eq!(done.state, JobState::Done, "{done:#?}");
        done
    }

    /// Sets the push URL as `trainer secret set` would.
    fn set_push(&self, url: &str) {
        SecretStore::open(&self.data)
            .unwrap()
            .set(PUSH_SECRET, &Secret::new(url), None)
            .unwrap();
    }

    async fn check(&self) -> updates::CheckSummary {
        updates::check_and_report(&self.state, None).await
    }

    async fn apply(&self, user: &User, body: Value) -> (StatusCode, Value) {
        self.send(user, Method::POST, &format!("{UPDATES}/apply"), Some(body))
            .await
    }

    fn lines(&self) -> Vec<String> {
        self.log.lock().unwrap().clone()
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

    fn store(&self) -> Arc<CourseStore> {
        trainer::courses::swap::course_store(&self.state).unwrap()
    }

    /// `(action, course, actor, outcome)` of every `cm_log` row.
    fn rows(&self) -> Vec<(String, Option<String>, Option<String>, String)> {
        let c = rusqlite::Connection::open(self.data.join("progress.db")).unwrap();
        let mut s = c
            .prepare("SELECT action, course_id, actor_user_id, outcome FROM cm_log ORDER BY seq")
            .unwrap();
        s.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    }

    /// A draft event on `course` called `title`; its id.
    async fn event(&self, title: &str, course: &str) -> String {
        let (status, body) = self
            .send(
                &self.fay,
                Method::POST,
                "/api/facilitator/events",
                Some(json!({"title": title, "module_id": course, "tables": 1, "settings": {}})),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        body["id"].as_str().unwrap().to_string()
    }

    async fn go(&self, event: &str, to: &str) {
        let (status, body) = self
            .send(
                &self.fay,
                Method::POST,
                &format!("/api/facilitator/events/{event}/transition"),
                Some(json!({ "to": to })),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{to}: {body}");
    }

    async fn healthz(&self) -> (StatusCode, Value) {
        let req = Request::get("/healthz")
            .header("host", "127.0.0.1:8747")
            .body(Body::empty())
            .unwrap();
        let res = self.app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap())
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

/// `course(name)` at `version`.
fn at(name: &str, version: &str) -> Files {
    versioned(course(name), version)
}

/// The `notes` fixture at `version`, with a second chapter so an event can
/// play the first and gate the second (as `tests/course_routes.rs`).
fn notes(version: &str) -> Files {
    let lesson = "+++\nkey = \"shade\"\nwork_area = \"answer\"\nproject = true\n\n[check]\n\
         type = \"answer\"\nexpected = \"green\"\n+++\n# shade\n\n## Concept\n\n\
         A colour.\n\n## Example\n\nGrass is green.\n\n## Try it\n\nType it.\n\n\
         ## Check\n\nYour answer must equal `green`.\n";
    let files = at("notes", version);
    let files = with(files, "02-more/_chapter.md", "# More\n");
    let files = with(files, "02-more/01-shade/lesson.md", lesson);
    with(files, "solutions/02-more/01-shade/answer.txt", "green\n")
}

/// Serves `courses` from the fake `owner/repo` at commit `sha(seed)`,
/// replacing what it served before; `token` makes it private.
fn serve_repo(gh: &FakeGithub, repo: &str, seed: char, courses: &[(&str, &Files)]) {
    let sha = sha(seed);
    let zip = zipball(OWNER, repo, &sha, courses, &[]);
    let token = (repo == PRIVATE).then(|| TOKEN.to_string());
    let mut repos = gh.repos.lock().unwrap();
    repos.retain(|r| r.repo != repo);
    repos.push(FakeRepo {
        owner: OWNER.into(),
        repo: repo.into(),
        token,
        sha,
        zip,
    });
}

/// A Kuma stub answering every push as Kuma does.
fn kuma() -> Stub {
    serve(
        "kuma",
        Arc::new(|_: &Seen| {
            Reply::new(200, r#"{"ok":true}"#).header("Content-Type", "application/json")
        }),
    )
}

fn push_url(kuma: &Stub) -> String {
    // Kuma's own push URL carries a default query; it is replaced.
    format!(
        "http://{}/api/push/{PUSH_TOKEN}?status=up&msg=OK&ping=",
        kuma.addr
    )
}

fn pushes(kuma: &Stub) -> Vec<Seen> {
    kuma.seen.lock().unwrap().clone()
}

/// `%XX` decoded, as Kuma reads a query.
fn decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            let hex = std::str::from_utf8(&b[i + 1..i + 3]).unwrap();
            out.push(u8::from_str_radix(hex, 16).unwrap());
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).unwrap()
}

/// A push's path and its decoded `status` and `msg`.
fn push_parts(seen: &Seen) -> (String, String, String) {
    let (path, query) = seen.target.split_once('?').unwrap();
    let mut status = String::new();
    let mut msg = String::new();
    for kv in query.split('&') {
        let (k, v) = kv.split_once('=').unwrap_or((kv, ""));
        match k {
            "status" => status = decode(v),
            "msg" => msg = decode(v),
            _ => {}
        }
    }
    (path.to_string(), status, msg)
}

/// greet 1.0.0 from the public repo, imported.
async fn greet_imported(env: &Env) -> String {
    serve_repo(&env.gh, PUBLIC, 'a', &[("greet", &at("greet", "1.0.0"))]);
    let src = env.add_source(&env.fay, PUBLIC).await;
    let job = env.import_done(&src).await;
    assert_eq!(job.report.courses[0].outcome, Outcome::Installed);
    src
}

/// notes 1.0.0 from the private repo, its token set, imported.
async fn notes_imported(env: &Env) -> String {
    serve_repo(&env.gh, PRIVATE, 'b', &[("notes", &notes("1.0.0"))]);
    let src = env.add_source(&env.fay, PRIVATE).await;
    env.set_token(&src, TOKEN).await;
    env.import_done(&src).await;
    src
}

// ------------------------------------------------------------- the check

#[tokio::test(flavor = "multi_thread")]
async fn check_never_activates() {
    let env = Env::new();
    greet_imported(&env).await;
    let rows_before = env.rows().len();
    // The repository moves on: greet 1.1.0, and a course it never had.
    serve_repo(
        &env.gh,
        PUBLIC,
        'c',
        &[("greet", &at("greet", "1.1.0")), ("notes", &notes("0.2.0"))],
    );
    let summary = env.check().await;
    assert!(summary.failed.is_empty(), "{summary:?}");
    assert_eq!(summary.sources, 1);
    let mut found = summary.new_versions.clone();
    found.sort();
    assert_eq!(found, ["greet@1.1.0", "notes@0.2.0"]);
    // The library still serves what it served; nothing new is loaded.
    assert_eq!(env.loaded("greet").as_deref(), Some("1.0.0"));
    assert_eq!(env.loaded("notes"), None);
    let store = env.store();
    assert_eq!(store.active_map().unwrap().get("greet").unwrap(), "1.0.0");
    assert!(!store.active_map().unwrap().contains_key("notes"));
    // Both are ready, and listed.
    let (status, v) = env.send(&env.fay, Method::GET, UPDATES, None).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let ready: Vec<(String, String)> = v["courses"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            (
                c["id"].as_str().unwrap().to_string(),
                c["ready_version"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    assert_eq!(
        ready,
        [
            ("greet".to_string(), "1.1.0".to_string()),
            ("notes".to_string(), "0.2.0".to_string())
        ]
    );
    assert_eq!(v["last_check"]["ok"], true, "{v}");
    // The check's jobs are the scheduler's: no person did them.
    let installs: Vec<_> = env
        .rows()
        .split_off(rows_before)
        .into_iter()
        .filter(|r| r.0 == "install")
        .collect();
    assert_eq!(installs.len(), 2, "{installs:?}");
    assert!(
        installs.iter().all(|r| r.2.is_none() && r.3 == "ready"),
        "{installs:?}"
    );
    assert!(!env
        .rows()
        .split_off(rows_before)
        .iter()
        .any(|r| r.0 == "activate"));
}

#[tokio::test(flavor = "multi_thread")]
async fn check_skips_download_when_commit_unchanged() {
    let env = Env::new();
    greet_imported(&env).await;
    let api = |env: &Env| env.gh.api.seen.lock().unwrap().clone();
    let codeload = |env: &Env| env.gh.codeload.seen.lock().unwrap().len();
    let (before, downloads) = (api(&env).len(), codeload(&env));
    let summary = env.check().await;
    assert_eq!((summary.sources, summary.unchanged), (1, 1), "{summary:?}");
    assert!(summary.new_versions.is_empty() && summary.failed.is_empty());
    let new: Vec<Seen> = api(&env).split_off(before);
    assert_eq!(new.len(), 1, "{new:#?}");
    assert_eq!(codeload(&env), downloads);
    assert_eq!(
        new[0].target,
        format!("/repos/{OWNER}/{PUBLIC}/commits/HEAD")
    );
    // No import job ran.
    assert!(!env
        .rows()
        .iter()
        .any(|r| r.0 == "job_started" && r.2.is_none()));
}

#[tokio::test(flavor = "multi_thread")]
async fn check_skips_removed_sources() {
    let env = Env::new();
    let src = env.add_source(&env.fay, PUBLIC).await;
    let (status, v) = env
        .send(&env.fay, Method::DELETE, &format!("{SOURCES}/{src}"), None)
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let summary = env.check().await;
    assert_eq!(summary.sources, 0, "{summary:?}");
    assert!(env.gh.seen().is_empty(), "{:#?}", env.gh.seen());
}

#[tokio::test(flavor = "multi_thread")]
async fn check_pushes_up_only_after_complete_run() {
    let env = Env::new();
    let k = kuma();
    env.set_push(&push_url(&k));
    greet_imported(&env).await;
    notes_imported(&env).await;
    serve_repo(&env.gh, PUBLIC, 'c', &[("greet", &at("greet", "1.1.0"))]);
    // The second source's answer is held: nothing is pushed until the
    // whole run is done.
    let stall = Arc::new(Stall::default());
    env.gh.set(|o| o.stall_api = Some(stall.clone()));
    let state = env.state.clone();
    let run = tokio::spawn(async move { updates::check_and_report(&state, None).await });
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    while stall.entered() == 0 {
        assert!(std::time::Instant::now() < deadline);
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(pushes(&k).is_empty(), "{:#?}", pushes(&k));
    env.gh.set(|o| o.stall_api = None);
    stall.release();
    let summary = run.await.unwrap();
    assert!(summary.failed.is_empty(), "{summary:?}");
    let got = pushes(&k);
    assert_eq!(got.len(), 1, "{got:#?}");
    let (path, status, msg) = push_parts(&got[0]);
    assert_eq!(path, format!("/api/push/{PUSH_TOKEN}"));
    assert_eq!(status, "up");
    assert_eq!(msg, "2 sources, 1 update");
    // Kuma's own default query was replaced, not repeated.
    assert_eq!(
        got[0].target.matches("status=").count(),
        1,
        "{}",
        got[0].target
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn check_pushes_down_on_any_source_failure() {
    let env = Env::new();
    let k = kuma();
    env.set_push(&push_url(&k));
    greet_imported(&env).await;
    serve_repo(&env.gh, PRIVATE, 'b', &[("notes", &notes("1.0.0"))]);
    let private = env.add_source(&env.fay, PRIVATE).await;
    // A wrong token: GitHub says not found.
    let wrong = "github_pat_WRONGTOKENPLANTED_9876543210";
    env.set_token(&private, wrong).await;
    let summary = env.check().await;
    assert_eq!(summary.sources, 2);
    assert_eq!(
        summary.failed,
        vec![(
            format!("{OWNER}/{PRIVATE}"),
            Failure::Fetch(SourceError::Rejected)
        )]
    );
    let got = pushes(&k);
    assert_eq!(got.len(), 1, "{got:#?}");
    let (_, status, msg) = push_parts(&got[0]);
    assert_eq!(status, "down");
    assert_eq!(msg, format!("1 of 2 failed: {OWNER}/{PRIVATE}: {REJECTED}"));
    for leak in [wrong, TOKEN, "http", "github.com", "/repos/"] {
        assert!(!msg.contains(leak), "{leak} in {msg}");
    }
    for l in env.lines() {
        assert!(!l.contains(wrong) && !l.contains(PUSH_TOKEN), "{l}");
    }
    // /healthz says not ok, and names nothing.
    let (s, h) = env.healthz().await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(h["ok"], true);
    assert_eq!(h["updates"]["ok"], false, "{h}");
    assert!(!h.to_string().contains(PRIVATE), "{h}");
    // The source shows why; the Updates screen too.
    let (_, v) = env.send(&env.fay, Method::GET, UPDATES, None).await;
    assert_eq!(
        v["last_check"]["failed"],
        json!([{ "source": format!("{OWNER}/{PRIVATE}"), "reason": REJECTED }]),
        "{v}"
    );
}

/// A sleeper that records each wait, then waits for the test to let it
/// go.
#[derive(Clone)]
struct FakeSleeper {
    asked: Arc<Mutex<Vec<Duration>>>,
    go: Arc<tokio::sync::Semaphore>,
}

impl FakeSleeper {
    fn new() -> Self {
        FakeSleeper {
            asked: Arc::default(),
            go: Arc::new(tokio::sync::Semaphore::new(0)),
        }
    }

    fn asked(&self) -> Vec<Duration> {
        self.asked.lock().unwrap().clone()
    }

    /// Waits until `n` sleeps have been asked for.
    async fn until_asked(&self, n: usize) {
        let deadline = std::time::Instant::now() + Duration::from_secs(20);
        while self.asked().len() < n {
            assert!(std::time::Instant::now() < deadline, "{:?}", self.asked());
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }
}

impl Sleeper for FakeSleeper {
    fn sleep(&self, d: Duration) -> Pin<Box<dyn Future<Output = ()> + Send>> {
        self.asked.lock().unwrap().push(d);
        let go = self.go.clone();
        Box::pin(async move {
            go.acquire().await.unwrap().forget();
        })
    }
}

fn checks_ended(env: &Env) -> usize {
    env.rows().iter().filter(|r| r.0 == "check_ended").count()
}

#[tokio::test(flavor = "multi_thread")]
async fn scheduler_runs_at_interval() {
    let env = Env::new();
    let k = kuma();
    env.set_push(&push_url(&k));
    greet_imported(&env).await;
    let sleeper = FakeSleeper::new();
    let every = Duration::from_secs(6 * 3600);
    let task = tokio::spawn(updates::run_schedule(
        env.state.clone(),
        every,
        Arc::new(sleeper.clone()),
    ));
    // First: ten minutes after start, and nothing before.
    sleeper.until_asked(1).await;
    assert_eq!(sleeper.asked(), [FIRST_CHECK_AFTER]);
    assert_eq!(FIRST_CHECK_AFTER, Duration::from_secs(600));
    assert_eq!(checks_ended(&env), 0);
    assert!(pushes(&k).is_empty());
    // Then every N hours, a check (and a push) at each.
    for n in 1..=3 {
        sleeper.go.add_permits(1);
        sleeper.until_asked(n + 1).await;
        assert_eq!(checks_ended(&env), n, "after wait {n}");
        assert_eq!(pushes(&k).len(), n);
        assert_eq!(sleeper.asked()[n], every);
    }
    task.abort();
    // The scheduler's checks are nobody's.
    assert!(env
        .rows()
        .iter()
        .filter(|r| r.0 == "check_ended")
        .all(|r| r.2.is_none()));
}

/// M6: a check that panics is logged loudly and the schedule carries on:
/// the next check runs at the next interval.
#[tokio::test(flavor = "multi_thread")]
async fn scheduler_survives_a_panicking_check() {
    let env = Env::new();
    let sleeper = FakeSleeper::new();
    let every = Duration::from_secs(6 * 3600);
    let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let seen = calls.clone();
    let check: updates::ScheduledCheck = Arc::new(move |state| {
        let n = seen.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Box::pin(async move {
            if n == 0 {
                panic!("test: the first check panics");
            }
            updates::check_and_report(&state, None).await;
        })
    });
    let task = tokio::spawn(updates::run_schedule_with(
        env.state.clone(),
        every,
        Arc::new(sleeper.clone()),
        check,
    ));
    sleeper.until_asked(1).await;
    // The first check panics; the scheduler logs it and waits the interval.
    sleeper.go.add_permits(1);
    sleeper.until_asked(2).await;
    assert_eq!(sleeper.asked()[1], every);
    let panicked: Vec<String> = env
        .lines()
        .into_iter()
        .filter(|l| l.starts_with(updates::CHECK_PANICKED))
        .collect();
    assert_eq!(panicked.len(), 1, "{:?}", env.lines());
    assert!(
        panicked[0].contains("next check runs in 6 hours"),
        "{panicked:?}"
    );
    assert_eq!(checks_ended(&env), 0);
    // The next one runs, and completes.
    sleeper.go.add_permits(1);
    sleeper.until_asked(3).await;
    assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 2);
    assert_eq!(checks_ended(&env), 1);
    assert!(!task.is_finished());
    task.abort();
}

#[tokio::test(flavor = "multi_thread")]
async fn no_push_url_pushes_nothing_and_fails_nothing() {
    let env = Env::new();
    let k = kuma();
    greet_imported(&env).await;
    serve_repo(&env.gh, PUBLIC, 'c', &[("greet", &at("greet", "1.1.0"))]);
    let sleeper = FakeSleeper::new();
    let task = tokio::spawn(updates::run_schedule(
        env.state.clone(),
        Duration::from_secs(3600),
        Arc::new(sleeper.clone()),
    ));
    sleeper.until_asked(1).await;
    for n in 1..=2 {
        sleeper.go.add_permits(1);
        sleeper.until_asked(n + 1).await;
    }
    task.abort();
    assert_eq!(checks_ended(&env), 2);
    // Nothing left the server but the GitHub requests.
    assert!(pushes(&k).is_empty());
    assert!(
        env.gh
            .asked()
            .iter()
            .all(|h| h == "api.github.com" || h == "codeload.github.com"),
        "{:?}",
        env.gh.asked()
    );
    // The check completed and found the update.
    assert_eq!(env.store().versions("greet").unwrap()[0].version, "1.1.0");
    let (_, h) = env.healthz().await;
    assert_eq!(h["updates"]["ok"], true, "{h}");
    assert!(h["updates"]["last_check"].is_i64(), "{h}");
    // One line at start-up, and none per check.
    let lines = env.lines();
    let about_push: Vec<&String> = lines
        .iter()
        .filter(|l| l.contains("Kuma") || l.contains("push"))
        .collect();
    assert_eq!(about_push, [NO_PUSH_LINE], "{lines:#?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn push_failure_is_logged_not_fatal() {
    let env = Env::new();
    // Kuma down: nothing listens there.
    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = closed.local_addr().unwrap();
    drop(closed);
    env.set_push(&format!("http://{addr}/api/push/{PUSH_TOKEN}"));
    greet_imported(&env).await;
    serve_repo(&env.gh, PUBLIC, 'c', &[("greet", &at("greet", "1.1.0"))]);
    let before = env.lines().len();
    let summary = env.check().await;
    assert!(summary.failed.is_empty(), "{summary:?}");
    assert_eq!(summary.new_versions, ["greet@1.1.0"]);
    let lines: Vec<String> = env.lines().split_off(before);
    let failed: Vec<&String> = lines.iter().filter(|l| l.contains("Kuma")).collect();
    assert_eq!(failed.len(), 1, "{lines:#?}");
    for leak in [PUSH_TOKEN, "127.0.0.1", "/api/push", "http"] {
        assert!(!failed[0].contains(leak), "{leak}: {}", failed[0]);
    }
    let (_, h) = env.healthz().await;
    assert_eq!(h["updates"]["ok"], true, "{h}");
}

#[tokio::test(flavor = "multi_thread")]
async fn healthz_unhealthy_body_has_no_updates() {
    let env = Env::new();
    let (status, h) = env.healthz().await;
    assert_eq!(status, StatusCode::OK);
    // Before any check: both null.
    assert_eq!(h["updates"], json!({"last_check": null, "ok": null}), "{h}");
    env.check().await;
    let (_, h) = env.healthz().await;
    assert_eq!(h["updates"]["ok"], true, "{h}");
    // Windows can't delete a folder whose files the server holds open
    // (progress.db), so there the data folder can't vanish under it.
    if cfg!(windows) {
        return;
    }
    // The data directory gone: 503, and no `updates` for Kuma's keyword.
    std::fs::remove_dir_all(&env.data).unwrap();
    let (status, h) = env.healthz().await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{h}");
    assert!(h.get("updates").is_none(), "{h}");
    assert!(!h.to_string().contains("\"ok\":true"), "{h}");
}

// --------------------------------------------------------------- routes

#[tokio::test(flavor = "multi_thread")]
async fn check_now_runs_once_a_minute() {
    let env = Env::new();
    greet_imported(&env).await;
    let (status, v) = env
        .send(&env.fay, Method::POST, &format!("{UPDATES}/check"), None)
        .await;
    assert_eq!(status, StatusCode::ACCEPTED, "{v}");
    updates_settle(&env).await;
    let (status, v) = env
        .send(&env.fay, Method::POST, &format!("{UPDATES}/check"), None)
        .await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "{v}");
    // A refusal changes nothing, so it isn't logged.
    let checks = |env: &Env| env.rows().iter().filter(|r| r.0 == "update_check").count();
    assert_eq!(checks(&env), 1);
    for _ in 0..5 {
        env.send(&env.fay, Method::POST, &format!("{UPDATES}/check"), None)
            .await;
    }
    assert_eq!(checks(&env), 1);
    env.clock.advance(Duration::from_secs(61));
    let (status, v) = env
        .send(&env.ada, Method::POST, &format!("{UPDATES}/check"), None)
        .await;
    assert_eq!(status, StatusCode::ACCEPTED, "{v}");
    updates_settle(&env).await;
    // Each person's check is theirs in the log.
    let ended: Vec<Option<String>> = env
        .rows()
        .into_iter()
        .filter(|r| r.0 == "check_ended")
        .map(|r| r.2)
        .collect();
    assert_eq!(ended, [Some(env.fay.id.clone()), Some(env.ada.id.clone())]);
}

/// Waits until no check runs.
async fn updates_settle(env: &Env) {
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    loop {
        let (_, v) = env.send(&env.ada, Method::GET, UPDATES, None).await;
        if v["running"] == false {
            return;
        }
        assert!(std::time::Instant::now() < deadline);
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn update_one_and_update_all() {
    let env = Env::new();
    greet_imported(&env).await;
    notes_imported(&env).await;
    // greet is seen by fay only; an update keeps that.
    let rule = json!({"mode": "only", "targets": [{"user": env.fay.id}]});
    let (status, v) = env
        .send(
            &env.ada,
            Method::PUT,
            "/api/manage/courses/greet/visibility",
            Some(rule.clone()),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    serve_repo(&env.gh, PUBLIC, 'c', &[("greet", &at("greet", "1.1.0"))]);
    serve_repo(&env.gh, PRIVATE, 'd', &[("notes", &notes("1.1.0"))]);
    let rows_before = env.rows().len();
    let summary = env.check().await;
    assert_eq!(summary.new_versions.len(), 2, "{summary:?}");

    // Update: one course.
    let (status, r) = env
        .apply(
            &env.fay,
            json!({"courses": [{"course": "greet", "version": "1.1.0"}]}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(
        r["applied"],
        json!([{"course": "greet", "from": "1.0.0", "to": "1.1.0"}]),
        "{r}"
    );
    assert_eq!(r["skipped"], json!([]));
    assert_eq!(env.loaded("greet").as_deref(), Some("1.1.0"));
    assert_eq!(env.loaded("notes").as_deref(), Some("1.0.0"));
    let c = env.store().course("greet").unwrap().unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&c.visibility_json).unwrap(),
        rule
    );

    // Update all: the rest.
    let (status, r) = env.apply(&env.ada, json!({"all": true})).await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(
        r["applied"],
        json!([{"course": "notes", "from": "1.0.0", "to": "1.1.0"}]),
        "{r}"
    );
    assert_eq!(env.loaded("notes").as_deref(), Some("1.1.0"));
    // Nothing is left to update.
    let (_, v) = env.send(&env.fay, Method::GET, UPDATES, None).await;
    assert_eq!(v["courses"], json!([]), "{v}");
    // One activate per course, each by its person, and one row per request.
    let rows = env.rows().split_off(rows_before);
    let activates: Vec<_> = rows
        .iter()
        .filter(|r| r.0 == "activate")
        .map(|r| (r.1.clone().unwrap(), r.2.clone().unwrap()))
        .collect();
    assert_eq!(
        activates,
        [
            ("greet".to_string(), env.fay.id.clone()),
            ("notes".to_string(), env.ada.id.clone())
        ]
    );
    assert_eq!(rows.iter().filter(|r| r.0 == "update_apply").count(), 2);
    // Neither body form is a request on its own.
    for bad in [
        json!({}),
        json!({"all": true, "courses": [{"course": "greet", "version": "1.1.0"}]}),
        json!({"all": false}),
        // A course without the version the screen showed.
        json!({"courses": ["greet"]}),
        json!({"courses": [{"course": "greet"}]}),
    ] {
        let (status, _) = env.apply(&env.ada, bad.clone()).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{bad}");
    }
}

/// M5: Update applies the version the screen showed. A check that finds a
/// newer version between the view and the click makes the apply 409,
/// with nothing applied; Update all's list is refused whole the same way.
#[tokio::test(flavor = "multi_thread")]
async fn update_applies_only_the_version_shown() {
    let env = Env::new();
    greet_imported(&env).await;
    notes_imported(&env).await;
    serve_repo(&env.gh, PUBLIC, 'c', &[("greet", &at("greet", "1.1.0"))]);
    serve_repo(&env.gh, PRIVATE, 'd', &[("notes", &notes("1.1.0"))]);
    env.check().await;
    let (_, v) = env.send(&env.ada, Method::GET, UPDATES, None).await;
    let shown: Vec<(String, String)> = v["courses"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            (
                c["id"].as_str().unwrap().to_string(),
                c["ready_version"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    assert!(shown.contains(&("greet".into(), "1.1.0".into())), "{v}");
    // A check lands between the view and the click.
    serve_repo(&env.gh, PUBLIC, 'e', &[("greet", &at("greet", "1.2.0"))]);
    env.check().await;
    let rows_before = env.rows().len();
    let one = json!({"courses": [{"course": "greet", "version": "1.1.0"}]});
    let (status, r) = env.apply(&env.ada, one).await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");
    assert_eq!(r["error"], trainer::courses::updates::UPDATE_CHANGED, "{r}");
    assert_eq!(env.loaded("greet").as_deref(), Some("1.0.0"));
    // Update all with the sheet's versions: refused whole, notes included.
    let sheet: Vec<Value> = shown
        .iter()
        .map(|(c, v)| json!({"course": c, "version": v}))
        .collect();
    let (status, r) = env.apply(&env.ada, json!({ "courses": sheet })).await;
    assert_eq!(status, StatusCode::CONFLICT, "{r}");
    assert_eq!(env.loaded("greet").as_deref(), Some("1.0.0"));
    assert_eq!(env.loaded("notes").as_deref(), Some("1.0.0"));
    assert!(
        !env.rows()[rows_before..].iter().any(|r| r.0 == "activate"),
        "a refused apply activated something"
    );
    // The version now shown applies.
    let (status, r) = env
        .apply(
            &env.ada,
            json!({"courses": [{"course": "greet", "version": "1.2.0"},
                               {"course": "notes", "version": "1.1.0"}]}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(env.loaded("greet").as_deref(), Some("1.2.0"));
    assert_eq!(env.loaded("notes").as_deref(), Some("1.1.0"));
}

#[tokio::test(flavor = "multi_thread")]
async fn update_all_skips_live_event_courses() {
    let env = Env::new();
    greet_imported(&env).await;
    notes_imported(&env).await;
    serve_repo(&env.gh, PUBLIC, 'c', &[("greet", &at("greet", "1.1.0"))]);
    serve_repo(&env.gh, PRIVATE, 'd', &[("notes", &notes("1.1.0"))]);
    env.check().await;
    let event = env.event("Friday quiz", "notes").await;
    env.go(&event, "lobby").await;
    env.go(&event, "running").await;

    let (_, v) = env.send(&env.fay, Method::GET, UPDATES, None).await;
    assert!(v["notice"].as_str().unwrap().contains("live event"), "{v}");
    let notes = v["courses"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == "notes")
        .unwrap()
        .clone();
    assert_eq!(notes["live_events"][0]["title"], "Friday quiz", "{notes}");

    let (status, r) = env.apply(&env.ada, json!({"all": true})).await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(r["applied"][0]["course"], "greet", "{r}");
    assert_eq!(
        r["skipped"],
        json!([{"id": "notes",
                "reason": "In use by the live event Friday quiz; try again after it closes"}]),
        "{r}"
    );
    assert_eq!(env.loaded("notes").as_deref(), Some("1.0.0"));
    assert_eq!(env.loaded("greet").as_deref(), Some("1.1.0"));
    // The event still plays the version it started with.
    let ev = env.server().events.get(&event).unwrap();
    assert_eq!(ev.module_version, "1.0.0");
    // Update on its own is refused the same way.
    let (_, r) = env
        .apply(
            &env.ada,
            json!({"courses": [{"course": "notes", "version": "1.1.0"}]}),
        )
        .await;
    assert_eq!(r["applied"], json!([]), "{r}");
    assert!(r["skipped"][0]["reason"]
        .as_str()
        .unwrap()
        .contains("Friday quiz"));
    assert_eq!(env.loaded("notes").as_deref(), Some("1.0.0"));
    // Once the event closes, it goes.
    env.go(&event, "closed").await;
    let (_, r) = env
        .apply(
            &env.ada,
            json!({"courses": [{"course": "notes", "version": "1.1.0"}]}),
        )
        .await;
    assert_eq!(r["applied"][0]["to"], "1.1.0", "{r}");
    assert_eq!(env.loaded("notes").as_deref(), Some("1.1.0"));
}

#[tokio::test(flavor = "multi_thread")]
async fn invalid_new_version_shown_not_applied() {
    let env = Env::new();
    greet_imported(&env).await;
    let lesson = "01-basics/02-word/lesson.md";
    let files = at("greet", "1.1.0");
    let text = files.iter().find(|(p, _)| p == lesson).unwrap().1.clone();
    let text = String::from_utf8(text).unwrap() + "\nSee [this](javascript:alert(1)).\n";
    let broken = with(files, lesson, &text);
    serve_repo(&env.gh, PUBLIC, 'c', &[("greet", &broken)]);
    let summary = env.check().await;
    // A course that fails vetting is no failure of the check.
    assert!(summary.failed.is_empty(), "{summary:?}");
    assert!(summary.new_versions.is_empty(), "{summary:?}");
    assert_eq!(summary.refused.len(), 1, "{summary:?}");
    assert!(!env.store().has_version("greet", "1.1.0").unwrap());
    let (_, v) = env.send(&env.fay, Method::GET, UPDATES, None).await;
    assert_eq!(v["courses"], json!([]), "{v}");
    let refused = &v["refused"][0];
    assert_eq!(
        (&refused["course"], &refused["version"]),
        (&json!("greet"), &json!("1.1.0")),
        "{v}"
    );
    assert!(
        refused["diagnostics"].to_string().contains("javascript"),
        "{refused}"
    );
    assert_eq!(refused["source"], format!("{OWNER}/{PUBLIC}"));
    // It can't be applied.
    let (status, r) = env
        .apply(
            &env.fay,
            json!({"courses": [{"course": "greet", "version": "1.1.0"}]}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    assert_eq!(r["applied"], json!([]));
    assert_eq!(r["skipped"][0]["id"], "greet", "{r}");
    assert_eq!(env.loaded("greet").as_deref(), Some("1.0.0"));
    // An unchanged repository keeps showing it, here and to Kuma.
    let again = env.check().await;
    assert_eq!(again.unchanged, 1);
    assert_eq!(again.refused.len(), 1, "{again:?}");
    assert_eq!(again.kuma_message(), "1 source, 0 updates, 1 refused");
    let (_, v) = env.send(&env.fay, Method::GET, UPDATES, None).await;
    assert_eq!(v["refused"][0]["version"], "1.1.0", "{v}");
}

// --------------------------------------------------------------- secrets

#[tokio::test(flavor = "multi_thread")]
async fn push_url_only_from_cli() {
    let env = Env::new();
    let planted = format!("http://192.0.2.7:3001/api/push/{PUSH_TOKEN}");
    env.set_push(&planted);
    let file = env.data.join("secrets").join(PUSH_SECRET);
    // The source token routes can't name it: a source id is 12 hex digits.
    for name in [
        PUSH_SECRET,
        "update-check-push-url.meta",
        "..%2Fupdate-check-push-url",
    ] {
        let path = format!("{SOURCES}/{name}/secret");
        let (s, _, _) = env
            .raw(
                Some(&env.ada),
                Method::PUT,
                &path,
                Some("text/plain"),
                b"http://evil.example/".to_vec(),
            )
            .await;
        assert_eq!(s, StatusCode::NOT_FOUND, "{path}");
        let (s, _, _) = env
            .raw(Some(&env.ada), Method::DELETE, &path, None, Vec::new())
            .await;
        assert_eq!(s, StatusCode::NOT_FOUND, "{path}");
    }
    assert_eq!(std::fs::read_to_string(&file).unwrap(), planted);
    // No route shows it.
    for (method, path) in COURSE_ROUTES.iter().filter(|(m, _)| m == Method::GET) {
        let uri = path.replace("{id}", "greet").replace("{job}", "x");
        let (_, _, text) = env
            .raw(Some(&env.ada), method.clone(), &uri, None, Vec::new())
            .await;
        assert!(!text.contains(PUSH_TOKEN), "{method} {path}");
    }
    let (_, h) = env.healthz().await;
    assert!(!h.to_string().contains(PUSH_TOKEN));
    // Every route in the inventory that names a secret is a source's.
    for (_, path) in routes::ALL_ROUTES {
        if path.contains("secret") {
            assert!(path.starts_with("/api/manage/sources/{src}/"), "{path}");
        }
    }
    // `trainer secret set` does set it.
    let url = format!("http://192.0.2.8:3001/api/push/{PUSH_TOKEN}");
    let out = secret_cli(&env.data, &["set", PUSH_SECRET], &format!("{url}\n"));
    assert!(out.status.success(), "{out:?}");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), url);
}

fn secret_cli(data: &std::path::Path, args: &[&str], stdin: &str) -> std::process::Output {
    use std::io::Write;
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_trainer"))
        .arg("secret")
        .args(args)
        .arg("--data-dir")
        .arg(data)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn secret_set_cli_reads_stdin_and_never_echoes() {
    let tmp = tempfile::tempdir().unwrap();
    let data = tmp.path();
    let url = format!("http://192.0.2.1:3001/api/push/{PUSH_TOKEN}");
    let out = secret_cli(data, &["set", PUSH_SECRET], &format!("{url}\n"));
    let shown = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.status.success(), "{shown}");
    assert!(!shown.contains(PUSH_TOKEN), "{shown}");
    assert!(shown.contains(PUSH_SECRET), "{shown}");
    let file = data.join("secrets").join(PUSH_SECRET);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), url);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&file).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }
    let store = SecretStore::open(data).unwrap();
    assert_eq!(store.meta(PUSH_SECRET).unwrap().unwrap().set_by, None);
    // Audited, without the value.
    let rows = |action: &str| -> Vec<String> {
        let c = rusqlite::Connection::open(data.join("progress.db")).unwrap();
        let mut s = c
            .prepare("SELECT outcome || ' ' || data_json FROM cm_log WHERE action = ?1")
            .unwrap();
        s.query_map([action], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    };
    let set = rows("secret_set");
    assert_eq!(set.len(), 1, "{set:?}");
    assert!(
        set[0].starts_with("ok") && !set[0].contains(PUSH_TOKEN),
        "{set:?}"
    );

    // Not a push URL: refused, and not echoed.
    for bad in [
        "ftp://192.0.2.1/PLANTEDBADVALUE",
        "PLANTEDBADVALUE",
        "http://192.0.2.1/PLANTED BADVALUE",
        "https://192.0.2.1:8443/PLANTEDBADVALUE",
        "",
    ] {
        let out = secret_cli(data, &["set", PUSH_SECRET], &format!("{bad}\n"));
        let shown = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(!out.status.success(), "{bad}: {shown}");
        assert!(!shown.contains("PLANTED"), "{bad}: {shown}");
        assert_eq!(std::fs::read_to_string(&file).unwrap(), url, "{bad}");
    }
    // A name that is no secret's.
    let out = secret_cli(data, &["set", "anything-else"], "x\n");
    assert!(!out.status.success());

    // Clear removes it, and is audited.
    let out = secret_cli(data, &["clear", PUSH_SECRET], "");
    assert!(out.status.success(), "{out:?}");
    assert!(!file.exists());
    assert_eq!(rows("secret_clear").len(), 1);
}

// ------------------------------------------------------- fix round 1

/// I1: under `--facilitator-course-scope own`, a course the check finds
/// first belongs to whoever added its source, who can update, hide and
/// remove it; another facilitator can't.
#[tokio::test(flavor = "multi_thread")]
async fn check_found_course_belongs_to_source_adder() {
    let env = Env::with_scope(FacilitatorScope::Own);
    let fred = env.user("fred", &[UserRole::Learner, UserRole::Facilitator]);
    serve_repo(&env.gh, PUBLIC, 'a', &[("greet", &at("greet", "1.0.0"))]);
    env.add_source(&env.fay, PUBLIC).await;
    let summary = env.check().await;
    assert_eq!(summary.new_versions, ["greet@1.0.0"]);
    let c = env.store().course("greet").unwrap().unwrap();
    assert_eq!(c.imported_by.as_deref(), Some(env.fay.id.as_str()));
    // The install itself is still the scheduler's.
    assert!(env.rows().iter().any(|r| r.0 == "install" && r.2.is_none()));
    let (_, v) = env.send(&env.fay, Method::GET, UPDATES, None).await;
    assert_eq!(v["courses"][0]["can_manage"], true, "{v}");
    let (_, v) = env.send(&fred, Method::GET, UPDATES, None).await;
    assert_eq!(v["courses"][0]["can_manage"], false, "{v}");
    // Fred can't; fay can.
    let (_, r) = env.apply(&fred, json!({"all": true})).await;
    assert_eq!(r["applied"], json!([]), "{r}");
    let (_, r) = env
        .apply(
            &env.fay,
            json!({"courses": [{"course": "greet", "version": "1.0.0"}]}),
        )
        .await;
    assert_eq!(r["applied"][0]["to"], "1.0.0", "{r}");
    assert_eq!(env.loaded("greet").as_deref(), Some("1.0.0"));
    let rule = json!({"mode": "only", "targets": [{"user": env.fay.id}]});
    let vis = "/api/manage/courses/greet/visibility";
    let (s, v) = env.send(&fred, Method::PUT, vis, Some(rule.clone())).await;
    assert_eq!(s, StatusCode::FORBIDDEN, "{v}");
    let (s, v) = env.send(&env.fay, Method::PUT, vis, Some(rule)).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let (s, _) = env
        .send(&fred, Method::DELETE, "/api/manage/courses/greet", None)
        .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, v) = env
        .send(&env.fay, Method::DELETE, "/api/manage/courses/greet", None)
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
}

/// M1: applying a version retires the lower ready ones, so a roll back
/// isn't undone by Update all.
#[tokio::test(flavor = "multi_thread")]
async fn update_retires_lower_ready_versions() {
    let env = Env::new();
    greet_imported(&env).await;
    serve_repo(&env.gh, PUBLIC, 'c', &[("greet", &at("greet", "1.1.0"))]);
    env.check().await;
    serve_repo(&env.gh, PUBLIC, 'd', &[("greet", &at("greet", "1.2.0"))]);
    env.check().await;
    let (_, r) = env.apply(&env.ada, json!({"all": true})).await;
    assert_eq!(r["applied"][0]["to"], "1.2.0", "{r}");
    let state = |v: &str| {
        let c = rusqlite::Connection::open(env.data.join("progress.db")).unwrap();
        c.query_row(
            "SELECT state FROM cm_versions WHERE course_id = 'greet' AND version = ?1",
            [v],
            |r| r.get::<_, String>(0),
        )
        .unwrap()
    };
    assert_eq!(state("1.1.0"), "superseded");
    // Roll back to 1.0.0: nothing is offered, and Update all changes nothing.
    let (s, v) = env
        .send(
            &env.ada,
            Method::POST,
            "/api/manage/courses/greet/activate",
            Some(json!({"version": "1.0.0"})),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let (_, v) = env.send(&env.ada, Method::GET, UPDATES, None).await;
    assert_eq!(v["courses"], json!([]), "{v}");
    let (_, r) = env.apply(&env.ada, json!({"all": true})).await;
    assert_eq!(r["applied"], json!([]), "{r}");
    assert_eq!(env.loaded("greet").as_deref(), Some("1.0.0"));
}

/// M4: a removed course isn't downloaded into a version, vetted or
/// installed by the check.
#[tokio::test(flavor = "multi_thread")]
async fn check_leaves_removed_courses_alone() {
    let env = Env::new();
    greet_imported(&env).await;
    let (s, v) = env
        .send(&env.ada, Method::DELETE, "/api/manage/courses/greet", None)
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    serve_repo(&env.gh, PUBLIC, 'c', &[("greet", &at("greet", "1.1.0"))]);
    let summary = env.check().await;
    assert!(
        summary.failed.is_empty() && summary.new_versions.is_empty(),
        "{summary:?}"
    );
    assert!(!env.store().has_version("greet", "1.1.0").unwrap());
    assert!(!env.data.join("courses/greet/1.1.0").exists());
    let c = env.store().course("greet").unwrap().unwrap();
    assert_eq!(c.state, trainer::courses::CourseState::Removed);
}

const CA_PEM: &[u8] = include_bytes!("fixtures_courses/tls/test-only-ca.pem");
const LEAF_PEM: &[u8] = include_bytes!("fixtures_courses/tls/test-only-leaf.pem");
const LEAF_KEY_PEM: &[u8] = include_bytes!("fixtures_courses/tls/test-only-leaf-key.pem");

/// A Kuma over TLS with the test-only certificate (its names are GitHub's,
/// so the push goes to `https://api.github.com/…`, dialled at the stub).
async fn tls_kuma() -> (SocketAddr, Arc<Mutex<Vec<Seen>>>) {
    use rustls::pki_types::pem::PemObject;
    use rustls::pki_types::{CertificateDer, PrivateKeyDer};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let certs: Vec<CertificateDer<'static>> = CertificateDer::pem_slice_iter(LEAF_PEM)
        .map(Result::unwrap)
        .collect();
    let key = PrivateKeyDer::from_pem_slice(LEAF_KEY_PEM).unwrap();
    let config = rustls::ServerConfig::builder_with_provider(Arc::new(
        rustls::crypto::ring::default_provider(),
    ))
    .with_safe_default_protocol_versions()
    .unwrap()
    .with_no_client_auth()
    .with_single_cert(certs, key)
    .unwrap();
    let acceptor = tokio_rustls::TlsAcceptor::from(Arc::new(config));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let seen: Arc<Mutex<Vec<Seen>>> = Arc::default();
    let log = seen.clone();
    tokio::spawn(async move {
        loop {
            let Ok((tcp, _)) = listener.accept().await else {
                return;
            };
            let (acceptor, log) = (acceptor.clone(), log.clone());
            tokio::spawn(async move {
                let Ok(mut tls) = acceptor.accept(tcp).await else {
                    return;
                };
                let mut head = Vec::new();
                let mut buf = [0u8; 1024];
                while !head.windows(4).any(|w| w == b"\r\n\r\n") {
                    match tls.read(&mut buf).await {
                        Ok(0) | Err(_) => return,
                        Ok(n) => head.extend_from_slice(&buf[..n]),
                    }
                }
                if let Some(s) = parse_head("kuma", &head) {
                    log.lock().unwrap().push(s);
                }
                let reply = Reply::new(200, r#"{"ok":true}"#);
                let _ = tls.write_all(&render(&reply)).await;
                let _ = tls.shutdown().await;
            });
        }
    });
    (addr, seen)
}

/// M5: an `https:` push goes through the injectable TLS connector, which
/// checks the certificate.
#[tokio::test(flavor = "multi_thread")]
async fn https_push_through_the_tls_connector() {
    use rustls::pki_types::pem::PemObject;
    use rustls::pki_types::CertificateDer;
    use trainer::courses::https::TlsConnector;
    let env = Env::new();
    let (addr, seen) = tls_kuma().await;
    let ca: Vec<CertificateDer<'static>> = CertificateDer::pem_slice_iter(CA_PEM)
        .map(Result::unwrap)
        .collect();
    let host = "api.github.com";
    env.server().updates.set_tls_connector(Arc::new(
        TlsConnector::with_roots(ca).unwrap().resolving(host, addr),
    ));
    env.set_push(&format!(
        "https://{host}/api/push/{PUSH_TOKEN}?status=up&msg=OK"
    ));
    let summary = env.check().await;
    assert!(summary.ok());
    let got = seen.lock().unwrap().clone();
    assert_eq!(got.len(), 1, "{got:#?}");
    let (path, status, msg) = push_parts(&got[0]);
    assert_eq!(path, format!("/api/push/{PUSH_TOKEN}"));
    assert_eq!(
        (status.as_str(), msg.as_str()),
        ("up", "0 sources, 0 updates")
    );
    assert_eq!(got[0].header("host"), Some(host));
    // A connector that doesn't trust the test CA: no push, one line.
    env.server()
        .updates
        .set_tls_connector(Arc::new(TlsConnector::webpki().resolving(host, addr)));
    let before = env.lines().len();
    env.check().await;
    assert_eq!(seen.lock().unwrap().len(), 1);
    let lines = env.lines().split_off(before);
    assert_eq!(
        lines
            .iter()
            .filter(|l| l.contains("Kuma push failed"))
            .count(),
        1,
        "{lines:#?}"
    );
}

// ------------------------------------- with Task 8's assignments (merge)

/// `notes` at `version` with 02-more renamed to 02-extra.
fn notes_renamed(version: &str) -> Files {
    notes(version)
        .into_iter()
        .map(|(p, b)| (p.replace("02-more/", "02-extra/"), b))
        .collect()
}

async fn assign(env: &Env, by: &User, body: Value) -> (StatusCode, Value) {
    env.send(by, Method::POST, "/api/manage/assignments", Some(body))
        .await
}

/// An Update keeps the course's assignments, and a chapter the new
/// version renamed shows as `chapters_missing`.
#[tokio::test(flavor = "multi_thread")]
async fn update_keeps_assignments_and_reports_missing_chapters() {
    let env = Env::new();
    notes_imported(&env).await;
    let lea = env.user("lea", &[UserRole::Learner]);
    let body = json!({"course": "notes", "chapters": ["02-more"], "targets": [{"user": lea.id}]});
    let (s, v) = assign(&env, &env.ada, body).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let a = v["assignments"][0]["id"].as_str().unwrap().to_string();
    serve_repo(&env.gh, PRIVATE, 'd', &[("notes", &notes_renamed("1.1.0"))]);
    let summary = env.check().await;
    assert_eq!(summary.new_versions, ["notes@1.1.0"], "{summary:?}");
    // The check alone changes nothing a learner sees.
    let (_, v) = env.send(&lea, Method::GET, "/api/assigned", None).await;
    assert_eq!(v["assigned"][0]["status"], "not_started", "{v}");
    let (s, r) = env
        .apply(
            &env.ada,
            json!({"courses": [{"course": "notes", "version": "1.1.0"}]}),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(env.loaded("notes").as_deref(), Some("1.1.0"));
    let path = format!("/api/manage/assignments/{a}/progress");
    let (s, p) = env.send(&env.ada, Method::GET, &path, None).await;
    assert_eq!(s, StatusCode::OK, "{p}");
    let row = &p["people"][0];
    assert_eq!(row["status"], "chapters_missing", "{p}");
    assert_eq!(row["missing_chapters"], json!(["02-more"]), "{p}");
    let (_, v) = env.send(&lea, Method::GET, "/api/assigned", None).await;
    assert_eq!(v["assigned"].as_array().unwrap().len(), 1, "{v}");
    assert_eq!(v["assigned"][0]["id"], a.as_str(), "{v}");
    assert_eq!(v["assigned"][0]["status"], "chapters_missing", "{v}");
}

/// A course the check found belongs to the source's adder for
/// assignment too, under `--facilitator-course-scope own`.
#[tokio::test(flavor = "multi_thread")]
async fn check_found_course_assignable_by_source_adder_only() {
    let env = Env::with_scope(FacilitatorScope::Own);
    let fred = env.user("fred", &[UserRole::Learner, UserRole::Facilitator]);
    let lea = env.user("lea", &[UserRole::Learner]);
    serve_repo(&env.gh, PUBLIC, 'a', &[("greet", &at("greet", "1.0.0"))]);
    env.add_source(&env.fay, PUBLIC).await;
    env.check().await;
    let (_, r) = env
        .apply(
            &env.fay,
            json!({"courses": [{"course": "greet", "version": "1.0.0"}]}),
        )
        .await;
    assert_eq!(r["applied"][0]["to"], "1.0.0", "{r}");
    let body = json!({"course": "greet", "targets": [{"user": lea.id}]});
    let (s, v) = assign(&env, &fred, body.clone()).await;
    assert_eq!(s, StatusCode::FORBIDDEN, "{v}");
    let (s, v) = assign(&env, &env.fay, body).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
}

/// Removing a course ends its assignments, and the daily check never
/// brings the course (or them) back.
#[tokio::test(flavor = "multi_thread")]
async fn removed_course_assignments_stay_ended_through_the_check() {
    let env = Env::new();
    greet_imported(&env).await;
    let lea = env.user("lea", &[UserRole::Learner]);
    let body = json!({"course": "greet", "targets": [{"user": lea.id}]});
    let (s, v) = assign(&env, &env.ada, body).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let (s, v) = env
        .send(&env.ada, Method::DELETE, "/api/manage/courses/greet", None)
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert!(env.store().assignments(Some("greet")).unwrap().is_empty());
    serve_repo(&env.gh, PUBLIC, 'c', &[("greet", &at("greet", "1.1.0"))]);
    env.check().await;
    let (_, r) = env.apply(&env.ada, json!({"all": true})).await;
    assert_eq!(r["applied"], json!([]), "{r}");
    let c = env.store().course("greet").unwrap().unwrap();
    assert_eq!(c.state, trainer::courses::CourseState::Removed);
    assert!(env.store().assignments(Some("greet")).unwrap().is_empty());
    let (_, v) = env.send(&lea, Method::GET, "/api/assigned", None).await;
    assert_eq!(v["assigned"], json!([]), "{v}");
}
