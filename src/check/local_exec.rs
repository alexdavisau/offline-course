//! The local app's executor (Plan 10, design section 3.3): a lesson's
//! `python` check scripts run in the built-in sandbox, the same wasmtime
//! sandbox and Python the server uses, so a downloaded course's checks
//! can't reach the rest of the computer and every machine marks work with
//! one Python. Everything else stays native ([`NativeExec`]): the learner's
//! Run on their own Python, SQL through rusqlite, and `command` checks,
//! which have to look at the real machine.
//!
//! The app listens first and starts the sandbox in the background
//! ([`BuiltInPython::start`]): compiling `python.wasm` takes about 30 s, so
//! the compiled module is cached in `<data dir>/sandbox-cache`, and a check
//! that arrives before it is ready waits for it.
//!
//! The sandbox runs with `dev_scratch`: macOS and Windows have no tmpfs to
//! cap each slot, so the scratch budget walk is the only limit on a run's
//! disk use.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Instant;

use super::command::ProcessOutput;
use super::exec::{Exec, NativeExec, SqlFailure, SqlResult};
use super::sqlrun::SqlRunOutput;
use super::CheckContext;
use crate::module::{Lesson, Module};
use crate::sandbox::{LessonInputs, RunOutcome, Sandbox, SandboxConfig, SandboxExec, FETCH_HINT};

/// What a `python` check says when the app has no built-in Python.
pub const MISSING_RUNTIME: &str = "the built-in Python is missing: reinstall the app, or for a build from source set TRAINER_PYTHON_WASI (see the README)";

/// How a `python` check starts when the built-in Python is there but its
/// sandbox couldn't start; the reason follows.
pub const COULD_NOT_START: &str = "the built-in Python could not start";

/// The variable a development checkout (and the tests) names its runtime
/// with.
pub const RUNTIME_VAR: &str = "TRAINER_PYTHON_WASI";

/// Run folders under the data folder.
pub const SCRATCH_DIR: &str = "sandbox-scratch";

/// The compiled `python.wasm` under the data folder.
pub const CACHE_DIR: &str = "sandbox-cache";

/// Runs at once in the local app: one learner, and a second for a check
/// started while another is still going.
pub const LOCAL_SLOTS: usize = 2;

/// Why the app has no built-in Python: what a `python` check says
/// (`learner`, never developer instructions), and the whole story for the
/// console (`detail`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unavailable {
    pub learner: String,
    pub detail: String,
}

impl Unavailable {
    fn missing(why: impl std::fmt::Display) -> Self {
        Self {
            learner: MISSING_RUNTIME.to_string(),
            detail: format!("{MISSING_RUNTIME} ({why})"),
        }
    }
}

/// The runtime [`choose_runtime`] chose, and why `$TRAINER_PYTHON_WASI`
/// was passed over on the way, for the console.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chosen {
    pub dir: PathBuf,
    pub passed_over: Option<String>,
}

