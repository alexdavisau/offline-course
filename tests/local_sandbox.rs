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
use trainer::check::local_exec::MISSING_RUNTIME;
use trainer::module::load_modules;
use trainer::sandbox::{Sandbox, SandboxConfig};
use trainer::web::{app, AppState, SharedModules};

#[path = "support/runtime.rs"]
mod support;

const HOST: &str = "127.0.0.1:4799";
const ORIGIN: &str = "http://127.0.0.1:4799";

/// Host files a check script must not be able to read: one exists on any
/// computer the tests run on.
const HOST_FILES: [&str; 2] = ["/etc/hostname", r"C:\Windows\win.ini"];

/// Fails when it can read a host file or the working copy's `main.py` has
/// no `hello`.
const CHECK: &str = r#"import json
import os

for p in ("/etc/hostname", r"C:\Windows\win.ini"):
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

fn fixture(sandbox: Option<Arc<Sandbox>>) -> Fixture {
    let (mods_dir, data) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    module(&mods_dir.path().join("box"));
    let (mods, errors) = load_modules(mods_dir.path());
    assert!(errors.is_empty(), "{errors:?}");
    let shared = Arc::new(SharedModules::new(mods, errors));
    let state = AppState::local(shared, data.path(), 4799, sandbox).unwrap();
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
    let f = fixture(Some(sandbox()));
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
    let f = fixture(Some(sandbox()));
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
        "the built-in Python is missing: reinstall the app"
    );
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
    let mut seen = Vec::new();
    let started = loop {
        match lines.next() {
            Some(Ok(line)) => {
                let up = line.starts_with("Training is running at");
                seen.push(line);
                if up {
                    break true;
                }
            }
            _ => break false,
        }
    };
    let _ = child.kill();
    let _ = child.wait();
    assert!(started, "{seen:?}");
    assert!(
        seen.iter().any(|l| l.contains(MISSING_RUNTIME)),
        "the missing runtime isn't named: {seen:?}"
    );
}
