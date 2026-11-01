//! Plan 2c Task 7: the sandbox under load, through the server's HTTP API.
//! Slots are bounded (503 with `Retry-After` past `slot_wait`), each user
//! has one run in flight and a token bucket (429 with `Retry-After`), two
//! users never see each other's files, no bomb takes the server down, a
//! full scratch space fails closed, the self-test isn't starved into a
//! failing `/healthz`, and the run log holds ids and outcomes, never
//! content.
//!
//! Every test here shares one sandbox (compiling `python.wasm` takes
//! seconds) and holds `SERIAL`, so no other test's runs share its slots.
//! Concurrency is proved by in-guest timestamps and by waiting for run
//! folders to appear, not by guessing with sleeps.
#![cfg(feature = "sandbox")]

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime};

use axum::body::Body;
use axum::http::{header, HeaderMap, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;
use trainer::accounts::{ManualClock, UserRole};
use trainer::module::load_modules;
use trainer::sandbox::{Sandbox, SandboxConfig, BUSY_MESSAGE, WROTE_TOO_MUCH};
use trainer::server::{CookieSecure, ServerConfig, ServerHooks};
use trainer::web::{app, AppState, SharedModules};

#[path = "support/runtime.rs"]
mod support;

static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const HOST: &str = "192.168.1.22:8747";
const ORIGIN: &str = "http://192.168.1.22:8747";
const STILL_GOING: &str = "Your last run is still going";
/// The plan's numbers (Q6): 10 runs of burst, one more every 3 s, and
/// `Retry-After: 5` when busy.
const BURST: usize = 10;
const REFILL: Duration = Duration::from_secs(3);
const BUSY_RETRY: &str = "5";

const BODY: &str =
    "# T\n\n## Concept\n\nC.\n\n## Example\n\nE.\n\n## Try it\n\nT.\n\n## Check\n\nChecked.\n";

/// Module `lim`: lesson `py`, whose check runs the learner's `main.py` (so
/// the learner's file decides what the check does) and whose Run runs it
/// too; and lesson `sql`, a SQL Run.
fn modules_dir() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    let m = root.path().join("lim");
    let ch = m.join("01-ch");
    let write = |rel: &Path, text: &str| {
        std::fs::create_dir_all(rel.parent().unwrap()).unwrap();
        std::fs::write(rel, text).unwrap();
    };
    write(
        &m.join("module.toml"),
        "id = \"lim\"\nversion = \"1\"\ntitle = \"Lim\"\nkind = \"tech\"\n",
    );
    write(&ch.join("_chapter.md"), "# Ch\n");
    let py = ch.join("01-py");
    write(
        &py.join("lesson.md"),
        &format!(
            "+++\nkey = \"py\"\nwork_area = \"editor\"\neditable = [\"main.py\"]\n\n\
             [check]\ntype = \"python\"\nscript = \"check.py\"\ntimeout_secs = 5\n\n\
             [run]\npython = \"main.py\"\ntimeout_secs = 5\n+++\n{BODY}"
        ),
    );
    write(&py.join("main.py"), "print('hi')\n");
    write(
        &py.join("check.py"),
        "import runpy\nrunpy.run_path('main.py', run_name='__main__')\n",
    );
    let sql = ch.join("02-sql");
    write(
        &sql.join("lesson.md"),
        &format!(
            "+++\nkey = \"sql\"\nwork_area = \"editor\"\neditable = [\"query.sql\"]\n\n\
             [check]\ntype = \"sql_rows\"\nseed = \"seed.sql\"\nquery = \"query.sql\"\nexpected = [[1]]\n\n\
             [run]\nsql = \"query.sql\"\nseed = \"seed.sql\"\n+++\n{BODY}"
        ),
    );
    write(&sql.join("query.sql"), "SELECT x FROM t;\n");
    write(
        &sql.join("seed.sql"),
        "CREATE TABLE t (x);\nINSERT INTO t VALUES (1);\n",
    );
    root
}

struct SharedSandbox {
    sandbox: Arc<Sandbox>,
    scratch: tempfile::TempDir,
}

