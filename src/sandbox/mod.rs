//! The server sandbox: learner Python in a wasmtime WebAssembly sandbox
//! (Plan 2c). One [`Sandbox`] per process holds the engine, the compiled
//! `python.wasm` and the run slots. Each run gets a fresh `Store` with a
//! memory cap and an epoch deadline, a WASI preview1 context with capped
//! stdout and stderr, an empty stdin, a fixed environment, and preopens:
//! - `/lib`, the standard library, read-only from `runtime_dir`;
//! - `/lib/python3.X/site-packages`, read-only, holding only the sandbox's
//!   `sitecustomize.py` (it moves the program to `/work`);
//! - `/tmp`, an empty writable folder (`tempfile` needs one; `TMPDIR=/tmp`);
//! - the job's own mounts (`/work`, `/module`, `/runner`), copied into
//!   `scratch_dir/<uuid>/`, which is removed after the run.
//!
//! Nothing else of the host is reachable: no other path, no socket, no
//! process, and none of the server's environment. One `Sandbox` per scratch
//! folder: `new` removes every run folder it finds there.

mod job;
mod pipe;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use anyhow::{bail, Context as _};
use tokio::sync::Semaphore;
use wasmtime::{
    Config, Engine, InstancePre, Linker, Module, Store, StoreLimits, StoreLimitsBuilder, Trap,
};
use wasmtime_wasi::preview1::{self, WasiP1Ctx};
use wasmtime_wasi::{DirPerms, FilePerms, I32Exit, WasiCtxBuilder};

use crate::check::command::ProcessOutput;
pub use job::{Job, Mount, MAX_INPUT_FILES, MAX_MODULE_INPUT_BYTES, MODULE, RUNNER, WORK};
use pipe::CappedPipe;

/// What a learner sees when every slot stays taken for `slot_wait`.
pub const BUSY_MESSAGE: &str = "The server is busy — try again in a moment";
/// The stderr line added when the guest traps (stack exhaustion, an
/// unreachable instruction): the run failed, and not by a normal exit.
pub const TRAP_MESSAGE: &str = "the program stopped unexpectedly";
/// Each stream keeps this much, as the local app does.
pub const OUTPUT_CAP: usize = 1024 * 1024;
/// Wall-clock time allowed past the CPU deadline, for a guest blocked in a
/// host call such as `time.sleep`, where the epoch never fires.
pub const WALL_GRACE: Duration = Duration::from_secs(2);
/// What a missing or broken runtime tells the operator to do.
pub const FETCH_HINT: &str = "run scripts/fetch-python-wasi.sh";

/// The epoch tick. A deadline is a whole number of ticks.
const TICK: Duration = Duration::from_millis(10);
/// Task 1 (U8): 2 MiB of wasm stack survives deep recursion that is caught;
/// the async stack must be larger.
const MAX_WASM_STACK: usize = 2 << 20;
const ASYNC_STACK: usize = 3 << 20;
/// CPython 3.15's table holds 5,953 entries (Task 1).
const MAX_TABLE_ELEMENTS: usize = 20_000;

/// WASI starts every program at `/` and ignores `PWD` (Task 1, U4), so this
/// `sitecustomize`, mounted read-only at the standard library's
/// `site-packages`, starts the program in `/work` when there is one, as a
/// native run starts in the working copy. `site` runs it before the script
/// path is resolved, and it adds no frame to any traceback.
const SITECUSTOMIZE: &str = r#"# Written by the trainer's sandbox: start in the working folder, as a
# native run does. WASI itself always starts at /.
import os
if os.environ.get('WORK_DIR'):
    os.chdir(os.environ['WORK_DIR'])
del os
"#;

/// The only variables a job may add; the sandbox sets the rest itself.
const JOB_ENV: [&str; 2] = ["MODULE_DIR", "LESSON_DIR"];

#[derive(Debug, Clone)]
pub struct SandboxConfig {
    /// Holds `python.wasm` and `lib/python3.X/`.
    pub runtime_dir: PathBuf,
    /// A private folder (a tmpfs on the server) for the runs' files.
    pub scratch_dir: PathBuf,
    /// Runs at once.
    pub slots: usize,
    /// Linear memory per run.
    pub memory_bytes: usize,
    /// The longest a check may run.
    pub max_check_secs: u64,
    /// The longest a Run may run.
    pub max_run_secs: u64,
    /// How long a run waits for a slot before it is refused as busy.
    pub slot_wait: Duration,
}

