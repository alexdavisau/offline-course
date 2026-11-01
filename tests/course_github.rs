//! Plan 2e Task 5: GitHub course sources, their write-only tokens, and the
//! TLS client.
//!
//! No test here reaches the network. The fetch tests run over two plain
//! HTTP stubs that answer as `api.github.com` and `codeload.github.com`
//! (`support/github.rs`), dialled by host name through a test connector
//! (E12). The TLS tests run the real connector against a `tokio-rustls`
//! stub holding the committed test-only certificate
//! (`tests/fixtures_courses/tls/`, trusted by nothing but these tests).
//! The two `live_*` tests are `#[ignore]`d: they reach github.com and read
//! the private repository's token from `TRAINER_GITHUB_TOKEN_TRAINERSAURUS_PRIVATE`.

#[path = "support/github.rs"]
mod github_stub;
#[path = "support/routes.rs"]
mod routes;
#[path = "support/zips.rs"]
mod zips;

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use github_stub::*;
use http_body_util::BodyExt;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use serde_json::{json, Value};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tower::ServiceExt;
use trainer::accounts::{ManualClock, SystemClock, User, UserRole};
use trainer::courses::github::{
    self, GithubHooks, Repo, SourceError, API_HOST, API_VERSION, REJECTED, UNREACHABLE,
    USER_AGENT_VALUE, WRONG_HOST,
};
use trainer::courses::https::{Connector, TlsConnector};
use trainer::courses::policy::FacilitatorScope;
use trainer::courses::secrets::SecretStore;
use trainer::courses::vet::ANOTHER_IMPORT;
use trainer::courses::vet::{Job, JobState, Outcome};
use trainer::courses::{CourseStore, Origin};
use trainer::server::{ServerConfig, ServerHooks};
use trainer::web::auth::SESSION_COOKIE;
use trainer::web::roles::COURSE_ROUTES;
use trainer::web::{app, AppState, LibrarySource, SharedModules};
use zips::*;

const HOST: &str = "192.168.1.22:8747";
const ORIGIN: &str = "http://192.168.1.22:8747";
const SOURCES: &str = "/api/manage/sources";
/// A token planted to be looked for everywhere it must not be.
const TOKEN: &str = "github_pat_PLANTEDTOKEN11AAAA_0123456789abcdefghij";
const OWNER: &str = "alexdavisau";
const PUBLIC: &str = "trainersaurus";
const PRIVATE: &str = "trainersaurus-private";

struct Env {
    _tmp: tempfile::TempDir,
    data: PathBuf,
    state: AppState,
    app: Router,
    log: Arc<Mutex<Vec<String>>>,
    gh: FakeGithub,
    ada: User,
    fay: User,
}

impl Env {
    fn new() -> Self {
        Self::with_hooks(|_| {})
    }

    /// A server whose GitHub is the fake, its hooks changed by `tune`.
    fn with_hooks(tune: impl FnOnce(&mut GithubHooks)) -> Self {
        let gh = FakeGithub::new();
        let mut hooks = gh.hooks();
        tune(&mut hooks);
        Self::build(gh, hooks)
    }

    fn build(gh: FakeGithub, github: GithubHooks) -> Self {
        Self::build_with(gh, github, FacilitatorScope::default())
    }

    /// A server with the fake GitHub whose facilitators manage by `scope`.
    fn with_scope(scope: FacilitatorScope) -> Self {
        let gh = FakeGithub::new();
        let hooks = gh.hooks();
        Self::build_with(gh, hooks, scope)
    }

