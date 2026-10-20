//! Plan 2e Task 3: import vetting. A course is checked statically, then in
//! the sandbox when the server has one, before anything of it is visible;
//! nothing of it ever runs on the host; one job runs at a time; a crash
//! leaves nothing that blocks a retry (E37).

#[cfg(feature = "sandbox")]
#[path = "support/runtime.rs"]
mod support;
#[path = "support/zips.rs"]
mod zips;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;
use trainer::accounts::{SystemClock, UserRole};
use trainer::courses::package;
use trainer::courses::vet::{self, Job, JobState, Outcome};
use trainer::courses::{layout, CourseStore, Origin, Refusal};
use trainer::module::load_module;
use trainer::server::{ServerConfig, ServerHooks};
use trainer::web::auth::SESSION_COOKIE;
use trainer::web::{app, AppState, LibrarySource, SharedModules};
use zips::*;

const HOST: &str = "192.168.1.22:8747";
const ORIGIN: &str = "http://192.168.1.22:8747";

/// A server-role app whose library takes imports, on a scratch data
/// folder, with no bundled modules.
struct Env {
    _tmp: tempfile::TempDir,
    data: PathBuf,
    state: AppState,
    store: Arc<CourseStore>,
    app: Router,
    log: Arc<Mutex<Vec<String>>>,
}

impl Env {
    fn new() -> Self {
        Self::with(|_| {})
    }

    #[cfg(feature = "sandbox")]
    fn sandboxed(sb: Arc<trainer::sandbox::Sandbox>) -> Self {
        Self::with(move |s| s.sandbox = Some(sb))
    }

    fn with(setup: impl FnOnce(&mut AppState)) -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let data = tmp.path().join("data");
        let bundled = tmp.path().join("bundled");
        std::fs::create_dir_all(&data).unwrap();
        std::fs::create_dir_all(&bundled).unwrap();
        let store =
            Arc::new(CourseStore::open(&data.join("progress.db"), Arc::new(SystemClock)).unwrap());
        let (modules, _) = SharedModules::library(LibrarySource::Server {
            modules_dir: bundled.clone(),
            data_dir: data.clone(),
            courses: store.clone(),
        });
        Self::from_modules(tmp, data, store, Arc::new(modules), setup)
    }

    fn from_modules(
        tmp: tempfile::TempDir,
        data: PathBuf,
        store: Arc<CourseStore>,
        modules: Arc<SharedModules>,
        setup: impl FnOnce(&mut AppState),
    ) -> Self {
        let config = ServerConfig {
            bind: "0.0.0.0:8747".parse().unwrap(),
            public_origins: vec![ORIGIN.parse().unwrap()],
            trusted_proxies: Vec::new(),
            cookie_secure: Default::default(),
            data_dir: data.clone(),
            modules_dir: tmp.path().join("bundled"),
            facilitator_course_scope: Default::default(),
        };
        let log = Arc::new(Mutex::new(Vec::new()));
        let sink = log.clone();
        let hooks = ServerHooks {
            clock: Arc::new(SystemClock),
            log: Arc::new(move |line| sink.lock().unwrap().push(line)),
        };
        let mut state = AppState::server_with(modules, config, hooks).unwrap();
        setup(&mut state);
        let peer: std::net::SocketAddr = "192.168.1.50:50000".parse().unwrap();
        let app = app(state.clone()).layer(MockConnectInfo(peer));
        Env {
            _tmp: tmp,
            data,
            state,
            store,
            app,
            log,
        }
    }

    fn jobs(&self) -> Arc<vet::Jobs> {
        self.state.server.as_ref().unwrap().jobs.clone()
    }

    /// Starts a job importing `zip` as the upload of `by`.
    fn start(&self, zip: &[u8], by: Option<&str>, dry_run: bool) -> Result<String, Refusal> {
        let p = package::read(zip).unwrap_or_else(|d| panic!("{d:?}"));
        vet::run(&self.state, p, Origin::Upload, by, dry_run)
    }

    async fn import(&self, zip: &[u8], dry_run: bool) -> Job {
        let id = self.start(zip, Some("u-admin"), dry_run).unwrap();
        self.jobs().wait(&id).await.unwrap()
    }

    fn course_dir(&self, id: &str) -> PathBuf {
        self.data.join("courses").join(id)
    }

    /// Everything under `{data}/courses`, relative.
    fn on_disk(&self) -> Vec<String> {
        let root = self.data.join("courses");
        let mut out = Vec::new();
        if root.is_dir() {
            for f in read_tree(&root) {
                out.push(f.0);
            }
            for e in std::fs::read_dir(&root).unwrap() {
                out.push(e.unwrap().file_name().to_string_lossy().into_owned());
            }
        }
        out.sort();
        out
    }

    fn actions(&self, course: &str) -> Vec<(String, String)> {
        let mut rows = self.store.log(course, 100).unwrap();
        rows.reverse();
        rows.into_iter().map(|r| (r.action, r.outcome)).collect()
    }

    async fn get(&self, path: &str) -> (StatusCode, Value) {
        let server = self.state.server.as_ref().unwrap();
        let existing = server.accounts.list().unwrap();
        let user = match existing.into_iter().find(|u| u.username == "lee") {
            Some(u) => u,
            None => server
                .accounts
                .create_user("lee", "Lee", None, &[UserRole::Learner])
                .unwrap(),
        };
        let (secret, _) = server.sessions.create(&user.id).unwrap();
        let req = Request::builder()
            .uri(path)
            .header("host", HOST)
            .header("origin", ORIGIN)
            .header("cookie", format!("{SESSION_COOKIE}={secret}"))
            .body(Body::empty())
            .unwrap();
        let res = self.app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    async fn listed(&self) -> Vec<String> {
        let (status, v) = self.get("/api/modules").await;
        assert_eq!(status, StatusCode::OK, "{v}");
        v.as_array()
            .unwrap()
            .iter()
            .map(|m| m["id"].as_str().unwrap().to_string())
            .collect()
    }
}