/// The built-in Python's runtime folder, first match wins:
/// - the `--sandbox-runtime` flag, taken as given: a wrong one is
///   reported, never passed over;
/// - `$TRAINER_PYTHON_WASI` (a development checkout, the tests), when it
///   holds `python.wasm` and passes `verify`; otherwise the next ones are
///   tried, and the console says why it was passed over;
/// - beside the program, as each package lays it out, the first that
///   holds `python.wasm`: `<exe dir>/python-wasi/runtime` (Windows and the
///   plain archives), `<exe dir>/../share/offline-course/python-wasi/runtime`
///   (Linux packages), `<exe dir>/../Resources/python-wasi/runtime` (the
///   macOS app).
///
/// `verify` is the check against the hashes this build records
/// ([`crate::sandbox::verify_runtime`]).
pub fn choose_runtime(
    flag: Option<&Path>,
    env: &dyn Fn(&str) -> Option<String>,
    exe: Option<&Path>,
    verify: &dyn Fn(&Path) -> anyhow::Result<()>,
) -> Result<Chosen, Unavailable> {
    if let Some(flag) = flag {
        return match verify(flag) {
            Ok(()) => Ok(Chosen {
                dir: flag.to_path_buf(),
                passed_over: None,
            }),
            Err(e) => Err(Unavailable::missing(format_args!(
                "--sandbox-runtime {}: {e:#}",
                flag.display()
            ))),
        };
    }
    let mut passed_over = Vec::new();
    if let Some(dir) = env(RUNTIME_VAR)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
    {
        let why = if dir.join("python.wasm").is_file() {
            match verify(&dir) {
                Ok(()) => {
                    return Ok(Chosen {
                        dir,
                        passed_over: None,
                    })
                }
                Err(e) => format!("{e:#}"),
            }
        } else {
            "it holds no python.wasm".to_string()
        };
        passed_over.push(format!(
            "{RUNTIME_VAR}={} was passed over: {why}",
            dir.display()
        ));
    }
    let packaged = exe.and_then(Path::parent).map(|dir| {
        [
            dir.join("python-wasi/runtime"),
            dir.join("../share/offline-course/python-wasi/runtime"),
            dir.join("../Resources/python-wasi/runtime"),
        ]
    });
    let found = packaged
        .into_iter()
        .flatten()
        .find(|d| d.join("python.wasm").is_file());
    let why = match found {
        Some(dir) => match verify(&dir) {
            Ok(()) => {
                return Ok(Chosen {
                    dir,
                    passed_over: passed_over.pop(),
                })
            }
            Err(e) => format!("{e:#}"),
        },
        None => "none was installed with the app".to_string(),
    };
    passed_over.push(why);
    Err(Unavailable::missing(passed_over.join("; ")))
}

/// What a check says when the sandbox's own start failed with `e`: the
/// missing runtime when the runtime is at fault (its message carries
/// [`FETCH_HINT`], which is for developers), otherwise
/// [`COULD_NOT_START`] and the reason.
fn could_not_start(e: &anyhow::Error) -> Unavailable {
    let detail = format!("{e:#}");
    if detail.contains(FETCH_HINT) {
        return Unavailable {
            learner: MISSING_RUNTIME.to_string(),
            detail,
        };
    }
    Unavailable {
        learner: format!("{COULD_NOT_START}: {detail}"),
        detail: format!("{COULD_NOT_START}: {detail}"),
    }
}

/// The local app's sandbox: the runtime [`choose_runtime`] finds, checked
/// against the hashes this build records (as `serve` checks it), with
/// [`LOCAL_SLOTS`] slots in `<data_dir>/sandbox-scratch` and its compiled
/// module cached in `<data_dir>/sandbox-cache`. Blocking: it sweeps the
/// scratch folder and compiles or loads `python.wasm`.
pub fn start_sandbox(flag: Option<&Path>, data_dir: &Path) -> Result<Arc<Sandbox>, Unavailable> {
    let exe = std::env::current_exe().ok();
    let Chosen {
        dir: runtime,
        passed_over,
    } = choose_runtime(
        flag,
        &|k| std::env::var(k).ok(),
        exe.as_deref(),
        &crate::sandbox::verify_runtime,
    )?;
    if let Some(note) = passed_over {
        println!("note: {note}");
    }
    let scratch = data_dir.join(SCRATCH_DIR);
    crate::platform::dir_builder(0o700)
        .recursive(true)
        .create(&scratch)
        .map_err(|e| {
            could_not_start(&anyhow::anyhow!(
                "could not make {}: {e}",
                scratch.display()
            ))
        })?;
    let mut cfg = SandboxConfig::new(&runtime, &scratch);
    cfg.slots = LOCAL_SLOTS;
    cfg.dev_scratch = true;
    cfg.module_cache = Some(data_dir.join(CACHE_DIR));
    Sandbox::new(cfg).map_err(|e| could_not_start(&e))
}

/// The local app's built-in Python, which starts after the app is
/// listening: starting, then ready or unavailable for good. A check waits
/// for it ([`BuiltInPython::wait`]).
pub struct BuiltInPython {
    state: Mutex<Option<Result<Arc<Sandbox>, String>>>,
    done: Condvar,
}