impl SandboxConfig {
    /// The plan's defaults (Q6): 4 slots, 256 MiB, 15 s checks, 10 s Runs,
    /// and 10 s to wait for a slot.
    pub fn new(runtime_dir: impl Into<PathBuf>, scratch_dir: impl Into<PathBuf>) -> Self {
        Self {
            runtime_dir: runtime_dir.into(),
            scratch_dir: scratch_dir.into(),
            slots: 4,
            memory_bytes: 256 * 1024 * 1024,
            max_check_secs: 15,
            max_run_secs: 10,
            slot_wait: Duration::from_secs(10),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SandboxError {
    /// Every slot stayed taken for `slot_wait`.
    Busy,
    /// The run couldn't be set up; the reason is learner-readable.
    Setup(String),
}

impl std::fmt::Display for SandboxError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SandboxError::Busy => f.write_str(BUSY_MESSAGE),
            SandboxError::Setup(why) => write!(f, "The sandbox could not start: {why}"),
        }
    }
}

impl std::error::Error for SandboxError {}

struct RunState {
    wasi: WasiP1Ctx,
    limits: StoreLimits,
}

pub struct Sandbox {
    cfg: SandboxConfig,
    engine: Engine,
    pre: InstancePre<RunState>,
    slots: Semaphore,
    /// `runtime_dir/lib`, preopened at `/lib`.
    lib_dir: PathBuf,
    /// `/lib/python3.X/site-packages`, where `SITECUSTOMIZE` is mounted.
    site_guest: String,
    ticker_stop: Arc<AtomicBool>,
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        self.ticker_stop.store(true, Ordering::Relaxed);
    }
}

impl Sandbox {
    /// Checks the runtime and the scratch folder, sweeps leftover run
    /// folders, compiles `python.wasm` (seconds) and starts the epoch ticker.
    /// Fails loudly: a server without a working sandbox must not start.
    pub fn new(cfg: SandboxConfig) -> anyhow::Result<Arc<Self>> {
        let wasm = cfg.runtime_dir.join("python.wasm");
        if !wasm.is_file() {
            bail!(
                "the Python sandbox runtime is missing: there is no {} ({FETCH_HINT})",
                wasm.display()
            );
        }
        let lib_dir = cfg.runtime_dir.join("lib");
        let stdlib = stdlib_name(&lib_dir).with_context(|| {
            format!(
                "the Python sandbox runtime at {} has no standard library ({FETCH_HINT})",
                cfg.runtime_dir.display()
            )
        })?;
        if !cfg.scratch_dir.is_dir() {
            bail!(
                "scratch directory {} is missing — mount a tmpfs there",
                cfg.scratch_dir.display()
            );
        }
        if cfg.slots == 0 {
            bail!("the sandbox needs at least one slot");
        }
        sweep(&cfg.scratch_dir)?;

        let mut ec = Config::new();
        ec.async_support(true);
        ec.epoch_interruption(true);
        ec.max_wasm_stack(MAX_WASM_STACK);
        ec.async_stack_size(ASYNC_STACK);
        let engine = Engine::new(&ec).context("could not start the WebAssembly engine")?;
        let module = Module::from_file(&engine, &wasm)
            .with_context(|| format!("could not compile {} ({FETCH_HINT})", wasm.display()))?;
        let mut linker: Linker<RunState> = Linker::new(&engine);
        preview1::add_to_linker_async(&mut linker, |s: &mut RunState| &mut s.wasi)?;
        let pre = linker
            .instantiate_pre(&module)
            .with_context(|| format!("{} is not a WASI preview1 program", wasm.display()))?;

        let ticker_stop = Arc::new(AtomicBool::new(false));
        {
            let engine = engine.clone();
            let stop = ticker_stop.clone();
            std::thread::Builder::new()
                .name("sandbox-epoch".into())
                .spawn(move || {
                    while !stop.load(Ordering::Relaxed) {
                        std::thread::sleep(TICK);
                        engine.increment_epoch();
                    }
                })
                .context("could not start the sandbox's clock")?;
        }

        Ok(Arc::new(Self {
            slots: Semaphore::new(cfg.slots),
            cfg,
            engine,
            pre,
            lib_dir,
            site_guest: format!("/lib/{stdlib}/site-packages"),
            ticker_stop,
        }))
    }

    pub fn config(&self) -> &SandboxConfig {
        &self.cfg
    }

    /// The longest deadline a job may have.
    fn max_deadline(&self) -> Duration {
        Duration::from_secs(self.cfg.max_check_secs.max(self.cfg.max_run_secs))
    }

    /// Runs one job: waits up to `slot_wait` for a slot, writes its mounts,
    /// runs it to its exit, its deadline or a trap, and removes its files.
    pub async fn run(&self, job: Job) -> Result<ProcessOutput, SandboxError> {
        self.run_waiting(job, self.cfg.slot_wait).await
    }

