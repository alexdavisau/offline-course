//! Plan 10 Task 5: the local app runs `python` check scripts in the
//! built-in sandbox (design section 3.3), while the learner's own Run still
//! uses the Python installed on the computer.
#![cfg(all(feature = "local", feature = "sandbox"))]

use std::fs;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, OnceLock};

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;
use trainer::check::local_exec::{
    start_sandbox, BuiltInPython, COULD_NOT_START, MISSING_RUNTIME, SCRATCH_DIR,
};
use trainer::module::load_modules;
use trainer::sandbox::{Sandbox, SandboxConfig, FETCH_HINT};
use trainer::web::{app, AppState, SharedModules};

#[path = "support/runtime.rs"]
mod support;

const HOST: &str = "127.0.0.1:4799";
const ORIGIN: &str = "http://127.0.0.1:4799";

/// Host files a check script must not be able to read: one exists on any
/// computer the tests run on (macOS has no /etc/hostname, but has /etc/hosts).
const HOST_FILES: [&str; 3] = ["/etc/hostname", "/etc/hosts", r"C:\Windows\win.ini"];

/// Fails when it can read a host file or the working copy's `main.py` has
/// no `hello`.
const CHECK: &str = r#"import json
import os

for p in ("/etc/hostname", "/etc/hosts", r"C:\Windows\win.ini"):
    try:
        with open(p) as f:
            f.read()
    except OSError:
        continue
    print(json.dumps({"fail": f"the check read {p}"}))
    raise SystemExit
src = open(os.path.join(os.environ["WORK_DIR"], "main.py")).read()
if "hello" not in src:
    print(json.dumps({"fail": "main.py has no hello"}))
"#;

/// One editor lesson: a `python` check ([`CHECK`]) and a Python Run.
fn module(root: &Path) {
    let lesson = root.join("01-ch/01-code");
    fs::create_dir_all(&lesson).unwrap();
    fs::create_dir_all(root.join("solutions/01-ch/01-code")).unwrap();
    fs::write(
        root.join("module.toml"),
        "id = \"box\"\nversion = \"0.1.0\"\ntitle = \"Box\"\nkind = \"tech\"\nsummary = \"A fixture.\"\n",
    )
    .unwrap();
    fs::write(root.join("01-ch/_chapter.md"), "# Chapter\n").unwrap();
    fs::write(
        lesson.join("lesson.md"),
        "+++\nkey = \"code\"\nwork_area = \"editor\"\neditable = [\"main.py\"]\n\n[check]\ntype = \"python\"\nscript = \"check.py\"\n\n[run]\npython = \"main.py\"\n+++\n# Code\n\n## Concept\n\nA concept.\n\n## Example\n\nAn example.\n\n## Try it\n\nTry it.\n\n## Hint\n\nA hint.\n\n## Check\n\nChecked.\n",
    )
    .unwrap();
    fs::write(lesson.join("check.py"), CHECK).unwrap();
    fs::write(lesson.join("main.py"), "print('hello')\n").unwrap();
    fs::write(
        root.join("solutions/01-ch/01-code/main.py"),
        "print('hello')\n",
    )
    .unwrap();
}

