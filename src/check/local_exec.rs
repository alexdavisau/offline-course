//! The local app's executor (Plan 10, design section 3.3): a lesson's
//! `python` check scripts run in the built-in sandbox, the same wasmtime
//! sandbox and Python the server uses, so a downloaded course's checks
//! can't reach the rest of the computer and every machine marks work with
//! one Python. Everything else stays native ([`NativeExec`]): the learner's
//! Run on their own Python, SQL through rusqlite, and `command` checks,
//! which have to look at the real machine.
//!
//! The sandbox runs with `dev_scratch`: macOS and Windows have no tmpfs to
//! cap each slot, so the scratch budget walk is the only limit on a run's
//! disk use.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

use super::command::ProcessOutput;
use super::exec::{Exec, NativeExec, SqlFailure, SqlResult};
use super::sqlrun::SqlRunOutput;
use super::CheckContext;
use crate::sandbox::{RunOutcome, Sandbox, SandboxConfig, SandboxExec};

/// What a `python` check says when the app has no built-in Python.
pub const MISSING_RUNTIME: &str = "the built-in Python is missing: reinstall the app";

/// Run folders under the data folder.
pub const SCRATCH_DIR: &str = "sandbox-scratch";

/// Runs at once in the local app: one learner, and a second for a check
/// started while another is still going.
pub const LOCAL_SLOTS: usize = 2;

/// Where the built-in Python is looked for, first match wins: the
/// `--sandbox-runtime` flag; `$TRAINER_PYTHON_WASI` (a development
/// checkout, the tests); then beside the program, as each package lays it
/// out: `<exe dir>/python-wasi/runtime` (Windows and the plain archives),
/// `<exe dir>/../share/offline-course/python-wasi/runtime` (Linux packages)
/// and `<exe dir>/../Resources/python-wasi/runtime` (the macOS app). The
/// flag is taken as given, so a wrong one is reported, not passed over;
/// any other candidate counts when it holds `python.wasm`.
pub fn find_runtime(
    flag: Option<&Path>,
    env: &dyn Fn(&str) -> Option<String>,
    exe: Option<&Path>,
) -> Option<PathBuf> {
    if let Some(flag) = flag {
        return Some(flag.to_path_buf());
    }
    let mut candidates: Vec<PathBuf> = Vec::new();
    candidates.extend(
        env("TRAINER_PYTHON_WASI")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from),
    );
    if let Some(dir) = exe.and_then(Path::parent) {
        candidates.push(dir.join("python-wasi/runtime"));
        candidates.push(dir.join("../share/offline-course/python-wasi/runtime"));
        candidates.push(dir.join("../Resources/python-wasi/runtime"));
    }
    candidates
        .into_iter()
        .find(|d| d.join("python.wasm").is_file())
}

/// The local app's sandbox: the runtime [`find_runtime`] finds, checked
/// against the hashes this build records (as `serve` checks it), with
/// [`LOCAL_SLOTS`] slots in `<data_dir>/sandbox-scratch`. `Err` is why
/// there is none, for the console; the app still starts, and each `python`
/// check then fails with [`MISSING_RUNTIME`].
pub fn start_sandbox(flag: Option<&Path>, data_dir: &Path) -> Result<Arc<Sandbox>, String> {
    let exe = std::env::current_exe().ok();
    let runtime = find_runtime(flag, &|k| std::env::var(k).ok(), exe.as_deref())
        .ok_or_else(|| MISSING_RUNTIME.to_string())?;
    crate::sandbox::verify_runtime(&runtime).map_err(|e| format!("{MISSING_RUNTIME} ({e:#})"))?;
    let scratch = data_dir.join(SCRATCH_DIR);
    crate::platform::dir_builder(0o700)
        .recursive(true)
        .create(&scratch)
        .map_err(|e| format!("could not make {}: {e}", scratch.display()))?;
    let mut cfg = SandboxConfig::new(&runtime, &scratch);
    cfg.slots = LOCAL_SLOTS;
    cfg.dev_scratch = true;
    Sandbox::new(cfg).map_err(|e| format!("{e:#}"))
}

/// `python` checks in the sandbox; everything else as [`NativeExec`].
pub struct LocalExec {
    native: NativeExec,
    /// `None` when the app has no built-in Python, or the request runs no
    /// check script.
    sandbox: Option<SandboxExec>,
    /// A `python` check found no built-in Python.
    missing: AtomicBool,
}

impl LocalExec {
    pub fn new(sandbox: Option<SandboxExec>) -> Self {
        Self {
            native: NativeExec,
            sandbox,
            missing: AtomicBool::new(false),
        }
    }