    /// [`Sandbox::run`] for blocking code, such as a check inside
    /// `spawn_blocking`. Never call it on an async worker thread.
    pub fn run_blocking(&self, job: Job) -> Result<ProcessOutput, SandboxError> {
        let handle = tokio::runtime::Handle::try_current()
            .map_err(|_| SandboxError::Setup("no async runtime to run on".into()))?;
        handle.block_on(self.run(job))
    }

    /// Runs `print(6*7)` and expects `42`. Waits for a slot as long as a
    /// whole run may take, so a busy server is not mistaken for a broken
    /// sandbox. The error starts with "sandbox:".
    pub async fn self_test(&self) -> Result<(), String> {
        let job = Job {
            argv: vec![
                "python".into(),
                "-I".into(),
                "-c".into(),
                "print(6*7)".into(),
            ],
            env: Vec::new(),
            mounts: Vec::new(),
            deadline: Duration::from_secs(5),
        };
        let wait = self.max_deadline() + WALL_GRACE;
        match self.run_waiting(job, wait).await {
            Ok(o) if o.exit_code == Some(0) && o.stdout == "42\n" => Ok(()),
            Ok(o) => Err(format!(
                "sandbox: the self-test printed {:?} and exited with {:?}{}",
                o.stdout,
                o.exit_code,
                if o.timed_out { " (timed out)" } else { "" }
            )),
            Err(e) => Err(format!("sandbox: {e}")),
        }
    }

    async fn run_waiting(&self, job: Job, wait: Duration) -> Result<ProcessOutput, SandboxError> {
        let _permit = match tokio::time::timeout(wait, self.slots.acquire()).await {
            Err(_) => return Err(SandboxError::Busy),
            Ok(Err(_)) => return Err(SandboxError::Setup("the sandbox is shutting down".into())),
            Ok(Ok(p)) => p,
        };
        let run_dir = RunDir::create(&self.cfg.scratch_dir)?;
        self.run_in(&run_dir.path, job).await
        // `run_dir` is removed here, after the store is gone.
    }

    async fn run_in(&self, run_dir: &Path, job: Job) -> Result<ProcessOutput, SandboxError> {
        let setup = SandboxError::Setup;
        if job.argv.is_empty() {
            return Err(setup("there is no program to run".into()));
        }
        let mounts = job::write_mounts(run_dir, &job.mounts).map_err(setup)?;
        let tmp = run_dir.join("tmp");
        let site = run_dir.join("site");
        for d in [&tmp, &site] {
            std::fs::create_dir(d).map_err(|e| setup(format!("could not make a folder: {e}")))?;
        }
        std::fs::write(site.join("sitecustomize.py"), SITECUSTOMIZE)
            .map_err(|e| setup(format!("could not write the start-up file: {e}")))?;

        let mut env: Vec<(String, String)> = vec![
            ("TERM".into(), "dumb".into()),
            ("LANG".into(), "C.UTF-8".into()),
            ("PYTHONDONTWRITEBYTECODE".into(), "1".into()),
            ("TMPDIR".into(), "/tmp".into()),
        ];
        if mounts.iter().any(|m| m.guest == WORK) {
            env.push(("WORK_DIR".into(), WORK.into()));
        }
        for (k, v) in &job.env {
            if !JOB_ENV.contains(&k.as_str()) {
                return Err(setup(format!("{k} can't be set inside the sandbox")));
            }
            if env.iter().any(|(e, _)| e == k) {
                return Err(setup(format!("{k} is set twice")));
            }
            env.push((k.clone(), v.clone()));
        }

        let stdout = CappedPipe::new(OUTPUT_CAP);
        let stderr = CappedPipe::new(OUTPUT_CAP);
        let mut b = WasiCtxBuilder::new();
        b.args(&job.argv);
        b.envs(&env);
        b.stdout(stdout.clone());
        b.stderr(stderr.clone());
        let preopen = |b: &mut WasiCtxBuilder, host: &Path, guest: &str, writable: bool| {
            let (d, f) = if writable {
                (DirPerms::all(), FilePerms::all())
            } else {
                (DirPerms::READ, FilePerms::READ)
            };
            b.preopened_dir(host, guest, d, f)
                .map(|_| ())
                .map_err(|e| setup(format!("could not mount {guest}: {e}")))
        };
        preopen(&mut b, &self.lib_dir, "/lib", false)?;
        preopen(&mut b, &site, &self.site_guest, false)?;
        preopen(&mut b, &tmp, "/tmp", true)?;
        for m in &mounts {
            preopen(&mut b, &m.host, m.guest, m.writable)?;
        }

        let limits = StoreLimitsBuilder::new()
            .memory_size(self.cfg.memory_bytes)
            .instances(1)
            .memories(1)
            .tables(1)
            .table_elements(MAX_TABLE_ELEMENTS)
            .trap_on_grow_failure(false)
            .build();
        let mut store = Store::new(
            &self.engine,
            RunState {
                wasi: b.build_p1(),
                limits,
            },
        );
        store.limiter(|s| &mut s.limits);
        let deadline = job.deadline.min(self.max_deadline());
        let ticks = deadline.as_millis().div_ceil(TICK.as_millis()).max(1);
        store.set_epoch_deadline(u64::try_from(ticks).unwrap_or(u64::MAX));
        store.epoch_deadline_trap();

        let instance = self
            .pre
            .instantiate_async(&mut store)
            .await
            .map_err(|e| setup(format!("could not start Python: {e:#}")))?;
        let start = instance
            .get_typed_func::<(), ()>(&mut store, "_start")
            .map_err(|e| setup(format!("python.wasm has no entry point: {e:#}")))?;
        let result =
            tokio::time::timeout(deadline + WALL_GRACE, start.call_async(&mut store, ())).await;
        drop(store);

        let (mut exit_code, mut timed_out, mut trapped) = (None, false, false);
        match result {
            Err(_) => timed_out = true,
            Ok(Ok(())) => exit_code = Some(0),
            Ok(Err(e)) => {
                if let Some(x) = e.downcast_ref::<I32Exit>() {
                    exit_code = Some(x.0);
                } else if e.downcast_ref::<Trap>() == Some(&Trap::Interrupt) {
                    timed_out = true;
                } else {
                    trapped = true;
                }
            }
        }
        let (out, out_cut) = stdout.take();
        let (err, err_cut) = stderr.take();
        let mut stderr = String::from_utf8_lossy(&err).into_owned();
        if trapped {
            if !stderr.is_empty() && !stderr.ends_with('\n') {
                stderr.push('\n');
            }
            stderr.push_str(TRAP_MESSAGE);
            stderr.push('\n');
        }
        Ok(ProcessOutput {
            stdout: String::from_utf8_lossy(&out).into_owned(),
            stderr,
            exit_code,
            timed_out,
            truncated: out_cut || err_cut,
            output_lost: false,
        })
    }
}