fn only(job: &Job) -> &vet::CourseReport {
    assert_eq!(job.state, JobState::Done, "{job:#?}");
    assert_eq!(job.report.courses.len(), 1, "{job:#?}");
    &job.report.courses[0]
}

fn greet_zip(files: &Files) -> Vec<u8> {
    zip_course("greet/", files)
}

/// The line of `text` (1-based) that starts with `start`.
fn line_of(text: &str, start: &str) -> usize {
    text.lines().position(|l| l.starts_with(start)).unwrap() + 1
}

const HELLO: &str = "01-basics/01-hello";
const SOL: &str = "solutions/01-basics/01-hello/main.py";

/// The greet course with its first lesson's solution broken.
fn broken_solution() -> Files {
    with(course("greet"), SOL, "name = \"Sam\"\ngreeting = \"Hi\"\n")
}

#[cfg(feature = "sandbox")]
fn shared_sandbox() -> Arc<trainer::sandbox::Sandbox> {
    use std::sync::OnceLock;
    use trainer::sandbox::{Sandbox, SandboxConfig};
    static S: OnceLock<(Arc<Sandbox>, tempfile::TempDir)> = OnceLock::new();
    S.get_or_init(|| {
        let scratch = tempfile::tempdir().unwrap();
        let mut cfg = SandboxConfig::new(support::runtime_dir(), scratch.path());
        cfg.dev_scratch = true;
        (Sandbox::new(cfg).unwrap(), scratch)
    })
    .0
    .clone()
}