    /// Whether a run couldn't be set up, or found no built-in Python: the
    /// app's fault, not the learner's, so the attempt never counts as a
    /// wrong answer.
    pub fn fault(&self) -> bool {
        self.missing.load(Ordering::Relaxed)
            || self
                .sandbox
                .as_ref()
                .is_some_and(|s| s.outcome() == Some(RunOutcome::Error))
    }
}

impl Exec for LocalExec {
    fn python(
        &self,
        ctx: &CheckContext,
        script: &Path,
        args: &[String],
        timeout_secs: u64,
    ) -> Result<ProcessOutput, String> {
        match &self.sandbox {
            Some(s) => s.python(ctx, script, args, timeout_secs),
            None => {
                self.missing.store(true, Ordering::Relaxed);
                Err(MISSING_RUNTIME.to_string())
            }
        }
    }

    fn check_secs(&self, timeout_secs: u64) -> u64 {
        match &self.sandbox {
            Some(s) => s.check_secs(timeout_secs),
            None => timeout_secs,
        }
    }

    fn set_deadline(&self, deadline: Option<Instant>) -> Option<Instant> {
        self.sandbox.as_ref().and_then(|s| s.set_deadline(deadline))
    }

    // `work_files` stays `None`: SQL checks and Run read the working copy.

    fn runs_host_programs(&self) -> bool {
        self.native.runs_host_programs()
    }

    fn python_run(
        &self,
        ctx: &CheckContext,
        file: &str,
        timeout_secs: u64,
    ) -> Result<ProcessOutput, String> {
        self.native.python_run(ctx, file, timeout_secs)
    }

    fn sql(
        &self,
        ctx: &CheckContext,
        seed_sql: &str,
        query_sql: &str,
    ) -> Result<SqlResult, SqlFailure> {
        self.native.sql(ctx, seed_sql, query_sql)
    }

    fn sql_run(
        &self,
        ctx: &CheckContext,
        seed_sql: &str,
        script_sql: &str,
        echo: bool,
        timeout_secs: u64,
    ) -> Result<SqlRunOutput, String> {
        self.native
            .sql_run(ctx, seed_sql, script_sql, echo, timeout_secs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn runtime_at(dir: &Path) -> PathBuf {
        std::fs::create_dir_all(dir).unwrap();
        std::fs::write(dir.join("python.wasm"), b"").unwrap();
        dir.to_path_buf()
    }

    #[test]
    fn runtime_lookup_order() {
        let t = tempfile::tempdir().unwrap();
        let root = t.path();
        let exe = root.join("app/bin/trainer");
        std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
        let none = |_: &str| None;
        assert_eq!(find_runtime(None, &none, Some(&exe)), None);
        assert_eq!(find_runtime(None, &none, None), None);

        let mac = runtime_at(&root.join("app/Resources/python-wasi/runtime"));
        let found = find_runtime(None, &none, Some(&exe)).unwrap();
        assert_eq!(found, root.join("app/bin/../Resources/python-wasi/runtime"));
        assert_eq!(found.canonicalize().unwrap(), mac.canonicalize().unwrap());

        runtime_at(&root.join("app/share/offline-course/python-wasi/runtime"));
        assert_eq!(
            find_runtime(None, &none, Some(&exe)).unwrap(),
            root.join("app/bin/../share/offline-course/python-wasi/runtime")
        );

        let beside = runtime_at(&root.join("app/bin/python-wasi/runtime"));
        assert_eq!(find_runtime(None, &none, Some(&exe)).unwrap(), beside);

        let env_dir = runtime_at(&root.join("env"));
        let env_s = env_dir.to_string_lossy().into_owned();
        let env = move |k: &str| (k == "TRAINER_PYTHON_WASI").then(|| env_s.clone());
        assert_eq!(find_runtime(None, &env, Some(&exe)).unwrap(), env_dir);
        // An empty variable is no setting.
        let empty = |_: &str| Some(String::new());
        assert_eq!(find_runtime(None, &empty, Some(&exe)).unwrap(), beside);

        let flag = runtime_at(&root.join("flag"));
        assert_eq!(find_runtime(Some(&flag), &env, Some(&exe)).unwrap(), flag);
        // The flag is taken as given, so a wrong one is reported.
        let bare = root.join("bare");
        assert_eq!(find_runtime(Some(&bare), &env, Some(&exe)).unwrap(), bare);
    }

    #[test]
    fn a_wrong_flag_is_reported() {
        let t = tempfile::tempdir().unwrap();
        let flag = t.path().join("nowhere");
        let e = start_sandbox(Some(&flag), t.path()).err().unwrap();
        assert!(e.starts_with(MISSING_RUNTIME), "{e}");
        assert!(e.contains("nowhere"), "{e}");
    }
}