impl BuiltInPython {
    /// One that is still starting; [`finish`](Self::finish) settles it.
    pub fn starting() -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(None),
            done: Condvar::new(),
        })
    }

    /// One that is ready with `sandbox`.
    pub fn ready(sandbox: Arc<Sandbox>) -> Arc<Self> {
        let p = Self::starting();
        p.finish(Ok(sandbox));
        p
    }

    /// Settles a starting one: the sandbox, or what a check says instead.
    /// Only the first call counts; it says whether this one did.
    pub fn finish(&self, result: Result<Arc<Sandbox>, String>) -> bool {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if state.is_some() {
            return false;
        }
        *state = Some(result);
        self.done.notify_all();
        true
    }

    /// The sandbox, once it has started, or what a check says instead.
    /// Blocks while it is starting: call it off the async workers.
    pub fn wait(&self) -> Result<Arc<Sandbox>, String> {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            if let Some(r) = state.as_ref() {
                return r.clone();
            }
            state = self.done.wait(state).unwrap_or_else(|e| e.into_inner());
        }
    }

    /// Starts the sandbox ([`start_sandbox`]) on its own thread and says
    /// on the console when it is ready, or why there is none.
    pub fn start(flag: Option<PathBuf>, data_dir: PathBuf) -> Arc<Self> {
        Self::start_with(move || start_sandbox(flag.as_deref(), &data_dir))
    }

    /// [`start`](Self::start) with the start itself given. However it ends,
    /// a panic included, it is settled, so no check waits for ever.
    fn start_with(
        start: impl FnOnce() -> Result<Arc<Sandbox>, Unavailable> + Send + 'static,
    ) -> Arc<Self> {
        let p = Self::starting();
        let q = p.clone();
        let spawned = std::thread::Builder::new()
            .name("built-in-python".into())
            .spawn(move || {
                // Settles it if the start unwinds before it does.
                let _guard = Settle(q.clone());
                let began = Instant::now();
                match start() {
                    Ok(sandbox) => {
                        println!(
                            "The built-in Python is ready ({:.1} s)",
                            began.elapsed().as_secs_f64()
                        );
                        q.finish(Ok(sandbox));
                    }
                    Err(u) => {
                        println!("note: {}", u.detail);
                        q.finish(Err(u.learner));
                    }
                }
            });
        if let Err(e) = spawned {
            println!("note: {COULD_NOT_START}: {e}");
            p.finish(Err(format!("{COULD_NOT_START}: {e}")));
        }
        p
    }
}

/// What a check says when the start stopped without settling (a panic).
pub fn stopped_unexpectedly() -> String {
    format!("{COULD_NOT_START}: it stopped unexpectedly")
}

/// Settles a [`BuiltInPython`] when dropped, if nothing else has: the
/// start thread's guard against a panic leaving every check waiting.
struct Settle(Arc<BuiltInPython>);

impl Drop for Settle {
    fn drop(&mut self) {
        if self.0.finish(Err(stopped_unexpectedly())) {
            println!("note: {}", stopped_unexpectedly());
        }
    }
}

/// `python` checks in the sandbox; everything else as [`NativeExec`].
pub struct LocalExec {
    native: NativeExec,
    /// The sandbox, or what a `python` check says instead.
    sandbox: Result<SandboxExec, String>,
    /// A `python` check found no built-in Python.
    missing: AtomicBool,
}

impl LocalExec {
    pub fn new(sandbox: Result<SandboxExec, String>) -> Self {
        Self {
            native: NativeExec,
            sandbox,
            missing: AtomicBool::new(false),
        }
    }

    /// For a request that runs no check script (Run): native only, so it
    /// never waits for the built-in Python.
    pub fn native_only() -> Self {
        Self::new(Err(MISSING_RUNTIME.to_string()))
    }