/// The tests' sandbox: 4 slots, a 1 s `slot_wait`, 5 s deadlines (so the
/// loops end quickly), and a self-test that waits 300 ms for a slot.
fn shared() -> &'static SharedSandbox {
    static S: OnceLock<SharedSandbox> = OnceLock::new();
    S.get_or_init(|| {
        support::require_sqlite("the sandbox_limits tests");
        let scratch = tempfile::tempdir().unwrap();
        let mut cfg = SandboxConfig::new(support::runtime_dir(), scratch.path());
        cfg.dev_scratch = true;
        cfg.slots = 4;
        cfg.slot_wait = Duration::from_secs(1);
        cfg.max_check_secs = 5;
        cfg.max_run_secs = 5;
        cfg.self_test_wait = Some(Duration::from_millis(300));
        let sandbox = Sandbox::new(cfg).unwrap();
        SharedSandbox { sandbox, scratch }
    })
}

fn slot_dirs() -> Vec<PathBuf> {
    let s = shared();
    (0..s.sandbox.config().slots)
        .map(|k| s.scratch.path().join(k.to_string()))
        .collect()
}

/// The run folders in the slots now.
fn runs_now() -> Vec<PathBuf> {
    slot_dirs()
        .iter()
        .flat_map(|d| std::fs::read_dir(d).unwrap().map(|e| e.unwrap().path()))
        .collect()
}