/// The one `python3.X` folder in `lib`.
fn stdlib_name(lib: &Path) -> anyhow::Result<String> {
    let mut found = Vec::new();
    for e in std::fs::read_dir(lib).with_context(|| format!("{} can't be read", lib.display()))? {
        let e = e?;
        let name = e.file_name().to_string_lossy().into_owned();
        if name.starts_with("python3.") && e.file_type()?.is_dir() {
            found.push(name);
        }
    }
    match found.as_slice() {
        [one] => Ok(one.clone()),
        [] => bail!("{} holds no python3.X folder", lib.display()),
        _ => bail!("{} holds more than one python3.X folder", lib.display()),
    }
}

/// Removes run folders left by an earlier process (named by a UUID). Anything
/// else in the scratch folder is left alone, in case it was misconfigured.
fn sweep(scratch: &Path) -> anyhow::Result<()> {
    for e in std::fs::read_dir(scratch)
        .with_context(|| format!("scratch directory {} can't be read", scratch.display()))?
    {
        let e = e?;
        let is_run = e
            .file_name()
            .to_str()
            .is_some_and(|n| uuid::Uuid::parse_str(n).is_ok());
        if is_run && e.file_type()?.is_dir() {
            std::fs::remove_dir_all(e.path())
                .with_context(|| format!("could not remove {}", e.path().display()))?;
        }
    }
    Ok(())
}

/// A run's private folder, `scratch/<uuid>` (0700), removed when dropped.
struct RunDir {
    path: PathBuf,
}

impl RunDir {
    fn create(scratch: &Path) -> Result<Self, SandboxError> {
        let path = scratch.join(uuid::Uuid::new_v4().to_string());
        let mut b = std::fs::DirBuilder::new();
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut b, 0o700);
        b.create(&path)
            .map_err(|e| SandboxError::Setup(format!("could not make a scratch folder: {e}")))?;
        Ok(Self { path })
    }
}

impl Drop for RunDir {
    fn drop(&mut self) {
        // `remove_dir_all` never follows a link the guest made.
        if let Err(e) = std::fs::remove_dir_all(&self.path) {
            eprintln!("sandbox: could not remove {}: {e}", self.path.display());
        }
    }
}