    /// For a check of `l` on the files `files` gives: when the check runs
    /// a check script, the sandbox, waiting for `python` to start if it is
    /// still starting, given those files and the lesson's own; with no
    /// built-in Python, every `python` check fails with the reason. `Err`
    /// is a run that couldn't be set up (the files couldn't be read).
    pub fn for_check(
        python: Option<&BuiltInPython>,
        m: &Module,
        l: &Lesson,
        files: impl FnOnce() -> Result<Vec<(String, Vec<u8>)>, String>,
    ) -> Result<Self, String> {
        if !l.check.runs_python() {
            return Ok(Self::native_only());
        }
        let sandbox = match python.map(BuiltInPython::wait) {
            None => Err(MISSING_RUNTIME.to_string()),
            Some(Err(why)) => Err(why),
            Some(Ok(sandbox)) => {
                let inputs = LessonInputs::new(m, l, files()?)?;
                Ok(SandboxExec::new(sandbox, inputs))
            }
        };
        Ok(Self::new(sandbox))
    }

    /// Whether a run couldn't be set up, or found no built-in Python (or
    /// one that couldn't start): the
    /// app's fault, not the learner's, so the attempt never counts as a
    /// wrong answer.
    pub fn fault(&self) -> bool {
        self.missing.load(Ordering::Relaxed)
            || self
                .sandbox
                .as_ref()
                .is_ok_and(|s| s.outcome() == Some(RunOutcome::Error))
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
            Ok(s) => s.python(ctx, script, args, timeout_secs),
            Err(why) => {
                self.missing.store(true, Ordering::Relaxed);
                Err(why.clone())
            }
        }
    }

    fn check_secs(&self, timeout_secs: u64) -> u64 {
        match &self.sandbox {
            Ok(s) => s.check_secs(timeout_secs),
            Err(_) => timeout_secs,
        }
    }

    fn set_deadline(&self, deadline: Option<Instant>) -> Option<Instant> {
        self.sandbox
            .as_ref()
            .ok()
            .and_then(|s| s.set_deadline(deadline))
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

    fn ok(_: &Path) -> anyhow::Result<()> {
        Ok(())
    }

    #[test]
    fn runtime_lookup_order() {
        let t = tempfile::tempdir().unwrap();
        let root = t.path();
        let exe = root.join("app/bin/trainer");
        std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
        let none = |_: &str| None;
        let find = |flag: Option<&Path>, env: &dyn Fn(&str) -> Option<String>| {
            choose_runtime(flag, env, Some(&exe), &ok).map(|c| c.dir)
        };
        let e = find(None, &none).unwrap_err();
        assert_eq!(e.learner, MISSING_RUNTIME);
        assert!(choose_runtime(None, &none, None, &ok).is_err());

        let mac = runtime_at(&root.join("app/Resources/python-wasi/runtime"));
        let found = find(None, &none).unwrap();
        assert_eq!(found, root.join("app/bin/../Resources/python-wasi/runtime"));
        assert_eq!(found.canonicalize().unwrap(), mac.canonicalize().unwrap());

        runtime_at(&root.join("app/share/offline-course/python-wasi/runtime"));
        assert_eq!(
            find(None, &none).unwrap(),
            root.join("app/bin/../share/offline-course/python-wasi/runtime")
        );

        let beside = runtime_at(&root.join("app/bin/python-wasi/runtime"));
        assert_eq!(find(None, &none).unwrap(), beside);

        let env_dir = runtime_at(&root.join("env"));
        let env_s = env_dir.to_string_lossy().into_owned();
        let env = move |k: &str| (k == RUNTIME_VAR).then(|| env_s.clone());
        assert_eq!(find(None, &env).unwrap(), env_dir);
        // An empty variable is no setting.
        let empty = |_: &str| Some(String::new());
        assert_eq!(find(None, &empty).unwrap(), beside);

        let flag = runtime_at(&root.join("flag"));
        assert_eq!(find(Some(&flag), &env).unwrap(), flag);
    }

    /// The flag is strict; the variable falls through to the packaged
    /// runtime, and the console names it.
    #[test]
    fn a_bad_variable_falls_through_but_a_bad_flag_does_not() {
        let t = tempfile::tempdir().unwrap();
        let root = t.path();
        let exe = root.join("app/trainer");
        let beside = runtime_at(&root.join("app/python-wasi/runtime"));
        let bad = runtime_at(&root.join("bad"));
        let bad_s = bad.to_string_lossy().into_owned();
        let env = move |k: &str| (k == RUNTIME_VAR).then(|| bad_s.clone());
        let verify = |d: &Path| {
            if d.ends_with("bad") {
                anyhow::bail!("not the recorded runtime")
            }
            Ok(())
        };
        let chosen = choose_runtime(None, &env, Some(&exe), &verify).unwrap();
        assert_eq!(chosen.dir, beside);
        // The console still hears why the variable was passed over.
        let note = chosen.passed_over.unwrap();
        assert!(note.contains(RUNTIME_VAR), "{note}");
        assert!(note.contains("not the recorded runtime"), "{note}");
        // Nothing packaged: the error names the variable.
        let e = choose_runtime(None, &env, None, &verify).unwrap_err();
        assert_eq!(e.learner, MISSING_RUNTIME);
        assert!(e.detail.contains(RUNTIME_VAR), "{e:?}");
        assert!(e.detail.contains("not the recorded runtime"), "{e:?}");
        // A variable naming a folder without python.wasm says so.
        let gone = root.join("gone").to_string_lossy().into_owned();
        let env = move |k: &str| (k == RUNTIME_VAR).then(|| gone.clone());
        let e = choose_runtime(None, &env, None, &verify).unwrap_err();
        assert!(e.detail.contains("holds no python.wasm"), "{e:?}");
        // A bad flag never falls through.
        let e = choose_runtime(Some(&bad), &|_| None, Some(&exe), &verify).unwrap_err();
        assert_eq!(e.learner, MISSING_RUNTIME);
        assert!(e.detail.contains("--sandbox-runtime"), "{e:?}");
    }

    #[test]
    fn a_wrong_flag_is_reported() {
        let t = tempfile::tempdir().unwrap();
        let flag = t.path().join("nowhere");
        let e = start_sandbox(Some(&flag), t.path()).err().unwrap();
        assert_eq!(e.learner, MISSING_RUNTIME);
        assert!(e.detail.starts_with(MISSING_RUNTIME), "{e:?}");
        assert!(e.detail.contains("nowhere"), "{e:?}");
    }

    /// A start that fails for another reason says so, without the
    /// developers' fetch instructions.
    #[test]
    fn start_failures_read_plainly() {
        let e = could_not_start(&anyhow::anyhow!("could not make /x: denied"));
        assert_eq!(
            e.learner,
            format!("{COULD_NOT_START}: could not make /x: denied")
        );
        let e = could_not_start(&anyhow::anyhow!("could not compile x ({FETCH_HINT})"));
        assert_eq!(e.learner, MISSING_RUNTIME);
        assert!(e.detail.contains(FETCH_HINT));
    }

    #[test]
    fn a_check_waits_for_the_start() {
        let p = BuiltInPython::starting();
        let q = p.clone();
        let waiter = std::thread::spawn(move || q.wait().err());
        std::thread::sleep(std::time::Duration::from_millis(50));
        assert!(!waiter.is_finished());
        p.finish(Err("why".into()));
        assert_eq!(waiter.join().unwrap().as_deref(), Some("why"));
        // Only the first settles it.
        assert!(!p.finish(Err("other".into())));
        assert_eq!(p.wait().err().as_deref(), Some("why"));
    }

    /// A start that panics still settles it: waiters get the error and
    /// don't hang.
    #[test]
    fn a_panicking_start_settles() {
        let p = BuiltInPython::start_with(|| panic!("the start broke"));
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || tx.send(p.wait().err()).unwrap());
        let got = rx
            .recv_timeout(std::time::Duration::from_secs(10))
            .expect("a waiter hung after the start panicked");
        assert_eq!(got, Some(stopped_unexpectedly()));
        assert_eq!(
            stopped_unexpectedly(),
            "the built-in Python could not start: it stopped unexpectedly"
        );
    }

    /// A start that settles normally isn't overwritten by the guard.
    #[test]
    fn the_guard_leaves_a_settled_start_alone() {
        let p = BuiltInPython::start_with(|| {
            Err(Unavailable {
                learner: "why".into(),
                detail: "why".into(),
            })
        });
        assert_eq!(p.wait().err().as_deref(), Some("why"));
    }
}