fn sandbox() -> Arc<Sandbox> {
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

struct Fixture {
    app: Router,
    state: AppState,
    _dirs: (tempfile::TempDir, tempfile::TempDir),
}

fn fixture(python: Option<Arc<BuiltInPython>>) -> Fixture {
    let (mods_dir, data) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    module(&mods_dir.path().join("box"));
    let (mods, errors) = load_modules(mods_dir.path());
    assert!(errors.is_empty(), "{errors:?}");
    let shared = Arc::new(SharedModules::new(mods, errors));
    let state = AppState::local(shared, data.path(), 4799, python).unwrap();
    state.store.create_learner("Alex").unwrap();
    Fixture {
        app: app(state.clone()),
        state,
        _dirs: (mods_dir, data),
    }
}

impl Fixture {
    async fn post(&self, path: &str) -> (StatusCode, Value) {
        let req = Request::post(path)
            .header("host", HOST)
            .header("origin", ORIGIN)
            .header("content-type", "application/json")
            .body(Body::from("{}"))
            .unwrap();
        let res = self.app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    async fn check(&self) -> Value {
        let (status, v) = self.post("/api/lessons/box/code/check").await;
        assert_eq!(status, StatusCode::OK, "{v}");
        v
    }

    async fn preview(&self) -> Value {
        let (status, v) = self.post("/api/lessons/box/code/preview-check").await;
        assert_eq!(status, StatusCode::OK, "{v}");
        v
    }

    /// Writes the learner's `main.py` in their working copy.
    fn write_main(&self, text: &str) {
        let set = self.state.modules.snapshot();
        let m = set.modules.iter().find(|m| m.id == "box").unwrap();
        let l = m.lessons().next().unwrap();
        let who = self.state.store.learners().unwrap().remove(0);
        self.state.workspace.ensure(&who.id, m, l).unwrap();
        self.state
            .workspace
            .write(&who.id, m, l, "main.py", text)
            .unwrap();
    }
}

fn failures(v: &Value) -> Vec<String> {
    v["failures"]
        .as_array()
        .map(|a| a.iter().map(|f| f.as_str().unwrap().to_string()).collect())
        .unwrap_or_default()
}

#[tokio::test(flavor = "multi_thread")]
async fn local_python_check_runs_in_sandbox() {
    assert!(
        HOST_FILES.iter().any(|p| Path::new(p).is_file()),
        "the test needs one of {HOST_FILES:?} on this computer"
    );
    let f = fixture(Some(BuiltInPython::ready(sandbox())));
    // It can't read the host file, and it reads the working copy's main.py.
    let v = f.check().await;
    assert_eq!(v["passed"], true, "{v}");
    f.write_main("print('bye')\n");
    let v = f.check().await;
    assert_eq!(v["passed"], false, "{v}");
    assert_eq!(failures(&v), ["main.py has no hello"], "{v}");
}

#[tokio::test(flavor = "multi_thread")]
async fn local_run_uses_native_python() {
    let f = fixture(Some(BuiltInPython::ready(sandbox())));
    f.write_main("import sys\nprint(sys.executable)\n");
    let (status, v) = f.post("/api/lessons/box/code/run").await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let exe = v["stdout"].as_str().unwrap().trim().to_string();
    assert!(Path::new(&exe).is_file(), "not a host program: {v}");
    let runtime = fs::canonicalize(support::runtime_dir()).unwrap();
    let exe = fs::canonicalize(&exe).unwrap();
    assert!(!exe.starts_with(&runtime), "{exe:?} is in {runtime:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn missing_runtime_fails_plainly() {
    let f = fixture(None);
    let v = f.check().await;
    assert_eq!(v["passed"], false, "{v}");
    assert_eq!(failures(&v), [MISSING_RUNTIME], "{v}");
    assert_eq!(
        MISSING_RUNTIME,
        "the built-in Python is missing: reinstall the app, or for a build from source set TRAINER_PYTHON_WASI (see the README)"
    );
}

/// Preview runs the solution's check script in the sandbox too: it can't
/// read the host file.
#[tokio::test(flavor = "multi_thread")]
async fn preview_python_check_runs_in_sandbox() {
    assert!(HOST_FILES.iter().any(|p| Path::new(p).is_file()));
    let f = fixture(Some(BuiltInPython::ready(sandbox())));
    let v = f.preview().await;
    assert_eq!(v["passed"], true, "{v}");
    let f = fixture(None);
    let v = f.preview().await;
    assert_eq!(failures(&v), [MISSING_RUNTIME], "{v}");
}

/// A check that comes while the built-in Python is starting waits for it,
/// and passes once it is ready.
#[tokio::test(flavor = "multi_thread")]
async fn a_check_waits_while_python_starts() {
    // Made here, not on the thread below: with no Python runtime this panics
    // at once with the reason. On the thread, the panic left the start
    // unsettled and the check waited for ever.
    let sandbox = sandbox();
    let python = BuiltInPython::starting();
    let f = fixture(Some(python.clone()));
    let ready = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(500));
        python.finish(Ok(sandbox));
    });
    let began = std::time::Instant::now();
    // A time limit as well, so no other fault can hang the test run.
    let v = tokio::time::timeout(std::time::Duration::from_secs(120), f.check())
        .await
        .expect("the check was still waiting for the built-in Python after 120 s");
    ready.join().unwrap();
    assert_eq!(v["passed"], true, "{v}");
    assert!(began.elapsed() >= std::time::Duration::from_millis(500));
}