/// A course whose check, `_lib/` helper, starter, solution and shell check
/// each write a marker into `dir` when they run on this computer. In the
/// sandbox `dir` doesn't exist, so the writes fail quietly and the course
/// still vets.
fn marker_course(dir: &Path) -> Files {
    let mark = |what: &str| {
        format!(
            "try:\n    open({:?}, \"w\").write(\"ran\")\nexcept OSError:\n    pass\n",
            dir.join(what).to_string_lossy()
        )
    };
    let mut files = course("greet");
    for (path, bytes) in &mut files {
        let prefix = match path.as_str() {
            "01-basics/01-hello/check.py" => mark("check"),
            "_lib/greetkit.py" => mark("lib"),
            "01-basics/01-hello/main.py" => mark("starter"),
            "solutions/01-basics/01-hello/main.py" => mark("solution"),
            "01-basics/03-tidy/check.sh" => {
                format!("echo ran > {:?}\n", dir.join("shell").to_string_lossy())
            }
            _ => continue,
        };
        let mut text = prefix.into_bytes();
        text.extend_from_slice(bytes);
        *bytes = text;
    }
    files
}

/// A marker folder under `/tmp` that a native run could write to.
struct Markers(PathBuf);

impl Markers {
    fn new() -> Self {
        let p = PathBuf::from(format!("/tmp/trainer-vet-marker-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&p).unwrap();
        Markers(p)
    }

    fn found(&self) -> Vec<String> {
        std::fs::read_dir(&self.0)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect()
    }
}

impl Drop for Markers {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn import_never_executes_on_host() {
    let markers = Markers::new();
    // The markers work: running the course's code natively writes them.
    {
        let m = std::process::Command::new("sh")
            .arg("-c")
            .arg(format!("echo ran > {:?}/probe", markers.0))
            .status()
            .unwrap();
        assert!(m.success());
        assert_eq!(markers.found(), ["probe"]);
        std::fs::remove_file(markers.0.join("probe")).unwrap();
    }
    let zip = greet_zip(&marker_course(&markers.0));

    // Sandbox off: static checks only.
    let env = Env::new();
    let job = env.import(&zip, false).await;
    assert_eq!(only(&job).outcome, Outcome::Installed, "{job:#?}");
    assert!(markers.found().is_empty(), "{:?}", markers.found());

    // Sandbox on: the checks run, in the sandbox only.
    #[cfg(feature = "sandbox")]
    {
        let env = Env::sandboxed(shared_sandbox());
        let job = env.import(&zip, false).await;
        let r = only(&job);
        assert_eq!(r.outcome, Outcome::Installed, "{job:#?}");
        assert_eq!(job.lessons_checked, 3);
        assert!(markers.found().is_empty(), "{:?}", markers.found());
    }
}

#[cfg(feature = "sandbox")]
#[tokio::test(flavor = "multi_thread")]
async fn vetting_runs_checks_only_in_sandbox() {
    // On: the solution passes and the starter fails, inside the sandbox.
    let env = Env::sandboxed(shared_sandbox());
    let job = env.import(&greet_zip(&course("greet")), false).await;
    let r = only(&job);
    assert_eq!(r.outcome, Outcome::Installed);
    assert_eq!(r.skipped_lessons.len(), 1, "{r:#?}");
    assert_eq!(r.skipped_lessons[0].key, "tidy");
    assert!(
        r.skipped_lessons[0]
            .reason
            .starts_with("checked statically only: "),
        "{r:#?}"
    );
    let v = &env.store.versions("greet").unwrap()[0];
    let vetting: Value = serde_json::from_str(&v.vetting_json).unwrap();
    assert_eq!(vetting["vetting"]["sandbox"], true);
    assert_eq!(vetting["vetting"]["lessons_run"], 2);

    // The sandbox's verdicts decide: a starter that passes, a solution
    // that fails, each named at the check's line.
    let lesson = String::from_utf8(
        course("greet")
            .into_iter()
            .find(|(p, _)| p == &format!("{HELLO}/lesson.md"))
            .unwrap()
            .1,
    )
    .unwrap();
    let check_line = line_of(&lesson, "[check]");
    let starter_passes = with(
        versioned(course("greet"), "1.0.1"),
        &format!("{HELLO}/main.py"),
        "name = \"Sam\"\ngreeting = \"Hello, \" + name\n",
    );
    let job = env.import(&greet_zip(&starter_passes), false).await;
    let r = only(&job);
    assert_eq!(r.outcome, Outcome::Refused);
    assert_eq!(
        r.diagnostics,
        [format!(
            "greet@1.0.1/{HELLO}/lesson.md:{check_line}: starter already passes — the check can't tell done from not done"
        )]
    );
    let job = env
        .import(&greet_zip(&versioned(broken_solution(), "1.0.1")), false)
        .await;
    let r = only(&job);
    assert_eq!(r.outcome, Outcome::Refused);
    assert_eq!(
        r.diagnostics,
        [format!(
            "greet@1.0.1/{HELLO}/lesson.md:{check_line}: solution fails: set greeting to \"Hello, Sam\""
        )]
    );

    // Off: those lessons are listed as checked statically only.
    let env = Env::new();
    let job = env.import(&greet_zip(&broken_solution()), false).await;
    let r = only(&job);
    assert_eq!(r.outcome, Outcome::Installed);
    let keys: Vec<&str> = r.skipped_lessons.iter().map(|s| s.key.as_str()).collect();
    assert_eq!(keys, ["hello", "word", "tidy"]);
    assert!(r
        .skipped_lessons
        .iter()
        .all(|s| s.reason.starts_with("checked statically only: ")));
}

#[tokio::test(flavor = "multi_thread")]
async fn invalid_course_never_visible() {
    // Static: a starter file the lesson names is missing.
    let env = Env::new();
    assert!(env.listed().await.is_empty());
    let mut files = course("greet");
    files.retain(|(p, _)| p != &format!("{HELLO}/main.py"));
    let job = env.import(&greet_zip(&files), false).await;
    let r = only(&job);
    assert_eq!(r.outcome, Outcome::Refused);
    assert!(
        r.diagnostics[0].starts_with(&format!("greet@1.0.0/{HELLO}/lesson.md:")),
        "{r:#?}"
    );
    assert!(env.listed().await.is_empty());
    assert!(env.on_disk().is_empty(), "{:?}", env.on_disk());
    assert!(env.store.course("greet").unwrap().is_none());

    // In the sandbox: one failing solution.
    #[cfg(feature = "sandbox")]
    {
        let env = Env::sandboxed(shared_sandbox());
        assert!(env.listed().await.is_empty());
        let job = env.import(&greet_zip(&broken_solution()), false).await;
        assert_eq!(only(&job).outcome, Outcome::Refused);
        assert!(env.listed().await.is_empty());
        assert!(env.state.modules.snapshot().modules.is_empty());
        let (status, _) = env.get("/api/modules/greet").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    // A valid one is listed once it's in.
    let job = env.import(&greet_zip(&course("greet")), false).await;
    assert_eq!(only(&job).outcome, Outcome::Installed);
    assert_eq!(env.listed().await, ["greet"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn dry_run_installs_nothing() {
    let env = Env::new();
    let before = env.state.modules.snapshot();
    let job = env.import(&greet_zip(&course("greet")), true).await;
    let r = only(&job);
    assert!(job.dry_run && r.dry_run);
    // What it would have done.
    assert_eq!(r.outcome, Outcome::Installed);
    // No folder, no row, no reload.
    assert!(env.on_disk().is_empty(), "{:?}", env.on_disk());
    assert!(env.store.course("greet").unwrap().is_none());
    assert!(env.store.versions("greet").unwrap().is_empty());
    assert!(env.store.active_map().unwrap().is_empty());
    assert!(Arc::ptr_eq(&before, &env.state.modules.snapshot()));
    assert_eq!(
        env.actions("greet"),
        [("vet".to_string(), "dry_run".to_string())]
    );
    assert_eq!(
        env.store.log("greet", 1).unwrap()[0].data["would"],
        "installed"
    );

    // A dry run still refuses what an import would.
    let mut files = course("greet");
    files.retain(|(p, _)| p != &format!("{HELLO}/main.py"));
    let job = env.import(&greet_zip(&files), true).await;
    assert_eq!(only(&job).outcome, Outcome::Refused);
    assert!(env.on_disk().is_empty());

    // And the real import afterwards works.
    let job = env.import(&greet_zip(&course("greet")), false).await;
    assert_eq!(only(&job).outcome, Outcome::Installed);
    assert_eq!(env.listed().await, ["greet"]);
}

/// The greet course with three unsafe links and three safe ones in its
/// answer lesson's "Try it" section, and the lines the unsafe ones are on.
fn linked_course() -> (Files, Vec<usize>) {
    let path = "01-basics/02-word/lesson.md";
    let mut files = course("greet");
    let (_, bytes) = files.iter_mut().find(|(p, _)| p == path).unwrap();
    let text = String::from_utf8(bytes.clone()).unwrap();
    let anchor = "Type the greeting this course uses, in lower case.\n";
    let first = line_of(&text, "Type the greeting") + 2;
    let text = text.replacen(
        anchor,
        &format!(
            "{anchor}\nSee [the docs](javascript:alert(1)).\n\
             Or [this](data:text/html,<b>hi</b>).\n\
             Or [that](<  VBScript:msgbox(1)>).\n\
             And [the site](https://example.com/greet), [mail](mailto:a@example.com), [next](../01-hello/).\n"
        ),
        1,
    );
    *bytes = text.into_bytes();
    (files, vec![first, first + 1, first + 2])
}

#[tokio::test(flavor = "multi_thread")]
async fn imported_unsafe_link_schemes_refused() {
    let env = Env::new();
    let (files, lines) = linked_course();
    let job = env.import(&greet_zip(&files), false).await;
    let r = only(&job);
    assert_eq!(r.outcome, Outcome::Refused);
    let at = |line: usize, dest: &str, scheme: &str| {
        format!(
            "greet@1.0.0/01-basics/02-word/lesson.md:{line}: link `{dest}` uses the `{scheme}:` scheme, which a lesson can't: only https:, http: and mailto: links work"
        )
    };
    assert_eq!(
        r.diagnostics,
        [
            at(lines[0], "javascript:alert(1)", "javascript"),
            at(lines[1], "data:text/html,<b>hi</b>", "data"),
            at(lines[2], "  VBScript:msgbox(1)", "vbscript"),
        ]
    );
    assert!(env.on_disk().is_empty());
    // `trainer validate` reports them too.
    let dir = tempfile::tempdir().unwrap();
    write_tree(dir.path(), &files);
    let report = trainer::validate::validate_module(dir.path());
    let links: Vec<_> = report
        .diagnostics
        .iter()
        .filter(|d| d.message.starts_with("link "))
        .map(|d| d.line)
        .collect();
    assert_eq!(links, lines.iter().map(|l| Some(*l)).collect::<Vec<_>>());
}

fn write_tree(root: &Path, files: &Files) {
    for (path, bytes) in files {
        let p = root.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, bytes).unwrap();
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn render_neutralises_unsafe_link_schemes() {
    // Any module, bundled ones included: loaded here straight from a folder.
    let tmp = tempfile::tempdir().unwrap();
    let course_dir = tmp.path().join("greet");
    let (files, _) = linked_course();
    write_tree(&course_dir, &files);
    let m = load_module(&course_dir).unwrap();
    let data = tmp.path().join("data");
    std::fs::create_dir_all(&data).unwrap();
    std::fs::create_dir_all(tmp.path().join("bundled")).unwrap();
    let store =
        Arc::new(CourseStore::open(&data.join("progress.db"), Arc::new(SystemClock)).unwrap());
    let modules = Arc::new(SharedModules::new(vec![m], Vec::new()));
    let env = Env::from_modules(tmp, data, store, modules, |_| {});
    let (status, v) = env.get("/api/lessons/greet/word").await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let html = v["html"].as_str().unwrap();
    for gone in ["javascript", "data:", "VBScript", "vbscript"] {
        assert!(!html.contains(gone), "{gone}: {html}");
    }
    for text in [
        "See the docs.",
        "Or this.",
        "Or that.",
        "<a href=\"https://example.com/greet\">the site</a>",
        "<a href=\"mailto:a@example.com\">mail</a>",
        "<a href=\"../01-hello/\">next</a>",
    ] {
        assert!(html.contains(text), "{text}: {html}");
    }
}

#[test]
fn bundled_modules_still_validate() {
    let mut seen = 0;
    for e in std::fs::read_dir("modules").unwrap() {
        let dir = e.unwrap().path();
        if !dir.join("module.toml").is_file() {
            continue;
        }
        seen += 1;
        let m = load_module(&dir).unwrap();
        let problems = trainer::validate::static_problems(&m);
        assert!(problems.is_empty(), "{}: {problems:?}", dir.display());
    }
    assert!(seen >= 8, "{seen}");
}

#[cfg(feature = "sandbox")]
fn small_sandbox() -> (Arc<trainer::sandbox::Sandbox>, tempfile::TempDir) {
    use trainer::sandbox::{Sandbox, SandboxConfig};
    let scratch = tempfile::tempdir().unwrap();
    let mut cfg = SandboxConfig::new(support::runtime_dir(), scratch.path());
    cfg.dev_scratch = true;
    cfg.slots = 1;
    cfg.slot_wait = std::time::Duration::from_millis(50);
    (Sandbox::new(cfg).unwrap(), scratch)
}

/// Holds the sandbox's only slot for about `secs` seconds.
#[cfg(feature = "sandbox")]
async fn hold_slot(sb: &Arc<trainer::sandbox::Sandbox>, secs: u64) -> tokio::task::JoinHandle<()> {
    let sb = sb.clone();
    let h = tokio::spawn(async move {
        let _ = sb
            .run(trainer::sandbox::Job {
                argv: vec!["python".into(), "-c".into(), "while True: pass".into()],
                env: Vec::new(),
                mounts: Vec::new(),
                deadline: std::time::Duration::from_secs(secs),
            })
            .await;
    });
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    h
}

#[cfg(feature = "sandbox")]
#[tokio::test(flavor = "multi_thread")]
async fn vetting_busy_is_not_a_course_error() {
    use trainer::validate::{BusyPolicy, STAYED_BUSY};
    let (sb, _scratch) = small_sandbox();
    let env = Env::sandboxed(sb.clone());
    env.jobs().set_busy_policy(BusyPolicy {
        retry: std::time::Duration::from_millis(20),
        retries: 6,
    });
    let holder = hold_slot(&sb, 4).await;
    let job = env.import(&greet_zip(&course("greet")), false).await;
    assert_eq!(
        job.state,
        JobState::Interrupted {
            reason: STAYED_BUSY.to_string()
        },
        "{job:#?}"
    );
    // Nothing blames the course, and nothing of it is left.
    assert!(job.report.courses.is_empty(), "{job:#?}");
    assert!(env.on_disk().is_empty(), "{:?}", env.on_disk());
    assert!(env.store.course("greet").unwrap().is_none());
    let lines = env.log.lock().unwrap().join("\n");
    assert!(lines.contains(STAYED_BUSY), "{lines}");
    // Once the slot is free, the same course goes in.
    holder.await.unwrap();
    let job = env.import(&greet_zip(&course("greet")), false).await;
    assert_eq!(only(&job).outcome, Outcome::Installed, "{job:#?}");
}

#[cfg(feature = "sandbox")]
#[tokio::test(flavor = "multi_thread")]
async fn one_import_at_a_time_and_the_scheduler_waits() {
    use std::time::Duration;
    use trainer::validate::BusyPolicy;
    let (sb, _scratch) = small_sandbox();
    let env = Env::sandboxed(sb.clone());
    // Each job retries for about a second against a held slot.
    env.jobs().set_busy_policy(BusyPolicy {
        retry: Duration::from_millis(150),
        retries: 6,
    });
    let holder = hold_slot(&sb, 3).await;
    let zip = greet_zip(&course("greet"));
    let a = env.start(&zip, Some("u-a"), false).unwrap();
    // A person's second import is refused, not queued.
    match env.start(&zip, Some("u-b"), false) {
        Err(Refusal::Conflict(m)) => assert_eq!(m, vet::ANOTHER_IMPORT),
        other => panic!("{other:?}"),
    }
    // The scheduler's waits for the slot.
    let s = env.start(&zip, None, false).unwrap();
    assert_eq!(env.jobs().get(&s).unwrap().state, JobState::Waiting);
    env.jobs().wait(&a).await.unwrap();
    // It runs next; a person's import meanwhile names it.
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    while env.jobs().get(&s).unwrap().state == JobState::Waiting {
        assert!(std::time::Instant::now() < deadline);
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    match env.start(&zip, Some("u-c"), false) {
        Err(Refusal::Conflict(m)) => assert_eq!(m, vet::CHECK_RUNNING),
        other => panic!("{other:?}"),
    }
    let done = env.jobs().wait(&s).await.unwrap();
    assert!(done.finished());
    assert!(done.by.is_none());
    holder.await.unwrap();
    // The jobs are kept, oldest first.
    let kept: Vec<String> = env.jobs().list().into_iter().map(|j| j.id).collect();
    assert_eq!(kept, [a, s]);
}

#[cfg(feature = "sandbox")]
#[tokio::test(flavor = "multi_thread")]
async fn sandbox_failed_version_leaves_nothing() {
    let env = Env::sandboxed(shared_sandbox());
    let job = env.import(&greet_zip(&broken_solution()), false).await;
    assert_eq!(only(&job).outcome, Outcome::Refused);
    assert!(!env.course_dir("greet").exists());
    assert!(env.on_disk().is_empty(), "{:?}", env.on_disk());
    assert!(env.store.versions("greet").unwrap().is_empty());
    // Fixed, the same version goes in.
    let job = env.import(&greet_zip(&course("greet")), false).await;
    assert_eq!(only(&job).outcome, Outcome::Installed);
    assert!(env.course_dir("greet").join("1.0.0/module.toml").is_file());
    assert_eq!(env.store.active_map().unwrap()["greet"], "1.0.0");
}

#[tokio::test(flavor = "multi_thread")]
async fn upload_updates_activate_and_repeats_are_noops() {
    let env = Env::new();
    let job = env.import(&greet_zip(&course("greet")), false).await;
    assert_eq!(only(&job).outcome, Outcome::Installed);
    let job = env.import(&greet_zip(&course("greet")), false).await;
    assert_eq!(only(&job).outcome, Outcome::Noop);
    // An upload is the explicit act: its update activates at once, through
    // the library gate (Task 4; a live event holds it back, as
    // `tests/course_routes.rs` shows).
    let job = env
        .import(&greet_zip(&versioned(course("greet"), "1.1.0")), false)
        .await;
    assert_eq!(only(&job).outcome, Outcome::Installed);
    assert_eq!(env.store.active_map().unwrap()["greet"], "1.1.0");
    assert_eq!(env.store.active_map().unwrap()["greet"], "1.1.0");
    let job = env
        .import(&greet_zip(&with(course("greet"), "_lib/x.txt", "x")), false)
        .await;
    let r = only(&job);
    assert_eq!(r.outcome, Outcome::Refused);
    assert!(r.diagnostics[0].contains("bump the version"), "{r:#?}");
    // A library: each course on its own.
    let lib = zip_courses(
        &[
            ("modules/greet/", &versioned(course("greet"), "1.2.0")),
            ("modules/notes/", &course("notes")),
        ],
        &[],
    );
    let job = env.import(&lib, false).await;
    let outcomes: Vec<Outcome> = job.report.courses.iter().map(|c| c.outcome).collect();
    assert_eq!(outcomes, [Outcome::Installed, Outcome::Installed]);
    assert_eq!(env.store.active_map().unwrap()["greet"], "1.2.0");
    let mut listed = env.listed().await;
    listed.sort();
    assert_eq!(listed, ["greet", "notes"]);
    let lines = env.log.lock().unwrap().join("\n");
    assert!(
        lines.contains("course import notes@1.0.0: installed by u-admin"),
        "{lines}"
    );
    let env = Env::new();
    // A source's update stays ready until Update (Task 6).
    let from_source = |version: &str| {
        let p = package::read(&zip_course("notes/", &versioned(course("notes"), version))).unwrap();
        let origin = Origin::Source {
            source: "s1".into(),
            commit: version.into(),
        };
        vet::run(&env.state, p, origin, Some("u-admin"), false).unwrap()
    };
    let job = env.jobs().wait(&from_source("1.0.0")).await.unwrap();
    assert_eq!(only(&job).outcome, Outcome::Installed, "{job:#?}");
    let job = env.jobs().wait(&from_source("1.1.0")).await.unwrap();
    assert_eq!(only(&job).outcome, Outcome::Ready, "{job:#?}");
    assert_eq!(env.store.active_map().unwrap()["notes"], "1.0.0");
}

#[tokio::test(flavor = "multi_thread")]
async fn orphan_version_folder_is_removed_so_a_retry_works() {
    let env = Env::new();
    // A crash between commit and record: the folder is there, its row isn't.
    let crash = |env: &Env| {
        let staged = layout::stage(&env.data, "greet", "1.0.0", &course("greet")).unwrap();
        layout::commit(staged, &env.data).unwrap();
        assert!(env.course_dir("greet").join("1.0.0").is_dir());
        assert!(env.store.versions("greet").unwrap().is_empty());
    };
    crash(&env);
    // At start-up.
    let lines = vet::recover(&env.store, &env.data).unwrap();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].contains("greet 1.0.0"), "{lines:?}");
    assert!(!env.course_dir("greet").join("1.0.0").exists());
    assert_eq!(
        env.actions("greet"),
        [("orphan_removed".to_string(), "removed".to_string())]
    );
    let job = env.import(&greet_zip(&course("greet")), false).await;
    assert_eq!(only(&job).outcome, Outcome::Installed, "{job:#?}");

    // Before an install, without a restart.
    let env = Env::new();
    crash(&env);
    let job = env.import(&greet_zip(&course("greet")), false).await;
    assert_eq!(only(&job).outcome, Outcome::Installed, "{job:#?}");
    assert!(env
        .actions("greet")
        .contains(&("orphan_removed".into(), "removed".into())));
    // A recorded version is never touched.
    assert!(vet::recover(&env.store, &env.data).unwrap().is_empty());
    assert!(env.course_dir("greet").join("1.0.0/module.toml").is_file());
}

#[tokio::test(flavor = "multi_thread")]
async fn interrupted_job_is_marked_at_start() {
    use trainer::courses::LogEntry;
    let env = Env::new();
    let job = env.import(&greet_zip(&course("greet")), false).await;
    assert_eq!(only(&job).outcome, Outcome::Installed);
    // A job that started and never ended: the process died mid-job.
    env.store
        .append_log(&LogEntry {
            actor: Some("u-admin"),
            action: "job_started",
            course_id: None,
            source_id: None,
            outcome: "started",
            data: serde_json::json!({ "job": "j-crashed", "dry_run": false, "courses": ["notes@1.0.0"] }),
        })
        .unwrap();
    assert_eq!(env.store.unfinished_jobs().unwrap(), ["j-crashed"]);
    let lines = vet::recover(&env.store, &env.data).unwrap();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].contains("j-crashed"), "{lines:?}");
    assert!(env.store.unfinished_jobs().unwrap().is_empty());
    assert!(vet::recover(&env.store, &env.data).unwrap().is_empty());
}