    fn build_with(gh: FakeGithub, github: GithubHooks, scope: FacilitatorScope) -> Self {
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
        let hooks = ServerHooks {
            clock: Arc::new(ManualClock::new(SystemTime::now())),
            log: Arc::new(move |line| sink.lock().unwrap().push(line)),
            github,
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

    /// One request; its status and its whole answer (headers and body)
    /// as text, and the body as JSON when it is JSON.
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

    async fn json(
        &self,
        user: &User,
        method: Method,
        path: &str,
        body: Value,
    ) -> (StatusCode, Value) {
        let (s, v, _) = self
            .raw(
                Some(user),
                method,
                path,
                Some("application/json"),
                body.to_string().into_bytes(),
            )
            .await;
        (s, v)
    }

    async fn send(&self, user: &User, method: Method, path: &str) -> (StatusCode, Value) {
        let (s, v, _) = self.raw(Some(user), method, path, None, Vec::new()).await;
        (s, v)
    }

    /// Adds `owner/repo` as `user`; its id.
    async fn add_source(&self, user: &User, repo: &str) -> String {
        let (status, v) = self
            .json(
                user,
                Method::POST,
                SOURCES,
                json!({ "repo": format!("{OWNER}/{repo}") }),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED, "{v}");
        v["source"]["id"].as_str().unwrap().to_string()
    }

    async fn set_secret(&self, user: &User, src: &str, token: &str) -> (StatusCode, Value) {
        let (s, v, _) = self
            .raw(
                Some(user),
                Method::PUT,
                &format!("{SOURCES}/{src}/secret"),
                Some("text/plain"),
                token.as_bytes().to_vec(),
            )
            .await;
        (s, v)
    }

    async fn import(&self, user: &User, src: &str) -> (StatusCode, Value) {
        self.send(user, Method::POST, &format!("{SOURCES}/{src}/import"))
            .await
    }

    /// Imports from `src` and waits for the job.
    async fn import_done(&self, user: &User, src: &str) -> Job {
        let (status, v) = self.import(user, src).await;
        assert_eq!(status, StatusCode::ACCEPTED, "{v}");
        let job = v["job"].as_str().unwrap();
        let done = self.server().jobs.wait(job).await.unwrap();
        assert_eq!(done.state, JobState::Done, "{done:#?}");
        done
    }

    fn lines(&self) -> Vec<String> {
        self.log.lock().unwrap().clone()
    }

    /// Every `cm_log` row, as text.
    fn rows(&self) -> Vec<String> {
        let c = rusqlite::Connection::open(self.data.join("progress.db")).unwrap();
        let mut s = c
            .prepare(
                "SELECT seq, at, coalesce(actor_user_id, ''), action, coalesce(course_id, ''), \
                 coalesce(source_id, ''), outcome, data_json FROM cm_log ORDER BY seq",
            )
            .unwrap();
        s.query_map([], |r| {
            Ok(format!(
                "{} {} {} {} {} {} {} {}",
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, String>(6)?,
                r.get::<_, String>(7)?
            ))
        })
        .unwrap()
        .map(Result::unwrap)
        .collect()
    }

    /// Every `cm_sources` row, as text.
    fn source_rows(&self) -> Vec<String> {
        let c = rusqlite::Connection::open(self.data.join("progress.db")).unwrap();
        let mut s = c
            .prepare(
                "SELECT id, owner, repo, coalesce(ref, ''), coalesce(path, ''), \
                 coalesce(last_commit, ''), coalesce(last_result_json, '') FROM cm_sources",
            )
            .unwrap();
        s.query_map([], |r| {
            let cols: Vec<String> = (0..7).map(|i| r.get(i).unwrap()).collect();
            Ok(cols.join(" "))
        })
        .unwrap()
        .map(Result::unwrap)
        .collect()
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

/// The public fake repository holding `greet`.
fn public_repo(gh: &FakeGithub) -> String {
    let sha = sha('a');
    let zip = zipball(OWNER, PUBLIC, &sha, &[("greet", &course("greet"))], &[]);
    gh.add(FakeRepo {
        owner: OWNER.into(),
        repo: PUBLIC.into(),
        token: None,
        sha: sha.clone(),
        zip,
    });
    sha
}

/// The private fake repository holding `notes`, wanting [`TOKEN`].
fn private_repo(gh: &FakeGithub) -> String {
    let sha = sha('b');
    let zip = zipball(OWNER, PRIVATE, &sha, &[("notes", &course("notes"))], &[]);
    gh.add(FakeRepo {
        owner: OWNER.into(),
        repo: PRIVATE.into(),
        token: Some(TOKEN.into()),
        sha: sha.clone(),
        zip,
    });
    sha
}

fn outcome(job: &Job) -> Outcome {
    job.report.courses[0].outcome
}

// ------------------------------------------------------------- fetching

#[tokio::test(flavor = "multi_thread")]
async fn public_source_imports_through_zipball() {
    let env = Env::new();
    let sha = public_repo(&env.gh);
    let src = env.add_source(&env.fay, PUBLIC).await;
    let job = env.import_done(&env.fay, &src).await;
    assert_eq!(outcome(&job), Outcome::Installed, "{job:#?}");
    assert_eq!(env.loaded("greet").as_deref(), Some("1.0.0"));
    // The wrapper's README is outside every course folder.
    assert!(
        job.report
            .skipped_files
            .iter()
            .any(|f| f.ends_with("README.md")),
        "{:?}",
        job.report.skipped_files
    );
    // Recorded as from this source at this commit.
    let store = trainer::courses::swap::course_store(&env.state).unwrap();
    let v = &store.versions("greet").unwrap()[0];
    assert_eq!(
        v.origin,
        Origin::Source {
            source: src.clone(),
            commit: sha.clone()
        }
    );
    assert_eq!(
        store.course("greet").unwrap().unwrap().source_id.as_deref(),
        Some(src.as_str())
    );
    // One resolve and one zipball at the API host, one download at codeload.
    let targets: Vec<(String, String)> = env
        .gh
        .seen()
        .into_iter()
        .map(|s| (s.stub, s.target))
        .collect();
    assert_eq!(
        targets,
        vec![
            (
                API_HOST.into(),
                format!("/repos/{OWNER}/{PUBLIC}/commits/HEAD")
            ),
            (
                API_HOST.into(),
                format!("/repos/{OWNER}/{PUBLIC}/zipball/{sha}")
            ),
            (
                "codeload.github.com".into(),
                format!("/{OWNER}/{PUBLIC}/legacy.zip/{sha}")
            ),
        ]
    );
    let resolve = &env.gh.seen()[0];
    assert_eq!(resolve.header("accept"), Some("application/vnd.github.sha"));
    // No token is set, so none is sent.
    assert!(env
        .gh
        .seen()
        .iter()
        .all(|s| s.header("authorization").is_none()));
    // The list shows the check.
    let (_, list) = env.send(&env.ada, Method::GET, SOURCES).await;
    let s = &list["sources"][0];
    assert_eq!(s["last_commit"], json!(sha));
    assert_eq!(s["last_result"]["ok"], json!(true));
    assert_eq!(s["courses"], json!([{"id": "greet", "removed": false}]));
    assert_eq!(s["secret"]["set"], json!(false));
}

#[tokio::test(flavor = "multi_thread")]
async fn private_source_sends_token_only_to_api_host() {
    let env = Env::new();
    private_repo(&env.gh);
    let src = env.add_source(&env.ada, PRIVATE).await;
    // Without the token GitHub answers 404: a clear refusal, nothing fetched.
    let (status, v) = env.import(&env.ada, &src).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert_eq!(v["error"], REJECTED);
    let (status, v) = env.set_secret(&env.ada, &src, TOKEN).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let job = env.import_done(&env.ada, &src).await;
    assert_eq!(outcome(&job), Outcome::Installed, "{job:#?}");
    assert_eq!(env.loaded("notes").as_deref(), Some("1.0.0"));
    let seen = env.gh.seen();
    let api: Vec<&Seen> = seen.iter().filter(|s| s.stub == API_HOST).collect();
    let codeload: Vec<&Seen> = seen.iter().filter(|s| s.stub != API_HOST).collect();
    assert_eq!((api.len(), codeload.len()), (3, 1), "{seen:#?}");
    let bearer = format!("Bearer {TOKEN}");
    // The two requests after the token was set carry it, in Authorization.
    for s in &api[1..] {
        assert_eq!(s.header("authorization"), Some(bearer.as_str()), "{s:?}");
    }
    // Codeload gets the redirect's own query token, never ours.
    assert!(codeload[0]
        .target
        .ends_with(&format!("?token={CODELOAD_QUERY_TOKEN}")));
    assert!(!format!("{:?}", codeload[0]).contains(TOKEN));
}

#[tokio::test(flavor = "multi_thread")]
async fn token_not_forwarded_on_redirect() {
    let env = Env::new();
    private_repo(&env.gh);
    let src = env.add_source(&env.ada, PRIVATE).await;
    env.set_secret(&env.ada, &src, TOKEN).await;
    env.import_done(&env.ada, &src).await;
    let codeload: Vec<Seen> = env
        .gh
        .seen()
        .into_iter()
        .filter(|s| s.stub != API_HOST)
        .collect();
    assert_eq!(codeload.len(), 1);
    for s in &codeload {
        assert!(
            s.headers
                .iter()
                .all(|(k, v)| !k.eq_ignore_ascii_case("authorization") && !v.contains(TOKEN)),
            "{s:#?}"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn only_github_hosts_contacted() {
    // A clean fetch asks the connector for the two GitHub hosts only.
    let env = Env::new();
    public_repo(&env.gh);
    let src = env.add_source(&env.ada, PUBLIC).await;
    env.import_done(&env.ada, &src).await;
    assert_eq!(
        env.gh.asked(),
        vec![API_HOST, API_HOST, "codeload.github.com"]
    );

    // A redirect anywhere else is refused before anything connects there.
    for location in [
        "https://evil.example/alexdavisau/trainersaurus/legacy.zip/x",
        "http://codeload.github.com/alexdavisau/trainersaurus/legacy.zip/x",
        "https://codeload.github.com.evil.example/x",
        "https://codeload.github.com:8443/x",
        "https://user@codeload.github.com/x",
        "/relative/path",
    ] {
        let env = Env::new();
        public_repo(&env.gh);
        env.gh.set(|o| o.location = Some(location.to_string()));
        let src = env.add_source(&env.ada, PUBLIC).await;
        let (status, v) = env.import(&env.ada, &src).await;
        assert_eq!(status, StatusCode::BAD_GATEWAY, "{location}: {v}");
        assert_eq!(v["error"], WRONG_HOST, "{location}");
        assert_eq!(env.gh.asked(), vec![API_HOST, API_HOST], "{location}");
        assert!(env.loaded("greet").is_none());
    }

    // A second redirect, from codeload, is refused too.
    let env = Env::new();
    public_repo(&env.gh);
    env.gh.set(|o| {
        o.codeload =
            Some(Reply::new(302, "").header("Location", "https://codeload.github.com/elsewhere"))
    });
    let src = env.add_source(&env.ada, PUBLIC).await;
    let (status, v) = env.import(&env.ada, &src).await;
    assert_eq!(
        (status, v["error"].clone()),
        (StatusCode::BAD_GATEWAY, json!(WRONG_HOST))
    );
    assert_eq!(env.gh.codeload.seen.lock().unwrap().len(), 1);

    // And the client itself refuses any other host, whatever asks.
    let gh = FakeGithub::new();
    let hooks = gh.hooks();
    let repo = Repo {
        owner: OWNER,
        repo: PUBLIC,
        git_ref: None,
    };
    let e = github::zipball(&hooks, repo, "not a sha", None)
        .await
        .unwrap_err();
    assert_eq!(e, SourceError::Unexpected);
    assert!(gh.asked().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn github_requests_send_user_agent() {
    let env = Env::new();
    private_repo(&env.gh);
    let src = env.add_source(&env.ada, PRIVATE).await;
    env.set_secret(&env.ada, &src, TOKEN).await;
    env.import_done(&env.ada, &src).await;
    let seen = env.gh.seen();
    assert_eq!(seen.len(), 3);
    assert!(USER_AGENT_VALUE.starts_with("trainer/"));
    for s in &seen {
        assert_eq!(s.header("user-agent"), Some(USER_AGENT_VALUE), "{s:?}");
        assert_eq!(s.header("x-github-api-version"), Some(API_VERSION), "{s:?}");
        assert_eq!(s.method, "GET");
    }
    assert_eq!(
        USER_AGENT_VALUE,
        format!("trainer/{}", env!("CARGO_PKG_VERSION"))
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn zipball_over_the_cap_refused() {
    let env = Env::with_hooks(|h| h.max_zipball = 512);
    public_repo(&env.gh);
    let src = env.add_source(&env.ada, PUBLIC).await;
    let (status, v) = env.import(&env.ada, &src).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert_eq!(v["error"], github::TOO_LARGE);
    assert!(env.loaded("greet").is_none());
    // The production cap is the package cap.
    assert_eq!(
        GithubHooks::default().max_zipball,
        trainer::courses::package::MAX_PACKAGE_BYTES
    );
    assert_eq!(GithubHooks::default().connect_timeout.as_secs(), 30);
    assert_eq!(GithubHooks::default().total_timeout.as_secs(), 120);
}

#[tokio::test(flavor = "multi_thread")]
async fn github_zipball_with_a_symlink_refused() {
    let env = Env::new();
    let sha = sha('c');
    let zip = zipball(
        OWNER,
        PUBLIC,
        &sha,
        &[("greet", &course("greet"))],
        &[Entry::Link(
            "modules/greet/01-basics/link.txt",
            "../../../../etc/passwd",
        )],
    );
    env.gh.add(FakeRepo {
        owner: OWNER.into(),
        repo: PUBLIC.into(),
        token: None,
        sha,
        zip,
    });
    let src = env.add_source(&env.ada, PUBLIC).await;
    let (status, v) = env.import(&env.ada, &src).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    let diags = v["diagnostics"].to_string();
    assert!(
        diags.contains("link.txt") && diags.contains("symbolic link"),
        "{diags}"
    );
    assert!(env.loaded("greet").is_none());
    let store = trainer::courses::swap::course_store(&env.state).unwrap();
    assert!(store.course("greet").unwrap().is_none());
    assert!(!env.data.join("courses/greet").exists());
}

// -------------------------------------------------------------- errors

#[tokio::test(flavor = "multi_thread")]
async fn bad_token_is_a_clear_error() {
    let env = Env::new();
    private_repo(&env.gh);
    let src = env.add_source(&env.ada, PRIVATE).await;
    env.set_secret(&env.ada, &src, "github_pat_WRONG").await;
    let (status, v) = env.import(&env.ada, &src).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert_eq!(v, json!({ "error": "token rejected or repo not found" }));
    // The source shows the failed check; nothing was downloaded.
    let (_, list) = env.send(&env.ada, Method::GET, SOURCES).await;
    let s = &list["sources"][0];
    assert_eq!(s["last_result"]["ok"], json!(false));
    assert_eq!(s["last_result"]["error"], json!(REJECTED));
    assert_eq!(s["last_commit"], Value::Null);
    assert!(env.gh.codeload.seen.lock().unwrap().is_empty());
    // A 401 and a plain 403 read the same.
    for status in [401, 403] {
        env.gh.set(|o| o.api = Some(Reply::new(status, "{}")));
        let (s, v) = env.import(&env.ada, &src).await;
        assert_eq!(
            (s, v["error"].clone()),
            (StatusCode::UNPROCESSABLE_ENTITY, json!(REJECTED))
        );
    }
    // A ref that names nothing (422) says so.
    env.gh.set(|o| o.api = Some(Reply::new(422, "{}")));
    let (s, v) = env.import(&env.ada, &src).await;
    assert_eq!(
        (s, v["error"].clone()),
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            json!(github::REF_NOT_FOUND)
        )
    );
    // GitHub down (5xx) or gone (no stub) is unreachable.
    env.gh.set(|o| o.api = Some(Reply::new(503, "{}")));
    let (s, v) = env.import(&env.ada, &src).await;
    assert_eq!(
        (s, v["error"].clone()),
        (StatusCode::BAD_GATEWAY, json!(UNREACHABLE))
    );
    let gone = Env::build(
        FakeGithub::new(),
        GithubHooks::with_connector(Arc::new(StubConnector {
            map: Default::default(),
            asked: Default::default(),
        })),
    );
    let src = gone.add_source(&gone.ada, PUBLIC).await;
    let (s, v) = gone.import(&gone.ada, &src).await;
    assert_eq!(
        (s, v["error"].clone()),
        (StatusCode::BAD_GATEWAY, json!(UNREACHABLE))
    );
    // An answer that isn't a SHA is unexpected, not a commit.
    env.gh.set(|o| o.api = Some(Reply::new(200, "<html>")));
    let src = env.add_source(&env.ada, PUBLIC).await;
    let (s, v) = env.import(&env.ada, &src).await;
    assert_eq!(
        (s, v["error"].clone()),
        (StatusCode::BAD_GATEWAY, json!(github::UNEXPECTED))
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn rate_limit_reported_with_reset_time() {
    let env = Env::new();
    public_repo(&env.gh);
    let src = env.add_source(&env.ada, PUBLIC).await;
    env.gh.set(|o| {
        o.api = Some(
            Reply::new(403, r#"{"message":"API rate limit exceeded"}"#)
                .header("x-ratelimit-remaining", "0")
                .header("x-ratelimit-reset", "1792540800"),
        )
    });
    let (status, v) = env.import(&env.ada, &src).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "{v}");
    assert_eq!(v, json!({ "error": "rate limited", "reset": 1792540800 }));
    let (_, list) = env.send(&env.ada, Method::GET, SOURCES).await;
    assert_eq!(
        list["sources"][0]["last_result"]["reset"],
        json!(1792540800)
    );
    // A secondary limit (429, no reset) is a rate limit too.
    env.gh
        .set(|o| o.api = Some(Reply::new(429, "{}").header("retry-after", "60")));
    let (status, v) = env.import(&env.ada, &src).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(v, json!({ "error": "rate limited", "reset": null }));
}

#[tokio::test(flavor = "multi_thread")]
async fn source_ref_and_path_validated() {
    let env = Env::new();
    for body in [
        json!({ "repo": "alexdavisau" }),
        json!({ "repo": "a/b/c" }),
        json!({ "repo": "../x" }),
        json!({ "repo": "a/.." }),
        json!({ "repo": "a/b..c" }),
        json!({ "repo": "a b/c" }),
        json!({ "repo": "a/c?x=1" }),
        json!({ "repo": "/c" }),
        json!({ "repo": "a/" }),
        json!({ "repo": "a/b", "ref": "x..y" }),
        json!({ "repo": "a/b", "ref": "a;b" }),
        json!({ "repo": "a/b", "ref": "/main" }),
        json!({ "repo": "a/b", "ref": "main/" }),
        json!({ "repo": "a/b", "ref": "a//b" }),
        json!({ "repo": "a/b", "ref": "main?x" }),
        json!({ "repo": "a/b", "path": "/abs" }),
        json!({ "repo": "a/b", "path": "../x" }),
        json!({ "repo": "a/b", "path": "a/../b" }),
        json!({ "repo": "a/b", "path": "a//b" }),
        json!({ "repo": "a/b", "path": "a\\b" }),
        json!({ "repo": "a/b", "path": "./a" }),
        json!({ "repo": "a/b", "path": "c:/x" }),
        // `.` parts (review M1), and git's rule that no ref part starts with `.`.
        json!({ "repo": "./x" }),
        json!({ "repo": "x/." }),
        json!({ "repo": "a/b", "ref": "." }),
        json!({ "repo": "a/b", "ref": "a/./b" }),
        json!({ "repo": "a/b", "ref": "release/." }),
        json!({ "repo": "a/b", "ref": ".hidden" }),
        json!({ "repo": "a/b", "ref": "a/.b" }),
    ] {
        let (status, v) = env
            .json(&env.ada, Method::POST, SOURCES, body.clone())
            .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}: {v}");
    }
    // An unknown field is refused, not ignored.
    let (status, _) = env
        .json(
            &env.ada,
            Method::POST,
            SOURCES,
            json!({ "repo": "a/b", "url": "x" }),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(env.source_rows().is_empty());
    // Plain ones are kept as given (a trailing `/` on the folder dropped).
    let (status, v) = env
        .json(
            &env.ada,
            Method::POST,
            SOURCES,
            json!({ "repo": "Alex.Davis_AU/trainer-lib.v2", "ref": "feature/new-course", "path": "courses/intro/" }),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{v}");
    let s = &v["source"];
    assert_eq!(s["repo"], "Alex.Davis_AU/trainer-lib.v2");
    assert_eq!(s["ref"], "feature/new-course");
    assert_eq!(s["path"], "courses/intro");
    // The same repository, ref and folder twice (any case) is a conflict.
    let (status, _) = env
        .json(
            &env.ada,
            Method::POST,
            SOURCES,
            json!({ "repo": "alex.davis_au/TRAINER-LIB.V2", "ref": "feature/new-course", "path": "courses/intro" }),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT);
    // The ref and folder are what is fetched and read.
    let id = s["id"].as_str().unwrap().to_string();
    let sha = sha('d');
    // `greet` under courses/intro/greet/, nothing under modules/.
    let prefix = format!(
        "Alex.Davis_AU-trainer-lib.v2-{}/courses/intro/greet/",
        &sha[..7]
    );
    let zip_with = zip_courses(&[(prefix.as_str(), &course("greet"))], &[]);
    env.gh.add(FakeRepo {
        owner: "Alex.Davis_AU".into(),
        repo: "trainer-lib.v2".into(),
        token: None,
        sha: sha.clone(),
        zip: zip_with,
    });
    let job = env.import_done(&env.ada, &id).await;
    assert_eq!(outcome(&job), Outcome::Installed, "{job:#?}");
    assert_eq!(
        env.gh.seen()[0].target,
        "/repos/Alex.Davis_AU/trainer-lib.v2/commits/feature/new-course"
    );
    // A `{src}` that can't be an id is simply not found.
    for bad in ["..", "x", "ABCDEF012345", "abcdef01234g"] {
        let (status, _) = env
            .send(&env.ada, Method::POST, &format!("{SOURCES}/{bad}/import"))
            .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{bad}");
    }
}

// --------------------------------------------------------------- secrets

#[tokio::test(flavor = "multi_thread")]
async fn secret_is_write_only_and_owner_only() {
    let env = Env::new();
    let src = env.add_source(&env.fay, PRIVATE).await;
    let (status, v) = env.set_secret(&env.fay, &src, &format!("{TOKEN}\n")).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["secret"]["set"], json!(true));
    assert_eq!(v["secret"]["set_by"], json!("fay"));
    assert!(v["secret"]["set_at"].as_i64().unwrap() > 0);
    assert_eq!(v["secret"].as_object().unwrap().len(), 3, "{v}");
    // Kept as one owner-only file, less the trailing newline.
    let file = env.data.join(format!("secrets/source-{src}"));
    assert_eq!(std::fs::read_to_string(&file).unwrap(), TOKEN);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&file).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }
    let secrets = SecretStore::open(&env.data).unwrap();
    assert_eq!(
        secrets
            .get(&format!("source-{src}"))
            .unwrap()
            .unwrap()
            .expose(),
        TOKEN
    );
    // Bodies refused: empty, too long, not a header value.
    for bad in [
        String::new(),
        "x".repeat(256),
        "has space".into(),
        "tab\there".into(),
        "é".into(),
    ] {
        let (status, v) = env.set_secret(&env.fay, &src, &bad).await;
        assert!(
            [
                StatusCode::UNPROCESSABLE_ENTITY,
                StatusCode::PAYLOAD_TOO_LARGE
            ]
            .contains(&status),
            "{bad:?}: {status} {v}"
        );
        assert!(!v.to_string().contains(&bad) || bad.is_empty(), "{v}");
    }
    let (status, _) = env.set_secret(&env.fay, &src, &"x".repeat(255)).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = env.set_secret(&env.fay, &src, &"x".repeat(10_000)).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    // Cleared: unset, and its files gone.
    let (status, v) = env
        .send(&env.fay, Method::DELETE, &format!("{SOURCES}/{src}/secret"))
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(
        v["secret"],
        json!({"set": false, "set_at": null, "set_by": null})
    );
    assert!(!file.exists());
    // A learner can't reach it at all.
    let sam = env.user("sam", &[UserRole::Learner]);
    let (status, _) = env.set_secret(&sam, &src, TOKEN).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert!(!file.exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn removing_a_source_with_courses_refused_and_clears_its_token() {
    let env = Env::new();
    public_repo(&env.gh);
    let src = env.add_source(&env.ada, PUBLIC).await;
    env.set_secret(&env.ada, &src, TOKEN).await;
    env.import_done(&env.ada, &src).await;
    let path = format!("{SOURCES}/{src}");
    let (status, v) = env.send(&env.ada, Method::DELETE, &path).await;
    assert_eq!(status, StatusCode::CONFLICT, "{v}");
    assert!(v["error"].as_str().unwrap().contains("greet"), "{v}");
    let (status, _) = env
        .send(&env.ada, Method::DELETE, "/api/manage/courses/greet")
        .await;
    assert_eq!(status, StatusCode::OK);
    let (status, v) = env.send(&env.ada, Method::DELETE, &path).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    // Gone from the list (the row stays, marked removed: review M4).
    let (_, list) = env.send(&env.ada, Method::GET, SOURCES).await;
    assert_eq!(list["sources"], json!([]));
    assert!(!env.data.join(format!("secrets/source-{src}")).exists());
    let (status, _) = env.send(&env.ada, Method::DELETE, &path).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

/// `path` with its parameters filled in.
fn concrete(path: &str, src: &str, job: &str) -> String {
    path.replace("{*name}", "main.py")
        .replace("{name}", "brand")
        .replace("{file}", "brand.woff2")
        .replace("{id}", "greet")
        .replace("{key}", "hello")
        .replace("{team}", "x")
        .replace("{user}", "x")
        .replace("{award}", "x")
        .replace("{job}", job)
        .replace("{src}", src)
}

#[tokio::test(flavor = "multi_thread")]
async fn secret_never_returned_by_any_route() {
    let env = Env::new();
    public_repo(&env.gh);
    let src = env.add_source(&env.ada, PUBLIC).await;
    env.set_secret(&env.ada, &src, TOKEN).await;
    let (_, v) = env.import(&env.ada, &src).await;
    let job = v["job"].as_str().unwrap().to_string();
    env.server().jobs.wait(&job).await.unwrap();
    let mut answers = Vec::new();
    // Every GET either role registers, learner routes included.
    for (method, path) in routes::ALL_ROUTES.iter().filter(|(m, _)| m == Method::GET) {
        let uri = concrete(path, &src, &job);
        for user in [&env.ada, &env.fay] {
            let (status, _, text) = env
                .raw(Some(user), method.clone(), &uri, None, Vec::new())
                .await;
            answers.push((format!("{method} {uri} {status}"), text));
        }
    }
    // Every course route, mutations too, with real bodies; the secret is
    // set again (its answer mustn't echo it), the source removed last.
    let mut course_routes: Vec<_> = COURSE_ROUTES.iter().collect();
    course_routes.sort_by_key(|(m, p)| {
        (
            *p == "/api/manage/sources/{src}" && *m == Method::DELETE,
            p.contains("/courses/{id}") && *m == Method::DELETE,
        )
    });
    for (method, path) in course_routes {
        let uri = concrete(path, &src, &job);
        let (ct, body): (Option<&str>, Vec<u8>) = match (method.as_str(), *path) {
            ("POST", "/api/manage/sources") => (
                Some("application/json"),
                json!({ "repo": format!("{OWNER}/{PRIVATE}") })
                    .to_string()
                    .into_bytes(),
            ),
            ("PUT", _) => (Some("text/plain"), TOKEN.as_bytes().to_vec()),
            ("POST", "/api/manage/courses/upload") => (
                Some("application/zip"),
                zip_course("notes/", &course("notes")),
            ),
            ("POST", "/api/manage/courses/{id}/activate") => (
                Some("application/json"),
                json!({ "version": "1.0.0" }).to_string().into_bytes(),
            ),
            _ => (None, Vec::new()),
        };
        let (status, v, text) = env
            .raw(Some(&env.ada), method.clone(), &uri, ct, body)
            .await;
        if let Some(j) = v["job"].as_str() {
            env.server().jobs.wait(j).await;
        }
        answers.push((format!("{method} {uri} {status}"), text));
    }
    assert!(answers.len() > 40, "{}", answers.len());
    for (what, text) in &answers {
        assert!(!text.contains(TOKEN), "{what} returned the token");
        assert!(
            !text.contains("PLANTEDTOKEN"),
            "{what} returned part of the token"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn secret_never_in_logs_errors_or_audit() {
    const WRONG: &str = "github_pat_PLANTEDWRONG22BBBB_9876543210zyxwvu";
    let env = Env::new();
    private_repo(&env.gh);
    let src = env.add_source(&env.fay, PRIVATE).await;
    let mut bodies = Vec::new();
    // A good import, then every failure: a wrong token, a rate limit, a
    // redirect to another host, codeload failing, a dry run.
    env.set_secret(&env.fay, &src, TOKEN).await;
    env.import_done(&env.fay, &src).await;
    let (_, v) = env
        .send(
            &env.fay,
            Method::POST,
            &format!("{SOURCES}/{src}/import?dry_run=true"),
        )
        .await;
    if let Some(j) = v["job"].as_str() {
        env.server().jobs.wait(j).await;
    }
    bodies.push(v.to_string());
    type Tweak = Box<dyn Fn(&mut Overrides)>;
    let overrides: Vec<Tweak> = vec![
        Box::new(|o| {
            o.api = Some(
                Reply::new(403, "{}")
                    .header("x-ratelimit-remaining", "0")
                    .header("x-ratelimit-reset", "1792540800"),
            )
        }),
        Box::new(|o| {
            o.api = None;
            o.location = Some(format!("https://evil.example/x?token={TOKEN}"));
        }),
        Box::new(|o| {
            o.location = None;
            o.codeload = Some(Reply::new(500, "{}"));
        }),
    ];
    for set in overrides {
        env.gh.set(|o| set(o));
        let (_, v) = env.import(&env.fay, &src).await;
        bodies.push(v.to_string());
    }
    env.gh.set(|o| o.codeload = None);
    env.set_secret(&env.fay, &src, WRONG).await;
    let (_, v) = env.import(&env.fay, &src).await;
    bodies.push(v.to_string());
    env.send(&env.fay, Method::DELETE, &format!("{SOURCES}/{src}/secret"))
        .await;

    let jobs: Vec<String> = env
        .server()
        .jobs
        .list()
        .iter()
        .map(|j| serde_json::to_string(j).unwrap())
        .collect();
    let errors: Vec<String> = [
        SourceError::Rejected,
        SourceError::RefNotFound,
        SourceError::RateLimited { reset: Some(1) },
        SourceError::Unreachable,
        SourceError::TooLarge,
        SourceError::WrongHost,
        SourceError::Unexpected,
    ]
    .iter()
    .map(|e| format!("{e} {e:?} {}", e.to_json()))
    .collect();
    let url_with_query = regex::Regex::new(r#"https?://[^\s"']*\?"#).unwrap();
    let everything: Vec<(&str, Vec<String>)> = vec![
        ("log line", env.lines()),
        ("cm_log row", env.rows()),
        ("cm_sources row", env.source_rows()),
        ("job report", jobs),
        ("SourceError", errors),
        ("error body", bodies),
    ];
    let mut checked = 0;
    for (kind, texts) in &everything {
        for t in texts {
            checked += 1;
            for planted in [TOKEN, WRONG, CODELOAD_QUERY_TOKEN, "PLANTED"] {
                assert!(!t.contains(planted), "{kind} holds {planted}: {t}");
            }
            assert!(
                !url_with_query.is_match(t),
                "{kind} holds a URL with a query: {t}"
            );
        }
    }
    assert!(checked > 20, "{checked}");
    // The audit saw each step, by action, against the source.
    let rows = env.rows();
    for action in ["source_add", "secret_set", "source_import", "secret_clear"] {
        assert!(
            rows.iter()
                .any(|r| r.contains(&format!(" {action} ")) && r.contains(&src)),
            "{action}: {rows:#?}"
        );
    }
    assert!(env
        .lines()
        .iter()
        .any(|l| l.starts_with("courses: action secret_set ")
            && l.contains(&format!("actor {}", env.fay.id))));
}

// ------------------------------------------------------------------- TLS

const CA_PEM: &[u8] = include_bytes!("fixtures_courses/tls/test-only-ca.pem");
const LEAF_PEM: &[u8] = include_bytes!("fixtures_courses/tls/test-only-leaf.pem");
const LEAF_KEY_PEM: &[u8] = include_bytes!("fixtures_courses/tls/test-only-leaf-key.pem");

/// A `tokio-rustls` stub serving the test-only leaf certificate, which
/// answers every request with a SHA, recording what it got.
async fn tls_stub() -> (SocketAddr, Arc<Mutex<Vec<Seen>>>) {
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
                if let Some(s) = parse_head(API_HOST, &head) {
                    log.lock().unwrap().push(s);
                }
                let _ = tls.write_all(&render(&Reply::new(200, sha('e')))).await;
                let _ = tls.shutdown().await;
            });
        }
    });
    (addr, seen)
}

fn test_ca() -> Vec<CertificateDer<'static>> {
    CertificateDer::pem_slice_iter(CA_PEM)
        .map(Result::unwrap)
        .collect()
}

fn repo() -> Repo<'static> {
    Repo {
        owner: OWNER,
        repo: PUBLIC,
        git_ref: Some("main"),
    }
}

#[tokio::test]
async fn tls_connector_verifies_the_stub() {
    let (addr, seen) = tls_stub().await;
    let connector = TlsConnector::with_roots(test_ca())
        .unwrap()
        .resolving(API_HOST, addr);
    let hooks = GithubHooks::with_connector(Arc::new(connector));
    let got = github::resolve(&hooks, repo(), None).await;
    assert_eq!(got, Ok(sha('e')));
    let seen = seen.lock().unwrap();
    assert_eq!(seen.len(), 1);
    assert_eq!(
        seen[0].target,
        format!("/repos/{OWNER}/{PUBLIC}/commits/main")
    );
    assert_eq!(seen[0].header("host"), Some(API_HOST));
    assert_eq!(seen[0].header("user-agent"), Some(USER_AGENT_VALUE));
}

#[tokio::test]
async fn tls_connector_refuses_an_untrusted_cert() {
    let (addr, seen) = tls_stub().await;
    // The production trust store doesn't know the test-only CA.
    let connector = TlsConnector::webpki().resolving(API_HOST, addr);
    let hooks = GithubHooks::with_connector(Arc::new(connector));
    assert_eq!(
        github::resolve(&hooks, repo(), None).await,
        Err(SourceError::Unreachable)
    );
    // A trusted certificate for another name is refused too.
    let connector = TlsConnector::with_roots(test_ca())
        .unwrap()
        .resolving("example.com", addr);
    assert!(connector.connect("example.com", 443).await.is_err());
    // And the stub's own names work with the test CA.
    let connector = TlsConnector::with_roots(test_ca())
        .unwrap()
        .resolving("codeload.github.com", addr);
    assert!(connector.connect("codeload.github.com", 443).await.is_ok());
    // No request reached the stub's HTTP side over a refused handshake.
    assert!(seen.lock().unwrap().is_empty());
}

// ------------------------------------------------------------------ live

/// The private repository's token, from the environment; the live tests
/// fail (never skip) without it.
fn live_token() -> String {
    std::env::var("TRAINER_GITHUB_TOKEN_TRAINERSAURUS_PRIVATE").expect(
        "set TRAINER_GITHUB_TOKEN_TRAINERSAURUS_PRIVATE (from Infisical) to run the live tests",
    )
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "reaches github.com"]
async fn live_public_source_imports() {
    let env = Env::build(FakeGithub::new(), GithubHooks::default());
    let src = env.add_source(&env.ada, PUBLIC).await;
    let job = env.import_done(&env.ada, &src).await;
    assert_eq!(outcome(&job), Outcome::Installed, "{job:#?}");
    assert!(env.loaded("greet").is_some());
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "reaches github.com; needs TRAINER_GITHUB_TOKEN_TRAINERSAURUS_PRIVATE"]
async fn live_private_source_imports_with_its_token() {
    let token = live_token();
    let env = Env::build(FakeGithub::new(), GithubHooks::default());
    let src = env.add_source(&env.ada, PRIVATE).await;
    let (status, v) = env.import(&env.ada, &src).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert_eq!(v["error"], REJECTED);
    let (status, _) = env.set_secret(&env.ada, &src, &token).await;
    assert_eq!(status, StatusCode::OK);
    let job = env.import_done(&env.ada, &src).await;
    assert_eq!(outcome(&job), Outcome::Installed, "{job:#?}");
    assert!(env.loaded("notes").is_some());
    for text in [env.lines().join("\n"), env.rows().join("\n")] {
        assert!(!text.contains(&token));
    }
}

// ------------------------------------------------------- fix round 1

/// Waits (briefly polling) until `stall` holds `n` requests.
async fn until_held(stall: &Stall, n: usize) {
    for _ in 0..400 {
        if stall.entered() >= n {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    panic!("the stub never held {n} requests");
}

/// Review I1: the import slot is taken before GitHub is asked, so a second
/// import (or an upload) while one is fetching is refused at once, and
/// GitHub sees one request.
#[tokio::test(flavor = "multi_thread")]
async fn a_second_import_during_a_fetch_is_refused() {
    let env = Env::new();
    public_repo(&env.gh);
    private_repo(&env.gh);
    let a = env.add_source(&env.ada, PUBLIC).await;
    let b = env.add_source(&env.fay, PRIVATE).await;
    let stall = Arc::new(Stall::default());
    env.gh.set(|o| o.stall_api = Some(stall.clone()));
    let first = env.import(&env.ada, &a);
    let others = async {
        until_held(&stall, 1).await;
        let second = env.import(&env.fay, &b).await;
        let (upload, _, _) = env
            .raw(
                Some(&env.fay),
                Method::POST,
                "/api/manage/courses/upload",
                Some("application/zip"),
                zip_course("notes/", &course("notes")),
            )
            .await;
        let held = stall.entered();
        stall.release();
        (second, upload, held)
    };
    let ((status, v), ((s2, v2), upload, held)) = tokio::join!(first, others);
    assert_eq!(s2, StatusCode::CONFLICT, "{v2}");
    assert_eq!(v2["error"], ANOTHER_IMPORT);
    assert_eq!(upload, StatusCode::CONFLICT);
    // Only the first import reached GitHub while it held the slot.
    assert_eq!(held, 1);
    assert_eq!(status, StatusCode::ACCEPTED, "{v}");
    let done = env
        .server()
        .jobs
        .wait(v["job"].as_str().unwrap())
        .await
        .unwrap();
    assert_eq!(outcome(&done), Outcome::Installed);
    // Both refusals are audited; the slot is free again afterwards.
    let rows = env.rows();
    assert!(rows
        .iter()
        .any(|r| r.contains(" source_import ") && r.contains(&b) && r.contains(" refused ")));
    env.gh.set(|o| o.stall_api = None);
    // The slot is free: b now reaches GitHub (and is refused: no token).
    let (s, v) = env.import(&env.fay, &b).await;
    assert_eq!(
        (s, v["error"].clone()),
        (StatusCode::UNPROCESSABLE_ENTITY, json!(REJECTED))
    );
    // A fetch that fails gives the slot back too.
    env.gh.set(|o| o.api = Some(Reply::new(503, "{}")));
    let (s, _) = env.import(&env.ada, &a).await;
    assert_eq!(s, StatusCode::BAD_GATEWAY);
    env.gh.set(|o| o.api = None);
    let (s, v) = env.import(&env.ada, &a).await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
}

/// Review I2 and M7: under `own`, a facilitator can't touch another
/// person's source, import through it included (it uses their token);
/// under `all` (the default), they can.
#[tokio::test(flavor = "multi_thread")]
async fn source_scope_switch_both_ways() {
    for scope in [FacilitatorScope::Own, FacilitatorScope::All] {
        let env = Env::with_scope(scope);
        public_repo(&env.gh);
        let gus = env.user("gus", &[UserRole::Learner, UserRole::Facilitator]);
        let src = env.add_source(&env.fay, PUBLIC).await;
        env.set_secret(&env.fay, &src, TOKEN).await;
        let secret = format!("{SOURCES}/{src}/secret");
        let before = env.rows().len();
        let requests: Vec<(&str, Method, String)> = vec![
            ("secret_set", Method::PUT, secret.clone()),
            (
                "source_import",
                Method::POST,
                format!("{SOURCES}/{src}/import"),
            ),
            ("secret_clear", Method::DELETE, secret.clone()),
            ("source_remove", Method::DELETE, format!("{SOURCES}/{src}")),
        ];
        for (action, method, path) in requests {
            let (status, v, _) = if method == Method::PUT {
                env.raw(
                    Some(&gus),
                    method,
                    &path,
                    Some("text/plain"),
                    b"github_pat_gus".to_vec(),
                )
                .await
            } else {
                env.raw(Some(&gus), method, &path, None, Vec::new()).await
            };
            match scope {
                FacilitatorScope::Own => {
                    assert_eq!(status, StatusCode::FORBIDDEN, "{scope:?} {action}: {v}")
                }
                FacilitatorScope::All => {
                    assert!(status.is_success(), "{scope:?} {action}: {status} {v}");
                    if let Some(j) = v["job"].as_str() {
                        env.server().jobs.wait(j).await;
                    }
                    // Remove needs the imported course gone first.
                    if action == "secret_clear" {
                        env.send(&gus, Method::DELETE, "/api/manage/courses/greet")
                            .await;
                    }
                }
            }
        }
        let rows: Vec<String> = env.rows().split_off(before);
        if scope == FacilitatorScope::Own {
            // One `forbidden` row each, and nothing changed.
            for action in [
                "secret_set",
                "source_import",
                "secret_clear",
                "source_remove",
            ] {
                let n = rows
                    .iter()
                    .filter(|r| r.contains(&format!(" {action} ")) && r.contains(" forbidden "))
                    .count();
                assert_eq!(n, 1, "{action}: {rows:#?}");
            }
            assert_eq!(rows.len(), 4, "{rows:#?}");
            let secrets = SecretStore::open(&env.data).unwrap();
            assert_eq!(
                secrets
                    .get(&format!("source-{src}"))
                    .unwrap()
                    .unwrap()
                    .expose(),
                TOKEN
            );
            assert_eq!(env.source_rows().len(), 1);
            assert!(env.gh.seen().is_empty(), "{:#?}", env.gh.seen());
            // The source's owner and an admin still can.
            let (s, _) = env.import(&env.fay, &src).await;
            assert_eq!(s, StatusCode::ACCEPTED);
        } else {
            let (_, list) = env.send(&env.ada, Method::GET, SOURCES).await;
            assert_eq!(list["sources"], json!([]));
        }
    }
}

/// Review M2: a renamed or transferred repository is a clear, fixed
/// error, and the redirect to its new name is never followed.
#[tokio::test(flavor = "multi_thread")]
async fn moved_repository_is_a_clear_error() {
    let env = Env::new();
    public_repo(&env.gh);
    let src = env.add_source(&env.ada, PUBLIC).await;
    for status in [301, 302, 307, 308] {
        env.gh.set(|o| {
            o.api = Some(Reply::new(status, "").header(
                "Location",
                "https://api.github.com/repositories/123456/commits/HEAD",
            ))
        });
        let (s, v) = env.import(&env.ada, &src).await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{status}: {v}");
        assert_eq!(v, json!({ "error": github::MOVED }), "{status}");
    }
    assert_eq!(
        github::MOVED,
        "This repository has moved on GitHub; remove this source and add it again under its new name"
    );
    // The zipball step's move, to the API host, is the same error.
    env.gh.set(|o| {
        o.api = None;
        o.location = Some("https://api.github.com/repositories/123456/zipball/x".into());
    });
    let (s, v) = env.import(&env.ada, &src).await;
    assert_eq!(
        (s, v["error"].clone()),
        (StatusCode::UNPROCESSABLE_ENTITY, json!(github::MOVED))
    );
    // Nothing followed: every request went to the old name, none to codeload.
    let seen = env.gh.seen();
    assert!(seen.iter().all(|r| r.stub == API_HOST), "{seen:#?}");
    assert!(seen
        .iter()
        .all(|r| r.target.starts_with(&format!("/repos/{OWNER}/{PUBLIC}/"))));
}

/// Review M3: a source removed while an import from it is fetching
/// leaves no course pointing at it.
#[tokio::test(flavor = "multi_thread")]
async fn source_removed_mid_import_installs_nothing() {
    let env = Env::new();
    public_repo(&env.gh);
    let src = env.add_source(&env.ada, PUBLIC).await;
    let stall = Arc::new(Stall::default());
    env.gh.set(|o| o.stall_api = Some(stall.clone()));
    let import = env.import(&env.ada, &src);
    let remove = async {
        until_held(&stall, 1).await;
        let r = env
            .send(&env.fay, Method::DELETE, &format!("{SOURCES}/{src}"))
            .await;
        stall.release();
        r
    };
    let ((status, v), (removed, rv)) = tokio::join!(import, remove);
    assert_eq!(removed, StatusCode::OK, "{rv}");
    assert_eq!(status, StatusCode::ACCEPTED, "{v}");
    let job = env
        .server()
        .jobs
        .wait(v["job"].as_str().unwrap())
        .await
        .unwrap();
    assert_eq!(job.state, JobState::Done, "{job:#?}");
    let c = &job.report.courses[0];
    assert_eq!(c.outcome, Outcome::Refused, "{job:#?}");
    assert!(
        c.diagnostics
            .iter()
            .any(|d| d.contains("its source was removed")),
        "{:?}",
        c.diagnostics
    );
    let store = trainer::courses::swap::course_store(&env.state).unwrap();
    assert!(store.course("greet").unwrap().is_none());
    assert!(!env.data.join("courses/greet/1.0.0").exists());
    assert!(env.loaded("greet").is_none());
}

/// Review M4 (E30): re-adding a removed source brings the same source
/// back, so the courses removed with it can be imported (restored) again.
#[tokio::test(flavor = "multi_thread")]
async fn readding_a_removed_source_restores_its_courses() {
    let env = Env::new();
    public_repo(&env.gh);
    let src = env.add_source(&env.ada, PUBLIC).await;
    env.set_secret(&env.ada, &src, TOKEN).await;
    env.import_done(&env.ada, &src).await;
    env.send(&env.ada, Method::DELETE, "/api/manage/courses/greet")
        .await;
    let (s, _) = env
        .send(&env.ada, Method::DELETE, &format!("{SOURCES}/{src}"))
        .await;
    assert_eq!(s, StatusCode::OK);
    // A token file a failed clear left behind (re-review N1, N2).
    let secrets = SecretStore::open(&env.data).unwrap();
    secrets
        .set(
            &format!("source-{src}"),
            &trainer::courses::secrets::Secret::new(TOKEN),
            Some(&env.ada.id),
        )
        .unwrap();
    let (_, list) = env.send(&env.ada, Method::GET, SOURCES).await;
    assert_eq!(list["sources"], json!([]));
    // Same repository, ref and folder (any case): the same source again.
    let (s, v) = env
        .json(
            &env.fay,
            Method::POST,
            SOURCES,
            json!({ "repo": "AlexDavisAU/TrainerSaurus" }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert_eq!(v["source"]["id"], json!(src));
    assert_eq!(v["source"]["added_by"], json!("fay"));
    assert_eq!(
        v["source"]["courses"],
        json!([{"id": "greet", "removed": true}])
    );
    // It comes back with no token and no stale check (N1, N3).
    assert_eq!(v["source"]["secret"]["set"], json!(false), "{v}");
    assert!(!env.data.join(format!("secrets/source-{src}")).exists());
    for k in ["last_checked_at", "last_commit", "last_result"] {
        assert_eq!(v["source"][k], Value::Null, "{k}: {v}");
    }
    let seen_before = env.gh.seen().len();
    assert!(env
        .rows()
        .iter()
        .any(|r| r.contains(" source_add ") && r.contains(r#""restored":true"#)));
    let job = env.import_done(&env.fay, &src).await;
    assert_eq!(outcome(&job), Outcome::Installed, "{job:#?}");
    assert_eq!(env.loaded("greet").as_deref(), Some("1.0.0"));
    // The old token was never sent again.
    let after: Vec<Seen> = env.gh.seen().split_off(seen_before);
    assert!(!after.is_empty());
    assert!(
        after.iter().all(|r| r.header("authorization").is_none()),
        "{after:#?}"
    );
    // Another ref of the same repository is still another source.
    let (s, v) = env
        .json(
            &env.fay,
            Method::POST,
            SOURCES,
            json!({ "repo": "alexdavisau/trainersaurus", "ref": "dev" }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED);
    assert_ne!(v["source"]["id"], json!(src));
}

/// Review M5: the whole operation's timeout ends a drip-fed answer, and
/// the cap holds for chunked and undeclared-length bodies too.
#[tokio::test(flavor = "multi_thread")]
async fn total_timeout_and_streamed_caps() {
    let env = Env::with_hooks(|h| h.total_timeout = std::time::Duration::from_secs(1));
    public_repo(&env.gh);
    let src = env.add_source(&env.ada, PUBLIC).await;
    env.gh.set(|o| {
        o.codeload = Some(
            Reply::new(200, vec![b'x'; 200])
                .framed(Framing::Drip(std::time::Duration::from_millis(100))),
        )
    });
    let started = std::time::Instant::now();
    let (s, v) = env.import(&env.ada, &src).await;
    assert_eq!(
        (s, v["error"].clone()),
        (StatusCode::BAD_GATEWAY, json!(UNREACHABLE))
    );
    assert!(
        started.elapsed() < std::time::Duration::from_secs(8),
        "{:?}",
        started.elapsed()
    );
    // The resolve has the same bound.
    env.gh.set(|o| {
        o.codeload = None;
        o.api = Some(
            Reply::new(200, sha('a')).framed(Framing::Drip(std::time::Duration::from_millis(200))),
        );
    });
    let (s, _) = env.import(&env.ada, &src).await;
    assert_eq!(s, StatusCode::BAD_GATEWAY);

    for framing in [Framing::Chunked, Framing::UntilClose] {
        let env = Env::with_hooks(|h| h.max_zipball = 1024);
        public_repo(&env.gh);
        let src = env.add_source(&env.ada, PUBLIC).await;
        env.gh
            .set(|o| o.codeload = Some(Reply::new(200, vec![b'x'; 8192]).framed(framing)));
        let (s, v) = env.import(&env.ada, &src).await;
        assert_eq!(
            (s, v["error"].clone()),
            (StatusCode::UNPROCESSABLE_ENTITY, json!(github::TOO_LARGE)),
            "{framing:?}"
        );
        // Under the cap, the same framing reads fine (and is a bad zip).
        env.gh
            .set(|o| o.codeload = Some(Reply::new(200, vec![b'x'; 512]).framed(framing)));
        let (s, v) = env.import(&env.ada, &src).await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{framing:?}: {v}");
        assert_ne!(v["error"], json!(github::TOO_LARGE), "{framing:?}");
    }
}

/// Review M6: a secret store that can't be used is a 500 with its
/// `cm_log` row, on every mutating source route.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread")]
async fn store_failures_are_audited() {
    use std::os::unix::fs::PermissionsExt;
    let env = Env::new();
    public_repo(&env.gh);
    let src = env.add_source(&env.ada, PUBLIC).await;
    let dir = env.data.join("secrets");
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
    let before = env.rows().len();
    let secret = format!("{SOURCES}/{src}/secret");
    for (action, method, path) in [
        (
            "source_import",
            Method::POST,
            format!("{SOURCES}/{src}/import"),
        ),
        ("secret_set", Method::PUT, secret.clone()),
        ("secret_clear", Method::DELETE, secret.clone()),
        ("source_remove", Method::DELETE, format!("{SOURCES}/{src}")),
    ] {
        let (status, v, _) = env
            .raw(
                Some(&env.ada),
                method,
                &path,
                Some("text/plain"),
                b"github_pat_x".to_vec(),
            )
            .await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{action}: {v}");
        let rows: Vec<String> = env.rows().split_off(before);
        assert!(
            rows.iter().any(|r| r.contains(&format!(" {action} "))
                && r.contains(" failed ")
                && r.contains(&src)),
            "{action}: {rows:#?}"
        );
    }
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).unwrap();
    // Nothing was fetched, and the slot is free again.
    assert!(env.gh.seen().is_empty());
    let (s, _) = env.import(&env.ada, &src).await;
    assert_eq!(s, StatusCode::ACCEPTED);
}

/// Re-review N4: an upload holds the import slot while its body arrives,
/// so a body that stalls is cut off at the body deadline (408) and the
/// slot is given back.
#[tokio::test(flavor = "multi_thread")]
async fn a_stalled_upload_body_gives_the_slot_back() {
    use hyper::body::{Bytes, Frame};
    use std::pin::Pin;
    use std::task::{Context, Poll};
    /// A body that sends a little, then nothing, forever.
    struct Stalled(bool);
    impl hyper::body::Body for Stalled {
        type Data = Bytes;
        type Error = std::io::Error;
        fn poll_frame(
            mut self: Pin<&mut Self>,
            _: &mut Context<'_>,
        ) -> Poll<Option<Result<Frame<Bytes>, std::io::Error>>> {
            if self.0 {
                Poll::Pending
            } else {
                self.0 = true;
                Poll::Ready(Some(Ok(Frame::data(Bytes::from_static(b"PK\x03\x04")))))
            }
        }
    }
    assert_eq!(trainer::courses::vet::BODY_DEADLINE.as_secs(), 120);
    let env = Env::new();
    public_repo(&env.gh);
    env.server()
        .jobs
        .set_body_deadline(std::time::Duration::from_millis(300));
    let req = Request::builder()
        .method(Method::POST)
        .uri("/api/manage/courses/upload")
        .header("host", HOST)
        .header("origin", ORIGIN)
        .header("cookie", env.cookie(&env.fay))
        .header("content-type", "application/zip")
        .body(Body::new(Stalled(false)))
        .unwrap();
    let started = std::time::Instant::now();
    let res = env.app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::REQUEST_TIMEOUT);
    assert!(started.elapsed() < std::time::Duration::from_secs(5));
    // Audited, and the slot is free: an import runs at once.
    assert!(env
        .rows()
        .iter()
        .any(|r| r.contains(" upload ") && r.contains(" refused ") && r.contains("408")));
    let src = env.add_source(&env.ada, PUBLIC).await;
    let job = env.import_done(&env.ada, &src).await;
    assert_eq!(outcome(&job), Outcome::Installed);
}

/// Merge carry: a course imported from GitHub obeys visibility as an
/// upload does. The import takes no rule (`dry_run` only), so it starts
/// visible to all and an admin sets its rule on the course afterwards.
#[tokio::test(flavor = "multi_thread")]
async fn github_imported_course_obeys_visibility() {
    let env = Env::new();
    public_repo(&env.gh);
    let lee = env.user("lee", &[UserRole::Learner]);
    let src = env.add_source(&env.fay, PUBLIC).await;
    // No rule at import time: refused at the door.
    let (status, v) = env
        .send(
            &env.fay,
            Method::POST,
            &format!("{SOURCES}/{src}/import?visibility=all"),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{v}");
    let job = env.import_done(&env.fay, &src).await;
    assert_eq!(outcome(&job), Outcome::Installed, "{job:#?}");
    let store = trainer::courses::swap::course_store(&env.state).unwrap();
    let c = store.course("greet").unwrap().unwrap();
    assert_eq!(
        trainer::courses::visibility::Visibility::parse(&c.visibility_json),
        Some(trainer::courses::visibility::Visibility::ALL)
    );
    let (status, _) = env.send(&lee, Method::GET, "/api/modules/greet").await;
    assert_eq!(status, StatusCode::OK);
    // Hidden from everyone but managers: absent for Lee, as unknown.
    let (status, v) = env
        .json(
            &env.ada,
            Method::PUT,
            "/api/manage/courses/greet/visibility",
            json!({"mode": "only", "targets": []}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let (hidden, _) = env.send(&lee, Method::GET, "/api/modules/greet").await;
    let (unknown, _) = env.send(&lee, Method::GET, "/api/modules/nope").await;
    assert_eq!(hidden, StatusCode::NOT_FOUND);
    assert_eq!(hidden, unknown);
    let (_, list) = env.send(&lee, Method::GET, "/api/modules").await;
    assert!(!list.to_string().contains("greet"), "{list}");
    let (status, _) = env.send(&env.fay, Method::GET, "/api/modules/greet").await;
    assert_eq!(status, StatusCode::OK, "a facilitator still sees it");
}