/// Waits until `n` runs hold slots: a condition, never a guess.
async fn wait_for_runs(n: usize) {
    let t = Instant::now();
    while runs_now().len() < n {
        assert!(
            t.elapsed() < Duration::from_secs(30),
            "only {} of {n} runs started",
            runs_now().len()
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

fn assert_scratch_empty() {
    let mut left: Vec<PathBuf> = std::fs::read_dir(shared().scratch.path())
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| !slot_dirs().contains(p))
        .collect();
    left.extend(runs_now());
    assert!(left.is_empty(), "scratch folder not empty: {left:?}");
}

struct Server {
    app: Router,
    state: AppState,
    /// One session cookie per user, and the user's id.
    users: Vec<(String, String)>,
    clock: Arc<ManualClock>,
    log: Arc<Mutex<Vec<String>>>,
    _data: tempfile::TempDir,
    _modules: tempfile::TempDir,
}

struct Reply {
    status: StatusCode,
    headers: HeaderMap,
    body: Value,
    took: Duration,
}

impl Server {
    /// A sandbox server with `users` signed-in learners, on a manual clock
    /// and a captured log.
    fn new(users: usize) -> Self {
        let modules = modules_dir();
        let data = tempfile::tempdir().unwrap();
        let (loaded, errors) = load_modules(modules.path());
        assert!(errors.is_empty(), "{errors:?}");
        let shared_modules = Arc::new(SharedModules::new(loaded, errors));
        let clock = Arc::new(ManualClock::new(
            SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000),
        ));
        let log = Arc::new(Mutex::new(Vec::new()));
        let hooks = ServerHooks {
            clock: clock.clone(),
            log: {
                let log = log.clone();
                Arc::new(move |line| log.lock().unwrap().push(line))
            },
            ..ServerHooks::default()
        };
        let config = ServerConfig {
            bind: "0.0.0.0:8747".parse().unwrap(),
            public_origins: vec![ORIGIN.parse().unwrap()],
            trusted_proxies: vec![],
            cookie_secure: CookieSecure::Auto,
            data_dir: data.path().to_path_buf(),
            modules_dir: Some(modules.path().to_path_buf()),
            facilitator_course_scope: Default::default(),
            update_check_hours: trainer::server::DEFAULT_UPDATE_CHECK_HOURS,
            downloads_dir: None,
        };
        let mut state = AppState::server_with(shared_modules, config, hooks).unwrap();
        state.sandbox = Some(shared().sandbox.clone());
        let server = state.server.clone().unwrap();
        let users = (0..users)
            .map(|i| {
                let name = format!("learner{i}");
                let user = server
                    .accounts
                    .create_user(&name, &name, None, &[UserRole::Learner])
                    .unwrap();
                let (secret, _) = server.sessions.create(&user.id).unwrap();
                (format!("trainer_session={secret}"), user.id)
            })
            .collect();
        Server {
            app: app(state.clone()),
            state,
            users,
            clock,
            log,
            _data: data,
            _modules: modules,
        }
    }

    fn user(&self, i: usize) -> String {
        self.users[i].1.clone()
    }

    /// Signs user `i` in again (another session); returns its index.
    fn add_session(&mut self, i: usize) -> usize {
        let id = self.users[i].1.clone();
        let (secret, _) = self
            .state
            .server
            .as_ref()
            .unwrap()
            .sessions
            .create(&id)
            .unwrap();
        self.users.push((format!("trainer_session={secret}"), id));
        self.users.len() - 1
    }

    fn request(&self, user: usize, method: &str, path: &str, body: Value) -> Request<Body> {
        Request::builder()
            .method(method)
            .uri(path)
            .header("host", HOST)
            .header("origin", ORIGIN)
            .header("content-type", "application/json")
            .header(header::COOKIE, &self.users[user].0)
            .body(Body::from(body.to_string()))
            .unwrap()
    }

    async fn send(&self, req: Request<Body>) -> Reply {
        send(&self.app, req).await
    }

    async fn save(&self, user: usize, lesson: &str, file: &str, content: &str) {
        let path = format!("/api/lessons/lim/{lesson}/files/{file}");
        let r = self
            .send(self.request(user, "PUT", &path, json!({ "content": content })))
            .await;
        assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    }

    fn check_req(&self, user: usize) -> Request<Body> {
        self.request(user, "POST", "/api/lessons/lim/py/check", json!({}))
    }

    fn run_req(&self, user: usize, lesson: &str) -> Request<Body> {
        self.request(
            user,
            "POST",
            &format!("/api/lessons/lim/{lesson}/run"),
            json!({}),
        )
    }

    async fn healthz(&self) -> Reply {
        let req = Request::get("/healthz")
            .header("host", "127.0.0.1:8747")
            .body(Body::empty())
            .unwrap();
        self.send(req).await
    }

    fn run_lines(&self) -> Vec<String> {
        self.log
            .lock()
            .unwrap()
            .iter()
            .filter(|l| l.starts_with("sandbox run:"))
            .cloned()
            .collect()
    }
}

async fn send(app: &Router, req: Request<Body>) -> Reply {
    let t = Instant::now();
    let res = app.clone().oneshot(req).await.unwrap();
    let took = t.elapsed();
    let status = res.status();
    let headers = res.headers().clone();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    Reply {
        status,
        headers,
        body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        took,
    }
}

fn retry_after(r: &Reply) -> Option<&str> {
    r.headers
        .get(header::RETRY_AFTER)
        .map(|v| v.to_str().unwrap())
}

/// Sends every request at once and waits for all the replies, in order.
async fn all_at_once(app: &Router, reqs: Vec<Request<Body>>) -> Vec<Reply> {
    let tasks: Vec<_> = reqs
        .into_iter()
        .map(|req| {
            let app = app.clone();
            tokio::spawn(async move { send(&app, req).await })
        })
        .collect();
    let mut out = Vec::new();
    for t in tasks {
        out.push(t.await.unwrap());
    }
    out
}

/// A learner program that holds its slot until the test lets it go (by
/// writing `go` into its run folder's `/tmp`, see [`release_all`]), then
/// prints when it started and ended, by the guest's own clock. A barrier,
/// so no assertion rests on how long anything takes.
const HOLD: &str = "import os, time\nt0 = time.time()\n\
                    while not os.path.exists('/tmp/go'):\n    time.sleep(0.01)\n\
                    print(t0, time.time())\n";

/// Lets every run now in a slot go past [`HOLD`]'s barrier.
fn release_all() {
    for run in runs_now() {
        let _ = std::fs::write(run.join("tmp/go"), b"");
    }
}

/// Waits until `pred` holds for the log's run lines: a condition.
async fn wait_for_lines(s: &Server, what: &str, pred: impl Fn(&[String]) -> bool) {
    let t = Instant::now();
    while !pred(&s.run_lines()) {
        assert!(
            t.elapsed() < Duration::from_secs(30),
            "{what}: {:?}",
            s.run_lines()
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

fn count(lines: &[String], suffix: &str) -> usize {
    lines.iter().filter(|l| l.ends_with(suffix)).count()
}

/// The most intervals that overlap at any instant.
fn max_overlap(spans: &[(f64, f64)]) -> usize {
    let mut edges: Vec<(f64, i32)> = spans.iter().flat_map(|&(a, b)| [(a, 1), (b, -1)]).collect();
    // Ends sort before starts at the same instant.
    edges.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap().then(x.1.cmp(&y.1)));
    let (mut now, mut most) = (0, 0);
    for (_, d) in edges {
        now += d;
        most = most.max(now);
    }
    most as usize
}

fn spawn_send(s: &Server, req: Request<Body>) -> tokio::task::JoinHandle<Reply> {
    let app = s.app.clone();
    tokio::spawn(async move { send(&app, req).await })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn slots_are_bounded() {
    let _g = SERIAL.lock().await;
    let s = Server::new(6);
    for u in 0..6 {
        s.save(u, "py", "main.py", HOLD).await;
    }
    let tasks: Vec<_> = (0..6).map(|u| spawn_send(&s, s.run_req(u, "py"))).collect();
    // Four take the slots and hold them; the other two wait `slot_wait`
    // and are refused, while the four are still held.
    wait_for_runs(4).await;
    wait_for_lines(&s, "two refused as busy", |l| count(l, "outcome busy") == 2).await;
    assert_eq!(runs_now().len(), 4, "never more than 4 at once");
    release_all();
    let mut spans = Vec::new();
    let mut busy = 0;
    for t in tasks {
        let r = t.await.unwrap();
        match r.status {
            StatusCode::OK => {
                let out = r.body["stdout"].as_str().unwrap();
                let t: Vec<f64> = out.split_whitespace().map(|w| w.parse().unwrap()).collect();
                assert_eq!(t.len(), 2, "{}", r.body);
                spans.push((t[0], t[1]));
            }
            StatusCode::SERVICE_UNAVAILABLE => {
                busy += 1;
                assert_eq!(r.body["error"], BUSY_MESSAGE, "{}", r.body);
                assert_eq!(retry_after(&r), Some(BUSY_RETRY));
                // It waited `slot_wait` (tokio's timer) for a slot first.
                assert!(r.took >= Duration::from_secs(1), "{:?}", r.took);
            }
            other => panic!("{other}: {}", r.body),
        }
    }
    assert_eq!(
        (spans.len(), busy),
        (4, 2),
        "4 ran, 2 waited and were refused"
    );
    // All four had started (by the guest's clock) before any was let go.
    assert_eq!(max_overlap(&spans), 4, "{spans:?}");
    // The refused runs never started a guest.
    assert_scratch_empty();
    // Busy is the server's state, not the learner's: the next run works.
    s.save(0, "py", "main.py", "print('again')\n").await;
    let r = s.send(s.run_req(0, "py")).await;
    assert_eq!(
        (r.status, r.body["stdout"].clone()),
        (StatusCode::OK, json!("again\n"))
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn one_run_in_flight_per_user() {
    let _g = SERIAL.lock().await;
    let mut s = Server::new(2);
    // User 0's second session (another browser or device).
    let other_session = s.add_session(0);
    s.save(0, "py", "main.py", HOLD).await;
    let first = spawn_send(&s, s.check_req(0));
    wait_for_runs(1).await;
    // While its check runs: the same session (a check and a Run), and the
    // same user's other session. The quota is keyed on the user.
    for req in [
        s.check_req(0),
        s.run_req(0, "py"),
        s.check_req(other_session),
    ] {
        let r = s.send(req).await;
        assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS, "{}", r.body);
        assert_eq!(r.body["error"], STILL_GOING, "{}", r.body);
        assert!(retry_after(&r).is_some_and(|v| v.parse::<u64>().unwrap() >= 1));
    }
    // Another user is not held up.
    let r = s.send(s.check_req(1)).await;
    assert_eq!(
        (r.status, r.body["passed"].clone()),
        (StatusCode::OK, json!(true)),
        "{}",
        r.body
    );
    release_all();
    let r = first.await.unwrap();
    assert_eq!(
        (r.status, r.body["passed"].clone()),
        (StatusCode::OK, json!(true)),
        "{}",
        r.body
    );
    // Once it's done, the same user runs again.
    s.save(0, "py", "main.py", "print('hi')\n").await;
    let r = s.send(s.check_req(0)).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    // A refused check is not an attempt.
    let attempts = s.state.store.events_for(&s.user(0)).unwrap().len();
    assert_eq!(attempts, 2 * 2, "two checks, each an attempt and a pass");
    // Its own outcome, not `quota`; three refusals inside a minute log once.
    let lines = s.run_lines();
    assert_eq!(count(&lines, "outcome inflight"), 1, "{lines:?}");
    assert_eq!(count(&lines, "outcome quota"), 0, "{lines:?}");
}

/// I-1: a request whose client goes away mid-run still logs its one line
/// when the run ends, and gives back its slot and the user's in-flight
/// mark.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn dropped_request_logs_once_and_releases() {
    let _g = SERIAL.lock().await;
    let s = Server::new(1);
    s.save(0, "py", "main.py", HOLD).await;
    let task = spawn_send(&s, s.run_req(0, "py"));
    wait_for_runs(1).await;
    // The client goes away: the handler's future is dropped.
    task.abort();
    assert!(matches!(task.await, Err(e) if e.is_cancelled()));
    // The orphaned run still holds the user's place until it ends.
    let r = s.send(s.run_req(0, "py")).await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS, "{}", r.body);
    assert!(!s.run_lines().iter().any(|l| l.ends_with("outcome ok")));
    release_all();
    wait_for_lines(&s, "the dropped run's line", |l| {
        count(l, "outcome ok") == 1
    })
    .await;
    let lines = s.run_lines();
    let ok: Vec<&String> = lines.iter().filter(|l| l.ends_with("outcome ok")).collect();
    assert_eq!(ok.len(), 1, "{lines:?}");
    assert!(ok[0].contains(" kind run "), "{lines:?}");
    // The line comes after the release: the slot and the mark are free.
    assert_scratch_empty();
    s.save(0, "py", "main.py", "print('next')\n").await;
    let r = s.send(s.run_req(0, "py")).await;
    assert_eq!(
        (r.status, r.body["stdout"].clone()),
        (StatusCode::OK, json!("next\n")),
        "{}",
        r.body
    );
    assert_eq!(count(&s.run_lines(), "outcome ok"), 2);
}

/// A whole burst of checks from user 0, each passing.
async fn burst(s: &Server) {
    for i in 0..BURST {
        let r = s.send(s.check_req(0)).await;
        assert_eq!(r.status, StatusCode::OK, "run {}: {}", i + 1, r.body);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn quota_refills() {
    let _g = SERIAL.lock().await;
    let s = Server::new(1);
    burst(&s).await;
    // The 11th inside the burst.
    let r = s.send(s.check_req(0)).await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS, "{}", r.body);
    assert_eq!(retry_after(&r), Some("3"));
    assert!(
        r.body["error"].as_str().unwrap().contains("3 seconds"),
        "{}",
        r.body
    );
    // Run is counted with the checks.
    let r = s.send(s.run_req(0, "py")).await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS, "{}", r.body);
    // Not yet: a second short of the refill.
    s.clock.advance(REFILL - Duration::from_secs(1));
    let r = s.send(s.check_req(0)).await;
    assert_eq!(
        (r.status, retry_after(&r)),
        (StatusCode::TOO_MANY_REQUESTS, Some("1"))
    );
    // One more after the refill, and only one.
    s.clock.advance(Duration::from_secs(1));
    let r = s.send(s.check_req(0)).await;
    assert_eq!(
        (r.status, r.body["passed"].clone()),
        (StatusCode::OK, json!(true)),
        "{}",
        r.body
    );
    let r = s.send(s.check_req(0)).await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS, "{}", r.body);
    // A whole burst comes back after 10 refills (33 s in).
    s.clock.advance(REFILL * BURST as u32);
    burst(&s).await;
    let r = s.send(s.check_req(0)).await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS, "{}", r.body);
    // M-1: five refusals so far, one line; the rest are counted.
    let lines = s.run_lines();
    assert_eq!(count(&lines, "outcome quota"), 1, "{lines:?}");
    // Past the minute (63 s in), the next refusal logs again, with the count.
    s.clock.advance(Duration::from_secs(30));
    burst(&s).await;
    let r = s.send(s.check_req(0)).await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS, "{}", r.body);
    let lines = s.run_lines();
    assert_eq!(count(&lines, "outcome quota"), 1, "{lines:?}");
    assert_eq!(count(&lines, "outcome quota suppressed 4"), 1, "{lines:?}");
    // Every run that ran has its own line.
    assert_eq!(count(&lines, "outcome ok"), 3 * BURST + 1, "{lines:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn two_users_never_see_each_others_files() {
    let _g = SERIAL.lock().await;
    let s = Server::new(2);
    let probe = |mark: &str| {
        format!(
            r#"import json, os, time
MARK = '{mark}'
while not os.path.exists('/tmp/go'):
    time.sleep(0.01)
def ls(p):
    try:
        return sorted(os.listdir(p))
    except OSError as e:
        return ['error: ' + type(e).__name__]
texts = {{}}
for name in os.listdir('/work'):
    with open('/work/' + name) as f:
        texts[name] = f.read()
seen = {{'root': ls('/'), 'work': ls('/work'), 'up': ls('/..'), 'tmp': ls('/tmp'),
        'texts': texts}}
open('/tmp/' + MARK, 'w').write(MARK)
print(json.dumps({{'fail': json.dumps(seen)}}))
"#
        )
    };
    let marks = ["alpha-7c1e", "bravo-52d9"];
    for (u, mark) in marks.iter().enumerate() {
        s.save(u, "py", "main.py", &probe(mark)).await;
    }
    let tasks = [
        spawn_send(&s, s.check_req(0)),
        spawn_send(&s, s.check_req(1)),
    ];
    // Both runs are in their slots at once before either looks around.
    wait_for_runs(2).await;
    release_all();
    for (u, t) in tasks.into_iter().enumerate() {
        let r = t.await.unwrap();
        assert_eq!(r.status, StatusCode::OK, "{}", r.body);
        let failure = r.body["failures"][0]
            .as_str()
            .unwrap_or_else(|| panic!("{}", r.body));
        let seen: Value = serde_json::from_str(failure).unwrap_or_else(|_| panic!("{failure}"));
        let (own, other) = (marks[u], marks[1 - u]);
        let all = seen.to_string();
        assert!(all.contains(own), "{all}");
        assert!(
            !all.contains(other),
            "user {u} saw the other's files: {all}"
        );
        assert_eq!(seen["work"], json!(["main.py"]), "{all}");
        // Only the test's own barrier file.
        assert_eq!(seen["tmp"], json!(["go"]), "{all}");
        for dir in ["root", "up"] {
            for name in seen[dir].as_array().unwrap() {
                let name = name.as_str().unwrap();
                assert!(
                    ["lib", "tmp", "work", "module"].contains(&name) || name.starts_with("error"),
                    "{dir} lists {name}: {all}"
                );
            }
        }
    }
    assert_scratch_empty();
}

/// The bombs of Task 2's escape suite, as a learner's `main.py`.
const BOMBS: &[(&str, &str)] = &[
    ("cpu loop", "while True: pass\n"),
    ("sleep", "import time\ntime.sleep(10**6)\n"),
    ("memory", "l = []\nwhile True: l.append(bytearray(2**20))\n"),
    ("one big string", "s = 'x' * 10**9\n"),
    (
        "recursion",
        "import sys\nsys.setrecursionlimit(1000000)\ndef f(n): return f(n + 1)\nf(0)\n",
    ),
    (
        "output flood",
        "import sys\nchunk = 'x' * (1 << 20)\nfor _ in range(100):\n    sys.stdout.write(chunk)\n",
    ),
    (
        "handle flood",
        "import os\nfds = []\nfor i in range(10000):\n    fds.append(os.open('/tmp/f%d' % (i % 4), os.O_CREAT | os.O_RDONLY))\n",
    ),
    (
        "scratch writer",
        "f = open('/tmp/big', 'wb')\nwhile True: f.write(b'x' * (1 << 20)); f.flush()\n",
    ),
    (
        "many files",
        "i = 0\nwhile True:\n    open('/work/f%d' % i, 'wb').write(b'x' * 65536); i += 1\n",
    ),
    (
        "unlinked file",
        "import os\nf = open('/tmp/hidden', 'wb')\nos.unlink('/tmp/hidden')\nwhile True: f.write(b'x' * (1 << 20)); f.flush()\n",
    ),
    (
        "processes",
        "import os, subprocess\ntry: os.fork()\nexcept BaseException: pass\nsubprocess.run(['/bin/sh', '-c', 'true'])\n",
    ),
    (
        "network",
        "import socket\nsocket.create_connection(('127.0.0.1', 9), timeout=1)\n",
    ),
];

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn server_survives_every_bomb() {
    let _g = SERIAL.lock().await;
    let s = Server::new(2);
    assert_eq!(shared().sandbox.refresh_health().await, Ok(()));
    for (name, bomb) in BOMBS {
        // A fresh bucket each round: the quota is not what this tests.
        s.clock.advance(REFILL * BURST as u32);
        s.save(0, "py", "main.py", bomb).await;
        // The bomb as a Run, and another learner's normal check beside it.
        let replies = all_at_once(&s.app, vec![s.run_req(0, "py"), s.check_req(1)]).await;
        let (bombed, normal) = (&replies[0], &replies[1]);
        assert_eq!(bombed.status, StatusCode::OK, "{name}: {}", bombed.body);
        let failed = bombed.body["exit_code"] != json!(0) || bombed.body["truncated"] == true;
        assert!(failed, "{name}: {}", bombed.body);
        assert_eq!(normal.status, StatusCode::OK, "{name}: {}", normal.body);
        // In a dev run every slot is on one file system, so the bomb's
        // unlinked file may count against the neighbour's budget too (over,
        // never under: `unlinked_open_bytes`), which fails it closed. On the
        // server each slot is its own tmpfs and this can't happen.
        let cross_talk = *name == "unlinked file"
            && normal.body["failures"].to_string().contains(WROTE_TOO_MUCH);
        assert!(
            normal.body["passed"] == true || cross_talk,
            "{name}: {}",
            normal.body
        );
        assert_scratch_empty();
        assert_eq!(shared().sandbox.refresh_health().await, Ok(()), "{name}");
        let h = s.healthz().await;
        assert_eq!(h.status, StatusCode::OK, "{name}: {}", h.body);
        assert_eq!(h.body["sandbox"], "ok", "{name}: {}", h.body);
        let r = s.send(s.check_req(1)).await;
        assert_eq!(r.body["passed"], true, "after {name}: {}", r.body);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn scratch_full_fails_closed() {
    let _g = SERIAL.lock().await;
    let s = Server::new(1);
    // The check fills its scratch space to the cap.
    let filler = "f = open('/tmp/fill', 'wb')\nwhile True: f.write(b'x' * (1 << 20)); f.flush()\n";
    s.save(0, "py", "main.py", filler).await;
    let r = s.send(s.check_req(0)).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert_eq!(r.body["passed"], false, "{}", r.body);
    let failures = r.body["failures"].to_string();
    assert!(failures.contains(WROTE_TOO_MUCH), "{failures}");
    // Cleaned up, and the next run works.
    assert_scratch_empty();
    s.save(0, "py", "main.py", "print('fine')\n").await;
    let r = s.send(s.check_req(0)).await;
    assert_eq!(r.body["passed"], true, "{}", r.body);
    let r = s.send(s.run_req(0, "py")).await;
    assert_eq!(r.body["stdout"], "fine\n", "{}", r.body);
    assert_scratch_empty();
}

/// C-b: with every slot held by learner runs, the periodic self-test
/// can't get one. That is "not run", not "failed": the last pass stands
/// (until `self_test_max_age`), so `/healthz` stays 200.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn busy_self_test_keeps_health() {
    let _g = SERIAL.lock().await;
    let s = Server::new(4);
    let sb = &shared().sandbox;
    assert_eq!(sb.refresh_health().await, Ok(()));
    for u in 0..4 {
        s.save(u, "py", "main.py", HOLD).await;
    }
    let hogs: Vec<_> = (0..4).map(|u| spawn_send(&s, s.run_req(u, "py"))).collect();
    wait_for_runs(4).await;
    let before = sb.self_tests_run();
    let forced = sb.refresh_health().await;
    assert_eq!(
        sb.self_tests_run(),
        before,
        "every slot was held: it didn't run"
    );
    assert_eq!(forced, Ok(()), "a busy self-test keeps the last pass");
    assert_eq!(sb.health(), Ok(()));
    let h = s.healthz().await;
    assert_eq!(h.status, StatusCode::OK, "{}", h.body);
    release_all();
    for h in hogs {
        assert_eq!(h.await.unwrap().status, StatusCode::OK);
    }
    assert_eq!(sb.refresh_health().await, Ok(()));
    assert_eq!(sb.self_tests_run(), before + 1, "with a free slot it ran");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn run_log_has_no_content() {
    let _g = SERIAL.lock().await;
    let s = Server::new(1);
    let file_secret = "FILE-SECRET-3f9a";
    let out_secret = "OUTPUT-SECRET-8d2b";
    s.save(
        0,
        "py",
        "main.py",
        &format!("# {file_secret}\nprint('{out_secret}')\n"),
    )
    .await;
    s.save(
        0,
        "sql",
        "query.sql",
        &format!("SELECT '{out_secret}'; -- {file_secret}\n"),
    )
    .await;
    assert_eq!(s.send(s.check_req(0)).await.body["passed"], true);
    let r = s.send(s.run_req(0, "py")).await;
    assert!(
        r.body["stdout"].as_str().unwrap().contains(out_secret),
        "{}",
        r.body
    );
    let r = s.send(s.run_req(0, "sql")).await;
    assert!(
        r.body["stdout"].as_str().unwrap().contains(out_secret),
        "{}",
        r.body
    );
    s.save(0, "py", "main.py", "while True: pass\n").await;
    let r = s.send(s.run_req(0, "py")).await;
    assert_eq!(r.body["timed_out"], true, "{}", r.body);

    let user = s.user(0);
    let lines = s.run_lines();
    let expected = [
        ("lim/py", "check", "ok"),
        ("lim/py", "run", "ok"),
        ("lim/sql", "sql", "ok"),
        ("lim/py", "run", "timeout"),
    ];
    assert_eq!(lines.len(), expected.len(), "{lines:?}");
    for (line, (lesson, kind, outcome)) in lines.iter().zip(expected) {
        let words: Vec<&str> = line.split(' ').collect();
        // Exactly: the id fields, the duration, the slot wait and the outcome.
        assert_eq!(
            words.len(),
            14,
            "sandbox run: user U lesson L kind K ms N wait W outcome O: {line}"
        );
        assert_eq!(&words[..3], ["sandbox", "run:", "user"], "{line}");
        assert_eq!(words[3], user, "{line}");
        assert_eq!((words[4], words[5]), ("lesson", lesson), "{line}");
        assert_eq!((words[6], words[7]), ("kind", kind), "{line}");
        assert_eq!(words[8], "ms", "{line}");
        let took: u64 = words[9].parse().expect(line);
        assert_eq!(words[10], "wait", "{line}");
        let waited: u64 = words[11].parse().expect(line);
        assert!(waited <= took, "{line}");
        assert_eq!((words[12], words[13]), ("outcome", outcome), "{line}");
    }
    for line in s.log.lock().unwrap().iter() {
        assert!(
            !line.contains(file_secret) && !line.contains(out_secret),
            "content in the log: {line}"
        );
    }
}