/// A start that failed: every check says why, plainly.
#[tokio::test(flavor = "multi_thread")]
async fn a_failed_start_reads_plainly() {
    let data = tempfile::tempdir().unwrap();
    // The scratch folder can't be made: a file is in the way.
    fs::write(data.path().join(SCRATCH_DIR), b"").unwrap();
    let why = start_sandbox(Some(&support::runtime_dir()), data.path())
        .err()
        .unwrap();
    assert!(
        why.learner.starts_with(&format!("{COULD_NOT_START}: ")),
        "{why:?}"
    );
    assert!(!why.learner.contains(FETCH_HINT), "{why:?}");
    let python = BuiltInPython::starting();
    python.finish(Err(why.learner.clone()));
    let f = fixture(Some(python));
    let v = f.check().await;
    assert_eq!(failures(&v), [why.learner], "{v}");
}

/// The compiled module is kept in the data folder: the second start loads
/// it, and a cache file that doesn't match its recorded digest is compiled
/// again and rewritten.
#[test]
fn the_compiled_module_is_cached() {
    let cache = tempfile::tempdir().unwrap();
    let start = || {
        let scratch = tempfile::tempdir().unwrap();
        let mut cfg = SandboxConfig::new(support::runtime_dir(), scratch.path());
        cfg.dev_scratch = true;
        cfg.module_cache = Some(cache.path().to_path_buf());
        Sandbox::new(cfg).unwrap().module_from_cache()
    };
    let files = |ext: &str| -> Vec<std::path::PathBuf> {
        fs::read_dir(cache.path())
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|x| x == ext))
            .collect()
    };
    assert!(!start(), "a cold cache compiles");
    let (module, digest) = (files("cwasm"), files("sha256"));
    assert_eq!((module.len(), digest.len()), (1, 1));
    assert!(start(), "a warm cache loads");
    // One byte changed: compiled again, and the cache rewritten.
    let mut bytes = fs::read(&module[0]).unwrap();
    let mid = bytes.len() / 2;
    bytes[mid] ^= 0xff;
    fs::write(&module[0], &bytes).unwrap();
    assert!(!start(), "a changed cache file compiles");
    assert!(start(), "and was rewritten");
    // A digest that doesn't match: the same.
    fs::write(&digest[0], "0".repeat(64)).unwrap();
    assert!(!start());
    assert!(start());
}

/// `trainer local` with no runtime anywhere still starts.
#[test]
fn app_starts_without_a_runtime() {
    let (mods_dir, data) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    module(&mods_dir.path().join("box"));
    let mut child = Command::new(env!("CARGO_BIN_EXE_trainer"))
        .args(["local", "--port", "0", "--modules"])
        .arg(mods_dir.path())
        .arg("--data-dir")
        .arg(data.path())
        .env_remove("TRAINER_PYTHON_WASI")
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let mut seen: Vec<String> = Vec::new();
    // It listens, then says (from the background start) why it has no
    // built-in Python.
    let up = |seen: &[String]| seen.iter().any(|l| l.starts_with("Training is running at"));
    let named = |seen: &[String]| seen.iter().any(|l| l.contains(MISSING_RUNTIME));
    while !(up(&seen) && named(&seen)) {
        match lines.next() {
            Some(Ok(line)) => seen.push(line),
            _ => break,
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    assert!(up(&seen), "{seen:?}");
    assert!(named(&seen), "the missing runtime isn't named: {seen:?}");
}
