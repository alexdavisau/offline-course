//! The server sandbox: learner Python, and SQL through Python's `sqlite3`,
//! in a wasmtime WebAssembly sandbox (Plan 2c). One [`Sandbox`] per process holds the engine, the compiled
//! `python.wasm` and the run slots. Each run gets a fresh `Store` with a
//! memory cap and an epoch deadline, a WASI preview1 context with capped
//! stdout and stderr, an empty stdin, a fixed environment, and preopens:
//! - `/lib`, the standard library, read-only from `runtime_dir`;
//! - `/lib/python3.X/site-packages`, read-only, holding only the sandbox's
//!   `sitecustomize.py` (it moves the program to `/work`);
//! - `/tmp`, an empty writable folder (`tempfile` needs one; `TMPDIR=/tmp`);
//! - the job's own mounts (`/work`, `/module`, `/runner`, `/job`), copied
//!   into `scratch_dir/<slot>/<uuid>/`, which is removed after the run.
//!
//! Nothing else of the host is reachable: no other path, no socket, no
//! process, and none of the server's environment. One `Sandbox` per scratch
//! folder: `new` removes every run folder it finds there.
//!
//! What one run can use up, and what stops it:
//! - CPU: a wall-clock deadline checked on every epoch tick (10 ms), where the
//!   guest also yields to the async executor, so a spinning guest never holds
//!   a tokio worker and dropping the run stops it at the next tick;
//! - host calls (`time.sleep`): the deadline plus `WALL_GRACE`;
//! - memory: `memory_bytes` of linear memory;
//! - handles (files, directories, streams): `MAX_HANDLES`, so a guest can't
//!   use up the server's file descriptors;
//! - scratch space: each slot has its own folder, `scratch_dir/0` …
//!   `scratch_dir/<slots-1>`, and a run in slot k writes only in its own. On
//!   the server each slot folder is its **own size-capped tmpfs**, so the
//!   kernel enforces the cap, unlinked-but-open files and any depth
//!   included, and one learner can't fill another's space. `Sandbox::new`
//!   refuses to start otherwise (see [`SandboxConfig::dev_scratch`]). The
//!   compose form, for 4 slots:
//!   ```yaml
//!   tmpfs:
//!     - /sandbox/0:size=24m,mode=0700,uid=1000,gid=1000
//!     - /sandbox/1:size=24m,mode=0700,uid=1000,gid=1000
//!     - /sandbox/2:size=24m,mode=0700,uid=1000,gid=1000
//!     - /sandbox/3:size=24m,mode=0700,uid=1000,gid=1000
//!   ```
//!   On top of that, and as the only limit in a dev run, the run folder is
//!   measured about every 100 ms and once more at the end against
//!   `scratch_budget_bytes` ([`WROTE_TOO_MUCH`]). The walk uses directory
//!   handles (`openat`/`fstatat`), so path length doesn't matter; it adds the
//!   unlinked files still open on the slot's file system; and it fails
//!   closed: any error, or nesting deeper than `MAX_WALK_DEPTH`, counts as
//!   over budget;
//! - output: `OUTPUT_CAP` per stream;
//! - slots: at most `slots` runs at once. A request waits up to
//!   `slot_wait` for one, then is refused as busy ([`BUSY_MESSAGE`], a 503
//!   with `Retry-After: 5`), and keeps it for all its runs;
//! - per user (`quota.rs`): one request in flight and a bucket of [`BURST`]
//!   runs, refilled one every [`REFILL_EVERY`] (429 with `Retry-After`).
//!
//! Nothing reads `/work` back yet. Any later readback must use
//! [`read_back`], which never follows a link the guest made.

mod cache;
mod exec;
mod job;
mod pipe;
mod quota;
mod runtime;
mod sql;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{anyhow, bail, Context as _};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use wasmtime::component::ResourceTableError;
use wasmtime::{
    Caller, Config, Engine, InstancePre, Linker, Module, ResourceLimiter, Store, StoreLimits,
    StoreLimitsBuilder, Trap, UpdateDeadline,
};
use wasmtime_wasi::preview1::{self, WasiP1Ctx};
use wasmtime_wasi::{DirPerms, FilePerms, I32Exit, WasiCtxBuilder, WasiView};

use crate::check::command::ProcessOutput;
pub use exec::{LessonInputs, OnDone, Refusal, SandboxExec};
pub use job::{
    read_back, Job, Mount, JOB, MAX_INPUT_FILES, MAX_MODULE_INPUT_BYTES, MODULE, RUNNER, WORK,
};
use pipe::CappedPipe;
pub use quota::{
    whole_secs, Admitted, QuotaRefusal, Quotas, BURST, REFILL_EVERY, STILL_GOING, STILL_GOING_RETRY,
};
pub use runtime::{recorded_runtime, stdlib_digest, verify_runtime};

/// What a learner sees when every slot stays taken for `slot_wait`.
pub const BUSY_MESSAGE: &str = "The server is busy — try again in a moment";
/// The `Retry-After` that goes with [`BUSY_MESSAGE`] (Q6).
pub const BUSY_RETRY: Duration = Duration::from_secs(5);
/// The stderr line added when the guest traps (stack exhaustion, an
/// unreachable instruction): the run failed, and not by a normal exit.
pub const TRAP_MESSAGE: &str = "the program stopped unexpectedly";
/// Each stream keeps this much, as the local app does.
pub const OUTPUT_CAP: usize = 1024 * 1024;
/// Wall-clock time allowed past the CPU deadline, for a guest blocked in a
/// host call such as `time.sleep`, where the epoch never fires.
pub const WALL_GRACE: Duration = Duration::from_secs(2);
/// The stderr line when a run writes more than its scratch budget.
pub const WROTE_TOO_MUCH: &str = "the program wrote too much";
/// The stderr line when a run tries to hold more than `MAX_HANDLES`.
pub const TOO_MANY_FILES: &str = "the program opened too many files at once";
/// What a missing or broken runtime tells the operator to do.
pub const FETCH_HINT: &str =
    "run scripts/build-python-wasi.sh, or scripts/fetch-python-wasi.sh for the interim test runtime";

/// The epoch tick. A deadline is a whole number of ticks.
const TICK: Duration = Duration::from_millis(10);
/// Task 1 (U8): 2 MiB of wasm stack survives deep recursion that is caught;
/// the async stack must be larger.
const MAX_WASM_STACK: usize = 2 << 20;
const ASYNC_STACK: usize = 3 << 20;
/// CPython 3.15's table holds 5,953 entries (Task 1).
const MAX_TABLE_ELEMENTS: usize = 20_000;
/// The most WASI handles (open files, directories, streams) one run may
/// hold, preopens and stdio included. Each open file is a real host file
/// descriptor; uncapped, one guest held 61,430 and starved the server.
pub const MAX_HANDLES: usize = 256;
/// How often the run folder's size is checked against the budget.
const DISK_CHECK: Duration = Duration::from_millis(100);
/// What each file or folder costs against the budget beyond its bytes: a
/// tmpfs page. It also bounds one check's walk to budget / 4 KiB entries.
const ENTRY_COST: u64 = 4096;
/// Folders nested deeper than this in a run folder count as over budget, so
/// one walk holds at most this many directory handles.
const MAX_WALK_DEPTH: usize = 64;
/// Linux's `TMPFS_MAGIC`.
#[cfg(target_os = "linux")]
const TMPFS_MAGIC: i64 = 0x0102_1994;

/// WASI starts every program at `/` and ignores `PWD` (Task 1, U4), so this
/// `sitecustomize`, mounted read-only at the standard library's
/// `site-packages`, starts the program in `/work` when there is one, as a
/// native run starts in the working copy. `site` runs it before the program,
/// and it adds no frame to any traceback.
///
/// stdout stays block-buffered, as in a native run into a pipe: line
/// buffering made printing 3-15 times slower (one host call per line).
/// Whatever the guest has written reaches the capped pipe in the same host
/// call, so it is all kept on an exit, a trap or a timeout. What is still in
/// Python's own buffer (the last few KiB not yet flushed) lives in the
/// guest's memory and is lost with it, exactly as a native `python3` killed
/// at its timeout loses it.
const SITECUSTOMIZE: &str = r#"# Written by the trainer's sandbox: start in the working folder, as a
# native run does. WASI itself always starts at /.
import os
if os.environ.get('WORK_DIR'):
    os.chdir(os.environ['WORK_DIR'])
del os
"#;

/// The self-test's program: Python, the standard library and `sqlite3`.
const SELF_TEST: &str =
    "import sqlite3; print(sqlite3.connect(':memory:').execute('SELECT 6*7').fetchone()[0])";
/// What [`Sandbox::health`] says before the first self-test.
const NOT_TESTED: &str = "sandbox: the self-test hasn't run yet";
/// How [`Sandbox::health`]'s reason starts when the last pass is too old.
pub const STALE: &str = "sandbox: self-test stale";
/// How often the server repeats the self-test.
pub const SELF_TEST_EVERY: Duration = Duration::from_secs(5 * 60);
/// How old a passed self-test may be before `/healthz` stops believing it,
/// for the default interval ([`self_test_max_age`]).
pub const SELF_TEST_MAX_AGE: Duration = self_test_max_age(SELF_TEST_EVERY);

/// How old a passed self-test may be, for a self-test repeated `every`:
/// two missed rounds and a minute, so a watcher that died or a self-test
/// that hangs turns the server unhealthy instead of leaving "ok" forever.
pub const fn self_test_max_age(every: Duration) -> Duration {
    Duration::from_secs(2 * every.as_secs() + 60)
}

/// A slot's scratch tmpfs holds the run's budget plus this much: a writer
/// can overshoot its budget for up to `DISK_CHECK` before it is stopped.
pub const SCRATCH_HEADROOM_BYTES: u64 = 8 << 20;
/// The smallest slot scratch [`SandboxConfig::set_slot_scratch`] accepts.
pub const MIN_SLOT_SCRATCH_BYTES: u64 = 16 << 20;

/// The only variables a job may add; the sandbox sets the rest itself.
const JOB_ENV: [&str; 2] = ["MODULE_DIR", "LESSON_DIR"];

#[derive(Debug, Clone)]
pub struct SandboxConfig {
    /// Holds `python.wasm` and `lib/python3.X/`.
    pub runtime_dir: PathBuf,
    /// A private folder for the runs' files, holding one folder per slot,
    /// `0` … `<slots-1>`. On the server each is its own sized tmpfs.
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
    /// The most one run's scratch folder may hold.
    pub scratch_budget_bytes: u64,
    /// The size each slot's own tmpfs must be at least (on the server; not
    /// checked with `dev_scratch`): the budget plus [`SCRATCH_HEADROOM_BYTES`].
    pub slot_scratch_bytes: u64,
    /// How long a passed self-test counts for [`Sandbox::health`].
    pub self_test_max_age: Duration,
    /// How long the self-test waits for a slot; `None`, the default, is as
    /// long as a whole run may take (the longest deadline plus
    /// `WALL_GRACE`), so it gets one under any load that still finishes.
    pub self_test_wait: Option<Duration>,
    /// Dev and tests only (`serve --sandbox-dev-scratch`): accept slot
    /// folders that aren't each their own sized tmpfs, and make missing ones.
    /// The budget walk is then the only limit on a run's scratch space.
    pub dev_scratch: bool,
    /// A folder to keep the compiled `python.wasm` in between starts (the
    /// local app, Plan 10); `None`, the default, compiles it every time.
    pub module_cache: Option<PathBuf>,
}

impl SandboxConfig {
    /// The plan's defaults (Q6): 4 slots, 256 MiB, 15 s checks, 10 s Runs,
    /// 10 s to wait for a slot, and 24 MiB of scratch per slot (a 16 MiB
    /// budget per run).
    pub fn new(runtime_dir: impl Into<PathBuf>, scratch_dir: impl Into<PathBuf>) -> Self {
        Self {
            runtime_dir: runtime_dir.into(),
            scratch_dir: scratch_dir.into(),
            slots: 4,
            memory_bytes: 256 * 1024 * 1024,
            max_check_secs: 15,
            max_run_secs: 10,
            slot_wait: Duration::from_secs(10),
            scratch_budget_bytes: 16 * 1024 * 1024,
            slot_scratch_bytes: 24 * 1024 * 1024,
            self_test_max_age: SELF_TEST_MAX_AGE,
            self_test_wait: None,
            dev_scratch: false,
            module_cache: None,
        }
    }

    /// Sizes each slot's scratch: its tmpfs must be at least `bytes`, and a
    /// run may write `bytes` less [`SCRATCH_HEADROOM_BYTES`].
    pub fn set_slot_scratch(&mut self, bytes: u64) -> anyhow::Result<()> {
        if bytes < MIN_SLOT_SCRATCH_BYTES {
            bail!(
                "a slot's scratch must be at least {} MiB, not {} MiB",
                MIN_SLOT_SCRATCH_BYTES >> 20,
                bytes >> 20
            );
        }
        self.slot_scratch_bytes = bytes;
        self.scratch_budget_bytes = bytes - SCRATCH_HEADROOM_BYTES;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SandboxError {
    /// Every slot stayed taken for `slot_wait`.
    Busy,
    /// The run couldn't be set up; the reason is learner-readable.
    Setup(String),
    /// The user's quota refused it; the reason is learner-readable.
    Refused(String),
}

impl std::fmt::Display for SandboxError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SandboxError::Busy => f.write_str(BUSY_MESSAGE),
            SandboxError::Setup(why) => write!(f, "The sandbox could not start: {why}"),
            SandboxError::Refused(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for SandboxError {}

/// How a run ended, for the run log (Q6), worst last: a request's outcome
/// is the worst of its runs'. `Ok` is any exit, a failing check included.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RunOutcome {
    Ok,
    /// Stopped for writing more than its scratch budget.
    Scratch,
    /// A trap, or more open files than `MAX_HANDLES`.
    Trap,
    /// It asked for more linear memory than `memory_bytes`.
    Oom,
    Timeout,
    /// The run couldn't be set up.
    Error,
    /// Every slot stayed taken for `slot_wait`.
    Busy,
    /// Refused: the user's last run was still going.
    InFlight,
    /// Refused: the user's token bucket was empty.
    Quota,
}

impl RunOutcome {
    pub fn as_str(self) -> &'static str {
        match self {
            RunOutcome::Ok => "ok",
            RunOutcome::Scratch => "scratch",
            RunOutcome::Trap => "trap",
            RunOutcome::Oom => "oom",
            RunOutcome::Timeout => "timeout",
            RunOutcome::Error => "error",
            RunOutcome::Busy => "busy",
            RunOutcome::InFlight => "inflight",
            RunOutcome::Quota => "quota",
        }
    }

    /// Whether the request was refused, so nothing ran.
    pub fn is_refusal(self) -> bool {
        matches!(
            self,
            RunOutcome::Busy | RunOutcome::InFlight | RunOutcome::Quota
        )
    }
}

struct RunState {
    wasi: WasiP1Ctx,
    limits: Limits,
}

/// [`StoreLimits`], noting whether the guest was refused memory.
struct Limits {
    inner: StoreLimits,
    memory_refused: bool,
}

impl ResourceLimiter for Limits {
    fn memory_growing(
        &mut self,
        current: usize,
        desired: usize,
        maximum: Option<usize>,
    ) -> anyhow::Result<bool> {
        let allowed = self.inner.memory_growing(current, desired, maximum)?;
        self.memory_refused |= !allowed;
        Ok(allowed)
    }

    fn memory_grow_failed(&mut self, error: anyhow::Error) -> anyhow::Result<()> {
        self.memory_refused = true;
        self.inner.memory_grow_failed(error)
    }

    fn table_growing(
        &mut self,
        current: usize,
        desired: usize,
        maximum: Option<usize>,
    ) -> anyhow::Result<bool> {
        self.inner.table_growing(current, desired, maximum)
    }

    fn table_grow_failed(&mut self, error: anyhow::Error) -> anyhow::Result<()> {
        self.inner.table_grow_failed(error)
    }

    fn instances(&self) -> usize {
        self.inner.instances()
    }

    fn tables(&self) -> usize {
        self.inner.tables()
    }

    fn memories(&self) -> usize {
        self.inner.memories()
    }
}

pub struct Sandbox {
    cfg: SandboxConfig,
    engine: Engine,
    pre: InstancePre<RunState>,
    slots: Arc<Semaphore>,
    /// The slot folders, and which of them are free.
    slot_dirs: Vec<PathBuf>,
    free_slots: Arc<std::sync::Mutex<Vec<usize>>>,
    /// Each user's runs in flight and token bucket.
    quotas: Arc<Quotas>,
    /// `runtime_dir/lib`, preopened at `/lib`.
    lib_dir: PathBuf,
    /// `/lib/python3.X/site-packages`, where `SITECUSTOMIZE` is mounted.
    site_guest: String,
    ticker_stop: Arc<AtomicBool>,
    /// The last self-test's result ([`Sandbox::refresh_health`]): when it
    /// passed, or why it failed; an error until the first one passes.
    health: std::sync::Mutex<Result<Instant, String>>,
    /// Self-tests that got a slot and ran, whatever their result.
    self_tests_run: std::sync::atomic::AtomicU64,
    /// `python.wasm` came from `module_cache`, not a compile.
    from_cache: bool,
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
        if cfg.slots == 0 {
            bail!("the sandbox needs at least one slot");
        }
        let scratch_mib = cfg
            .slot_scratch_bytes
            .max(cfg.scratch_budget_bytes)
            .div_ceil(1 << 20);
        let hint = || {
            let d = cfg.scratch_dir.display();
            let at = match cfg.slots {
                1 => format!("at {d}/0"),
                n => format!("at each of {d}/0 … {d}/{}", n - 1),
            };
            format!(
                "mount its own tmpfs of at least {scratch_mib} MiB {at} \
                 (compose: tmpfs: [\"{d}/0:size={scratch_mib}m,mode=0700,uid=1000,gid=1000\", …]; \
                 deploy/render-compose.sh writes them), or pass --sandbox-dev-scratch for a dev run"
            )
        };
        if !cfg.scratch_dir.is_dir() {
            bail!(
                "scratch directory {} is missing: {}",
                cfg.scratch_dir.display(),
                hint()
            );
        }
        let slot_dirs: Vec<PathBuf> = (0..cfg.slots)
            .map(|k| cfg.scratch_dir.join(k.to_string()))
            .collect();
        if cfg.dev_scratch {
            for d in &slot_dirs {
                if !d.is_dir() {
                    std::fs::create_dir(d).with_context(|| {
                        format!("could not make the scratch slot {}", d.display())
                    })?;
                }
            }
        } else {
            let root = scratch_fs(&cfg.scratch_dir)?;
            let present = slot_folders(&cfg.scratch_dir)?;
            if present.is_empty() && root.kind == "tmpfs" {
                bail!(
                    "scratch directory {} is one tmpfs that every slot would share: {}",
                    cfg.scratch_dir.display(),
                    hint()
                );
            }
            slots_match(&cfg.scratch_dir, &present, cfg.slots)
                .map_err(|why| anyhow!("{why}: {}", hint()))?;
            let slots = slot_dirs
                .iter()
                .map(|d| Ok((d.clone(), scratch_fs(d)?)))
                .collect::<anyhow::Result<Vec<_>>>()?;
            slots_fit(
                &root,
                &slots,
                cfg.slot_scratch_bytes.max(cfg.scratch_budget_bytes),
            )
            .map_err(|why| anyhow!("{why}: {}", hint()))?;
        }
        sweep(&cfg.scratch_dir)?;
        for d in &slot_dirs {
            sweep(d)?;
        }

        let mut ec = Config::new();
        ec.async_support(true);
        ec.epoch_interruption(true);
        ec.max_wasm_stack(MAX_WASM_STACK);
        ec.async_stack_size(ASYNC_STACK);
        let engine = Engine::new(&ec).context("could not start the WebAssembly engine")?;
        let (module, from_cache) = match &cfg.module_cache {
            Some(dir) => cache::load(&engine, &wasm, dir)?,
            None => (
                Module::from_file(&engine, &wasm).with_context(|| {
                    format!("could not compile {} ({FETCH_HINT})", wasm.display())
                })?,
                false,
            ),
        };
        let mut linker: Linker<RunState> = Linker::new(&engine);
        preview1::add_to_linker_async(&mut linker, |s: &mut RunState| &mut s.wasi)?;
        // wasmtime-wasi refuses exit statuses of 126 and above as invalid and
        // the run would look like a trap. Report them as a native exit does:
        // the low 8 bits (`sys.exit(256)` is 0, `sys.exit(1000)` is 232).
        linker.allow_shadowing(true).func_wrap(
            "wasi_snapshot_preview1",
            "proc_exit",
            |_: Caller<'_, RunState>, status: u32| -> anyhow::Result<()> {
                Err(I32Exit((status & 0xff) as i32).into())
            },
        )?;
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
            slots: Arc::new(Semaphore::new(cfg.slots)),
            free_slots: Arc::new(std::sync::Mutex::new((0..cfg.slots).rev().collect())),
            quotas: Arc::new(Quotas::new()),
            slot_dirs,
            cfg,
            engine,
            pre,
            lib_dir,
            site_guest: format!("/lib/{stdlib}/site-packages"),
            ticker_stop,
            health: std::sync::Mutex::new(Err(NOT_TESTED.to_string())),
            self_tests_run: std::sync::atomic::AtomicU64::new(0),
            from_cache,
        }))
    }

    pub fn config(&self) -> &SandboxConfig {
        &self.cfg
    }

    /// Whether `python.wasm` was loaded from [`SandboxConfig::module_cache`]
    /// rather than compiled.
    pub fn module_from_cache(&self) -> bool {
        self.from_cache
    }

    /// Each user's runs in flight and token bucket.
    pub fn quotas(&self) -> &Arc<Quotas> {
        &self.quotas
    }

    /// How many self-tests got a slot and ran (one that found every slot
    /// busy didn't).
    pub fn self_tests_run(&self) -> u64 {
        self.self_tests_run.load(Ordering::Relaxed)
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

    /// Asks an in-memory `sqlite3` database for `6*7` and expects `42`
    /// printed: Python, its standard library and SQLite all work. Waits for
    /// a slot for `self_test_wait` (by default as long as a whole run may
    /// take), so a busy server is not mistaken for a broken sandbox. The
    /// error starts with "sandbox:"; `Err(None)`: every slot stayed busy, so
    /// it didn't run.
    pub async fn self_test(&self) -> Result<(), Option<String>> {
        let job = Job {
            argv: vec!["python".into(), "-I".into(), "-c".into(), SELF_TEST.into()],
            env: Vec::new(),
            mounts: Vec::new(),
            deadline: Duration::from_secs(5),
        };
        let wait = self
            .cfg
            .self_test_wait
            .unwrap_or(self.max_deadline() + WALL_GRACE);
        let result = self.run_waiting(job, wait).await;
        if !matches!(result, Err(SandboxError::Busy)) {
            self.self_tests_run.fetch_add(1, Ordering::Relaxed);
        }
        match result {
            Ok(o) if o.exit_code == Some(0) && o.stdout == "42\n" => Ok(()),
            Ok(o) => Err(Some(format!(
                "sandbox: the self-test printed {:?} and exited with {:?}{}",
                o.stdout,
                o.exit_code,
                if o.timed_out { " (timed out)" } else { "" }
            ))),
            Err(SandboxError::Busy) => Err(None),
            Err(e) => Err(Some(format!("sandbox: {e}"))),
        }
    }

    /// Runs [`Sandbox::self_test`] and keeps its result for
    /// [`Sandbox::health`], then returns what `health` now says. The server
    /// runs it at start-up and then every [`SELF_TEST_EVERY`].
    ///
    /// A self-test that found every slot busy (learners' runs) didn't run:
    /// it is not a failure, and the last result stands until
    /// `self_test_max_age` makes a pass stale. Under load that never lets
    /// up, that age is the backstop that turns `/healthz` 503.
    pub async fn refresh_health(&self) -> Result<(), String> {
        let result = match self.self_test().await {
            Ok(()) => Ok(Instant::now()),
            Err(Some(why)) => Err(why),
            Err(None) => {
                eprintln!(
                    "sandbox: every slot was busy, so the self-test waits for its next round"
                );
                return self.health();
            }
        };
        *self.health.lock().unwrap_or_else(|e| e.into_inner()) = result;
        self.health()
    }

    /// The last self-test's result: `/healthz` is 200 only while it is
    /// `Ok`. A pass older than `self_test_max_age` no longer counts
    /// ("sandbox: self-test stale"). The error starts with "sandbox:".
    pub fn health(&self) -> Result<(), String> {
        let last = self
            .health
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()?;
        let age = last.elapsed();
        if age > self.cfg.self_test_max_age {
            return Err(format!(
                "{STALE}: the last pass was {} s ago",
                age.as_secs()
            ));
        }
        Ok(())
    }

    async fn run_waiting(&self, job: Job, wait: Duration) -> Result<ProcessOutput, SandboxError> {
        let slot = self.take_slot(wait).await?;
        self.run_in_slot(&slot, job).await.map(|(out, _)| out)
    }

    /// Waits up to `wait` for a free slot; [`SandboxError::Busy`] if none
    /// comes. The slot is the caller's until the [`Slot`] is dropped, for
    /// as many runs, one after another, as it likes (a check's goals).
    pub(crate) async fn take_slot(&self, wait: Duration) -> Result<Slot, SandboxError> {
        let permit = match tokio::time::timeout(wait, self.slots.clone().acquire_owned()).await {
            Err(_) => return Err(SandboxError::Busy),
            Ok(Err(_)) => return Err(SandboxError::Setup("the sandbox is shutting down".into())),
            Ok(Ok(p)) => p,
        };
        Slot::take(&self.free_slots, permit)
    }

    /// Runs one job in `slot`, in a fresh run folder of its own that is
    /// removed afterwards, and says how it ended.
    pub(crate) async fn run_in_slot(
        &self,
        slot: &Slot,
        job: Job,
    ) -> Result<(ProcessOutput, RunOutcome), SandboxError> {
        let slot_dir = &self.slot_dirs[slot.index];
        let run_dir = RunDir::create(slot_dir)?;
        let slot_dev = device_of(slot_dir);
        self.run_in(&run_dir.path, slot_dev, job).await
        // `run_dir` is removed here, after the store is gone and before the
        // slot is free again.
    }

    async fn run_in(
        &self,
        run_dir: &Path,
        slot_dev: Option<u64>,
        job: Job,
    ) -> Result<(ProcessOutput, RunOutcome), SandboxError> {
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

        let limits = Limits {
            inner: StoreLimitsBuilder::new()
                .memory_size(self.cfg.memory_bytes)
                .instances(1)
                .memories(1)
                .tables(1)
                .table_elements(MAX_TABLE_ELEMENTS)
                .trap_on_grow_failure(false)
                .build(),
            memory_refused: false,
        };
        let mut wasi = b.build_p1();
        wasi.ctx().table.set_max_capacity(MAX_HANDLES);
        let mut store = Store::new(&self.engine, RunState { wasi, limits });
        store.limiter(|s| &mut s.limits);

        // On every tick: stop at the deadline (wall time, so a late ticker
        // can't stretch it), stop a run over its scratch budget, and
        // otherwise yield, so the guest never holds an executor thread.
        let deadline = job.deadline.min(self.max_deadline());
        let end = Instant::now() + deadline;
        let budget = self.cfg.scratch_budget_bytes;
        let over_budget = Arc::new(AtomicBool::new(false));
        let mut next_check = Instant::now() + DISK_CHECK;
        let (watched, over) = (run_dir.to_path_buf(), over_budget.clone());
        store.set_epoch_deadline(1);
        store.epoch_deadline_callback(move |_| {
            let now = Instant::now();
            if now >= end {
                return Err(Trap::Interrupt.into());
            }
            if now >= next_check {
                next_check = now + DISK_CHECK;
                if run_usage(&watched, slot_dev, budget) > budget {
                    over.store(true, Ordering::Relaxed);
                    return Err(anyhow!(WROTE_TOO_MUCH));
                }
            }
            Ok(UpdateDeadline::YieldCustom(
                1,
                Box::pin(tokio::task::yield_now()),
            ))
        });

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
        // Checked once more at the end, while the guest's files are still
        // open: a quick writer may finish between two checks.
        let wrote_too_much =
            over_budget.load(Ordering::Relaxed) || run_usage(run_dir, slot_dev, budget) > budget;
        let memory_refused = store.data().limits.memory_refused;
        drop(store);

        let (mut exit_code, mut timed_out, mut trapped) = (None, false, false);
        let mut too_many_files = false;
        match result {
            _ if wrote_too_much => {}
            Err(_) => timed_out = true,
            Ok(Ok(())) => exit_code = Some(0),
            Ok(Err(e)) => {
                if let Some(x) = e.downcast_ref::<I32Exit>() {
                    exit_code = Some(x.0);
                } else if e.downcast_ref::<Trap>() == Some(&Trap::Interrupt) {
                    timed_out = true;
                } else if matches!(
                    e.downcast_ref::<ResourceTableError>(),
                    Some(ResourceTableError::Full)
                ) {
                    // wasmtime-wasi traps, rather than returning an errno,
                    // when the handle table is full.
                    too_many_files = true;
                } else {
                    trapped = true;
                }
            }
        }
        let (out, out_cut) = stdout.take();
        let (err, err_cut) = stderr.take();
        let mut stderr = String::from_utf8_lossy(&err).into_owned();
        let note = if wrote_too_much {
            Some(format!(
                "{WROTE_TOO_MUCH}: its files came to more than {} MiB, or were \
                 nested too deeply to measure",
                budget.div_ceil(1 << 20)
            ))
        } else if too_many_files {
            Some(format!("{TOO_MANY_FILES} (the most is {MAX_HANDLES})"))
        } else if trapped {
            Some(TRAP_MESSAGE.to_string())
        } else {
            None
        };
        if let Some(note) = note {
            if !stderr.is_empty() && !stderr.ends_with('\n') {
                stderr.push('\n');
            }
            stderr.push_str(&note);
            stderr.push('\n');
        }
        let outcome = if wrote_too_much {
            RunOutcome::Scratch
        } else if timed_out {
            RunOutcome::Timeout
        } else if memory_refused {
            RunOutcome::Oom
        } else if trapped || too_many_files {
            RunOutcome::Trap
        } else {
            RunOutcome::Ok
        };
        let out = ProcessOutput {
            stdout: String::from_utf8_lossy(&out).into_owned(),
            stderr,
            exit_code,
            timed_out,
            truncated: out_cut || err_cut,
            output_lost: false,
        };
        Ok((out, outcome))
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
            remove_tree(&e.path())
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
        crate::platform::dir_builder(0o700)
            .create(&path)
            .map_err(|e| SandboxError::Setup(format!("could not make a scratch folder: {e}")))?;
        Ok(Self { path })
    }
}

impl Drop for RunDir {
    fn drop(&mut self) {
        // What still can't be removed is swept at the next start.
        if let Err(e) = remove_tree(&self.path) {
            eprintln!(
                "sandbox: could not remove {}: {e} (the next start sweeps it)",
                self.path.display()
            );
        }
    }
}

/// Removes a run folder, retrying: first as it is, then after making every
/// folder in it writable again, then once more after a pause (a transient
/// error such as running out of file descriptors). Never follows a link.
fn remove_tree(path: &Path) -> std::io::Result<()> {
    let mut last = Ok(());
    for attempt in 0..3 {
        match std::fs::remove_dir_all(path) {
            Ok(()) => return Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => last = Err(e),
        }
        make_folders_writable(path);
        if attempt > 0 {
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    last
}

fn make_folders_writable(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut stack = vec![path.to_path_buf()];
        while let Some(dir) = stack.pop() {
            let is_dir = std::fs::symlink_metadata(&dir).is_ok_and(|m| m.is_dir());
            if !is_dir {
                continue;
            }
            let _ = std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700));
            if let Ok(entries) = std::fs::read_dir(&dir) {
                stack.extend(entries.flatten().map(|e| e.path()));
            }
        }
    }
    #[cfg(not(unix))]
    let _ = path;
}

/// A slot taken for one run or more, given back when dropped: its folder
/// first, then its permit, so whoever gets the permit next finds a folder.
pub(crate) struct Slot {
    index: usize,
    free: Arc<std::sync::Mutex<Vec<usize>>>,
    _permit: OwnedSemaphorePermit,
}

impl Slot {
    /// Called with a semaphore permit held, so a slot is always free.
    fn take(
        free: &Arc<std::sync::Mutex<Vec<usize>>>,
        permit: OwnedSemaphorePermit,
    ) -> Result<Self, SandboxError> {
        let index = free
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .pop()
            .ok_or_else(|| SandboxError::Setup("no scratch slot is free".into()))?;
        Ok(Self {
            index,
            free: free.clone(),
            _permit: permit,
        })
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        self.free
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(self.index);
    }
}

/// The device a folder is on; `None` where that can't be told. Windows has
/// no device numbers here: every folder there is device 0, and
/// [`unlinked_open_bytes`] counts nothing.
fn device_of(dir: &Path) -> Option<u64> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        std::fs::metadata(dir).ok().map(|m| m.dev())
    }
    #[cfg(not(unix))]
    {
        let _ = dir;
        Some(0)
    }
}

/// What a run holds in scratch space: its folder's files, plus the unlinked
/// files still open on the slot's file system. `u64::MAX` (over any budget)
/// when anything can't be measured: the check fails closed.
fn run_usage(run_dir: &Path, slot_dev: Option<u64>, limit: u64) -> u64 {
    let Some(tree) = tree_usage(run_dir, limit) else {
        return u64::MAX;
    };
    if tree > limit {
        return tree;
    }
    match slot_dev.map(unlinked_open_bytes) {
        Some(Some(open)) => tree.saturating_add(open),
        Some(None) | None => u64::MAX,
    }
}

/// A run folder's entries: each one's bytes plus `ENTRY_COST`, never
/// following links, from directory handles (`openat`/`fstatat`), so a path
/// of any length is measured. Stops once past `limit`, so one walk visits at
/// most about `limit / ENTRY_COST` entries. `None` on any error and on
/// nesting deeper than `MAX_WALK_DEPTH`.
#[cfg(unix)]
fn tree_usage(root: &Path, limit: u64) -> Option<u64> {
    use std::ffi::{CStr, CString};
    use std::os::unix::ffi::OsStrExt;

    /// An open directory stream, closed when dropped.
    struct Dir(*mut libc::DIR);
    impl Drop for Dir {
        fn drop(&mut self) {
            // SAFETY: `self.0` came from a successful `fdopendir`.
            unsafe { libc::closedir(self.0) };
        }
    }
    fn open_at(parent: libc::c_int, name: &CStr) -> Option<Dir> {
        let flags = libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC;
        // SAFETY: `name` is a valid C string; the result is checked.
        let fd = unsafe { libc::openat(parent, name.as_ptr(), flags) };
        if fd < 0 {
            return None;
        }
        // SAFETY: `fd` is an open directory; on failure it is closed here.
        let d = unsafe { libc::fdopendir(fd) };
        if d.is_null() {
            unsafe { libc::close(fd) };
            return None;
        }
        Some(Dir(d))
    }

    let root = CString::new(root.as_os_str().as_bytes()).ok()?;
    let mut stack = vec![open_at(libc::AT_FDCWD, &root)?];
    let mut total = 0u64;
    while let Some(top) = stack.last() {
        let dir = top.0;
        set_errno(0);
        // SAFETY: `dir` is an open stream owned by `stack`.
        let ent = unsafe { libc::readdir(dir) };
        if ent.is_null() {
            if errno() != 0 {
                return None;
            }
            stack.pop();
            continue;
        }
        // SAFETY: `readdir` returned a valid entry with a NUL-terminated name.
        let name = unsafe { CStr::from_ptr((*ent).d_name.as_ptr()) };
        if matches!(name.to_bytes(), b"." | b"..") {
            continue;
        }
        // SAFETY: `dir` is open, so its descriptor is valid.
        let fd = unsafe { libc::dirfd(dir) };
        // SAFETY: `st` is a writable `stat`; the result is checked.
        let mut st: libc::stat = unsafe { std::mem::zeroed() };
        if unsafe { libc::fstatat(fd, name.as_ptr(), &mut st, libc::AT_SYMLINK_NOFOLLOW) } != 0 {
            return None;
        }
        let size = u64::try_from(st.st_size).ok()?;
        total = total.saturating_add(size).saturating_add(ENTRY_COST);
        if total > limit {
            return Some(total);
        }
        if st.st_mode & libc::S_IFMT == libc::S_IFDIR {
            if stack.len() >= MAX_WALK_DEPTH {
                return None;
            }
            stack.push(open_at(fd, name)?);
        }
    }
    Some(total)
}

/// Off Unix (the local app on Windows, Plan 10): [`walk_usage`].
#[cfg(not(unix))]
fn tree_usage(root: &Path, limit: u64) -> Option<u64> {
    walk_usage(root, limit)
}

/// [`tree_usage`] by paths, with only the standard library: each entry's
/// bytes plus `ENTRY_COST`, never following links, stopping once past
/// `limit`; `None` on any error and on nesting deeper than
/// `MAX_WALK_DEPTH`. An entry or folder the guest removes mid-walk is
/// skipped, not an error: it holds nothing any more. The walk off Unix,
/// where there are no directory handles to walk from; on Unix only the
/// tests use it.
#[cfg_attr(unix, allow(dead_code))]
fn walk_usage(root: &Path, limit: u64) -> Option<u64> {
    if !std::fs::symlink_metadata(root).ok()?.is_dir() {
        return None;
    }
    let mut todo = vec![(root.to_path_buf(), 1usize)];
    let mut total = 0u64;
    // Removed meanwhile. On Windows an entry the guest is deleting stays
    // listed until its last handle closes, and opening or listing it fails
    // with ERROR_ACCESS_DENIED (5) or ERROR_DELETE_PENDING (303), not
    // NotFound (CI ci-measure-5: 10 of 300 walks under churn). Those count as
    // gone there too. A folder the guest denies itself is then skipped
    // rather than failing closed; that walk runs only in the local app, on
    // the learner's own machine, where the budget guards against runaway
    // disk use, not an adversary. The server (Linux) walks by handles.
    let gone = |e: &std::io::Error| {
        e.kind() == std::io::ErrorKind::NotFound
            || (cfg!(windows) && matches!(e.raw_os_error(), Some(5) | Some(303)))
    };
    while let Some((dir, depth)) = todo.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) if depth > 1 && gone(&e) => continue,
            Err(_) => return None,
        };
        for e in entries {
            let e = match e {
                Ok(e) => e,
                Err(err) if gone(&err) => continue,
                Err(_) => return None,
            };
            // Never follows a link (on Windows it reads what the listing
            // already found).
            let meta = match e.metadata() {
                Ok(meta) => meta,
                Err(err) if gone(&err) => continue,
                Err(_) => return None,
            };
            let path = e.path();
            total = total.saturating_add(meta.len()).saturating_add(ENTRY_COST);
            if total > limit {
                return Some(total);
            }
            if meta.is_dir() {
                if depth >= MAX_WALK_DEPTH {
                    return None;
                }
                todo.push((path, depth + 1));
            }
        }
    }
    Some(total)
}

#[cfg(target_os = "macos")]
fn set_errno(v: libc::c_int) {
    // SAFETY: `__error` returns this thread's errno.
    unsafe { *libc::__error() = v };
}
#[cfg(target_os = "macos")]
fn errno() -> libc::c_int {
    // SAFETY: as above.
    unsafe { *libc::__error() }
}
#[cfg(target_os = "linux")]
fn set_errno(v: libc::c_int) {
    // SAFETY: `__errno_location` returns this thread's errno.
    unsafe { *libc::__errno_location() = v };
}
#[cfg(target_os = "linux")]
fn errno() -> libc::c_int {
    // SAFETY: as above.
    unsafe { *libc::__errno_location() }
}

/// The bytes of every unlinked regular file this process still has open on
/// device `dev`: a guest that unlinks a file it keeps writing. On the server
/// `dev` is the slot's own tmpfs, so this is exactly the run's; in a dev run
/// it may also count another run's (over, never under). `None` when the open
/// files can't be listed.
#[cfg(unix)]
fn unlinked_open_bytes(dev: u64) -> Option<u64> {
    let list = if cfg!(target_os = "linux") {
        "/proc/self/fd"
    } else {
        "/dev/fd"
    };
    let mut total = 0u64;
    for e in std::fs::read_dir(list).ok()? {
        let Ok(fd) = e.ok()?.file_name().to_string_lossy().parse::<libc::c_int>() else {
            continue;
        };
        // SAFETY: `st` is a writable `stat`; a closed or reused descriptor
        // only fails or describes another file, which the filter skips.
        let mut st: libc::stat = unsafe { std::mem::zeroed() };
        if unsafe { libc::fstat(fd, &mut st) } != 0 {
            continue;
        }
        #[allow(clippy::unnecessary_cast)] // `st_dev` differs between platforms
        let on_dev = st.st_dev as u64 == dev;
        if on_dev && st.st_nlink == 0 && st.st_mode & libc::S_IFMT == libc::S_IFREG {
            total = total.saturating_add(u64::try_from(st.st_size).unwrap_or(u64::MAX));
        }
    }
    Some(total)
}

/// Windows lists no open files by device, so nothing is added: a guest
/// that deletes a file it keeps writing escapes the walk there, and the
/// local app's `dev_scratch` budget is looser than on Unix (design section
/// 3.3).
#[cfg(not(unix))]
fn unlinked_open_bytes(_dev: u64) -> Option<u64> {
    Some(0)
}

/// The slot folders in `scratch`: the subfolders named by a slot number
/// (`0`, `1`, …), sorted.
fn slot_folders(scratch: &Path) -> anyhow::Result<Vec<usize>> {
    let mut found = Vec::new();
    for e in std::fs::read_dir(scratch)
        .with_context(|| format!("scratch directory {} can't be read", scratch.display()))?
    {
        let e = e?;
        let Some(name) = e.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        let numeric = !name.is_empty()
            && name.bytes().all(|b| b.is_ascii_digit())
            && (name == "0" || !name.starts_with('0'));
        if let (true, Ok(k)) = (numeric, name.parse::<usize>()) {
            if e.file_type()?.is_dir() {
                found.push(k);
            }
        }
    }
    found.sort_unstable();
    Ok(found)
}

/// Why the slot folders `present` in `scratch` aren't exactly `0` …
/// `slots-1`, if they aren't: the slot count and the mounts must agree.
fn slots_match(scratch: &Path, present: &[usize], slots: usize) -> Result<(), String> {
    let d = scratch.display();
    let name = |list: &[usize]| -> String {
        match list {
            [] => String::new(),
            [one] => format!("{d}/{one}"),
            [first, .., last] if last - first + 1 == list.len() => {
                format!("{d}/{first}–{last}")
            }
            _ => list
                .iter()
                .map(|k| format!("{d}/{k}"))
                .collect::<Vec<_>>()
                .join(", "),
        }
    };
    let wanted = format!("TRAINER_SANDBOX_SLOTS (or --sandbox-slots) is {slots}");
    let inside: Vec<usize> = present.iter().copied().filter(|&k| k < slots).collect();
    if inside.len() < slots {
        let have = match inside.len() {
            0 => format!("no slot folder ({d}/0 …) is mounted"),
            1 => format!("only {} is mounted", name(&inside)),
            _ => format!("only {} are mounted", name(&inside)),
        };
        return Err(format!("{wanted} but {have}; add a tmpfs for each slot"));
    }
    let extra: Vec<usize> = present.iter().copied().filter(|&k| k >= slots).collect();
    if !extra.is_empty() {
        return Err(format!(
            "{wanted} but {} {} also mounted; set the slot count to match the mounts, \
             or remove the extra ones",
            name(&extra),
            if extra.len() == 1 { "is" } else { "are" }
        ));
    }
    Ok(())
}

/// The file system under a scratch folder.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ScratchFs {
    kind: String,
    bytes: u64,
    dev: u64,
}

/// Why the slot folders can't each hold one run's budget, if they can't:
/// each must be a tmpfs of at least `budget`, on its own device, apart from
/// the scratch folder itself and from every other slot.
fn slots_fit(root: &ScratchFs, slots: &[(PathBuf, ScratchFs)], budget: u64) -> Result<(), String> {
    for (i, (dir, fs)) in slots.iter().enumerate() {
        let d = dir.display();
        if fs.kind != "tmpfs" {
            return Err(format!("scratch slot {d} is on {}, not a tmpfs", fs.kind));
        }
        if fs.bytes < budget {
            return Err(format!(
                "scratch slot {d} is a tmpfs of only {} MiB",
                fs.bytes / (1 << 20)
            ));
        }
        if fs.dev == root.dev {
            return Err(format!(
                "scratch slot {d} is not its own tmpfs (it shares the scratch folder's)"
            ));
        }
        if let Some((other, _)) = slots[..i].iter().find(|(_, o)| o.dev == fs.dev) {
            return Err(format!(
                "scratch slots {} and {d} share one tmpfs",
                other.display()
            ));
        }
    }
    Ok(())
}

#[cfg(unix)]
#[allow(clippy::unnecessary_cast)] // the field types differ between platforms
fn scratch_fs(dir: &Path) -> anyhow::Result<ScratchFs> {
    use std::os::unix::ffi::OsStrExt;
    let c = std::ffi::CString::new(dir.as_os_str().as_bytes())
        .with_context(|| format!("{} is not a usable path", dir.display()))?;
    // SAFETY: `c` is a valid C string and `st` a writable `statfs`.
    let mut st: libc::statfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statfs(c.as_ptr(), &mut st) } != 0 {
        return Err(std::io::Error::last_os_error())
            .with_context(|| format!("could not inspect {}", dir.display()));
    }
    let bytes = (st.f_blocks as u64).saturating_mul(st.f_bsize as u64);
    #[cfg(target_os = "linux")]
    let kind = if st.f_type as i64 == TMPFS_MAGIC {
        "tmpfs".to_string()
    } else {
        format!("a file system of type {:#x}", st.f_type as i64)
    };
    #[cfg(not(target_os = "linux"))]
    let kind = {
        // SAFETY: `f_fstypename` is a NUL-terminated name.
        let name = unsafe { std::ffi::CStr::from_ptr(st.f_fstypename.as_ptr()) };
        name.to_string_lossy().into_owned()
    };
    let dev = device_of(dir).with_context(|| format!("could not inspect {}", dir.display()))?;
    Ok(ScratchFs { kind, bytes, dev })
}

#[cfg(not(unix))]
fn scratch_fs(_dir: &Path) -> anyhow::Result<ScratchFs> {
    Ok(ScratchFs {
        kind: "an unsupported platform".into(),
        bytes: 0,
        dev: 0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fs(kind: &str, mib: u64, dev: u64) -> ScratchFs {
        ScratchFs {
            kind: kind.into(),
            bytes: mib << 20,
            dev,
        }
    }

    fn slots(list: &[ScratchFs]) -> Vec<(PathBuf, ScratchFs)> {
        list.iter()
            .enumerate()
            .map(|(k, f)| (PathBuf::from(format!("/sandbox/{k}")), f.clone()))
            .collect()
    }

    /// The slot count and the mounts must agree exactly, and the reason
    /// says which slots are there.
    #[test]
    fn slot_folders_must_match_the_slot_count() {
        let root = Path::new("/sandbox");
        assert_eq!(slots_match(root, &[0, 1, 2, 3], 4), Ok(()));
        assert_eq!(
            slots_match(root, &[0, 1, 2, 3], 8).unwrap_err(),
            "TRAINER_SANDBOX_SLOTS (or --sandbox-slots) is 8 but only /sandbox/0–3 are \
             mounted; add a tmpfs for each slot"
        );
        let e = slots_match(root, &[], 2).unwrap_err();
        assert!(
            e.contains("no slot folder (/sandbox/0 …) is mounted"),
            "{e}"
        );
        let e = slots_match(root, &[0], 2).unwrap_err();
        assert!(e.contains("only /sandbox/0 is mounted"), "{e}");
        let e = slots_match(root, &[0, 2], 3).unwrap_err();
        assert!(e.contains("only /sandbox/0, /sandbox/2 are mounted"), "{e}");
        let e = slots_match(root, &[0, 1, 2, 3, 4, 5], 4).unwrap_err();
        assert!(
            e.contains("is 4 but /sandbox/4–5 are also mounted; set the slot count"),
            "{e}"
        );
        let e = slots_match(root, &[0, 1, 7], 2).unwrap_err();
        assert!(e.contains("/sandbox/7 is also mounted"), "{e}");
    }

    /// Only plainly numbered folders count as slots.
    #[test]
    fn slot_folders_are_the_numbered_ones() {
        let t = tempfile::tempdir().unwrap();
        for name in ["0", "1", "10", "01", "x", "2a"] {
            std::fs::create_dir(t.path().join(name)).unwrap();
        }
        std::fs::write(t.path().join("3"), "a file").unwrap();
        assert_eq!(slot_folders(t.path()).unwrap(), vec![0, 1, 10]);
    }

    #[test]
    fn slot_scratch_sets_the_budget_with_headroom() {
        let mut cfg = SandboxConfig::new("/rt", "/sandbox");
        assert_eq!(
            (cfg.slot_scratch_bytes, cfg.scratch_budget_bytes),
            (24 << 20, 16 << 20),
            "the defaults keep today's 24 MiB tmpfs and 16 MiB budget"
        );
        cfg.set_slot_scratch(64 << 20).unwrap();
        assert_eq!(
            (cfg.slot_scratch_bytes, cfg.scratch_budget_bytes),
            (64 << 20, 56 << 20)
        );
        assert!(cfg.set_slot_scratch(15 << 20).is_err());
        assert_eq!(SELF_TEST_MAX_AGE, Duration::from_secs(660));
        assert_eq!(
            self_test_max_age(Duration::from_secs(5)),
            Duration::from_secs(70)
        );
    }

    #[test]
    fn each_slot_must_be_its_own_big_enough_tmpfs() {
        let root = fs("overlay", 10_000, 1);
        let budget = 16 << 20;
        let good = slots(&[
            fs("tmpfs", 24, 10),
            fs("tmpfs", 24, 11),
            fs("tmpfs", 16, 12),
        ]);
        assert_eq!(slots_fit(&root, &good, budget), Ok(()));

        let small = slots(&[fs("tmpfs", 24, 10), fs("tmpfs", 15, 11)]);
        let e = slots_fit(&root, &small, budget).unwrap_err();
        assert!(e.contains("/sandbox/1") && e.contains("15 MiB"), "{e}");

        let shared = slots(&[fs("tmpfs", 24, 10), fs("tmpfs", 24, 10)]);
        let e = slots_fit(&root, &shared, budget).unwrap_err();
        assert!(e.contains("share one tmpfs"), "{e}");

        // Plain folders on one big tmpfs mounted at the scratch folder.
        let root_tmpfs = fs("tmpfs", 64, 7);
        let inside = slots(&[fs("tmpfs", 64, 7)]);
        let e = slots_fit(&root_tmpfs, &inside, budget).unwrap_err();
        assert!(e.contains("not its own tmpfs"), "{e}");

        let disk = slots(&[fs("apfs", 100_000, 3)]);
        let e = slots_fit(&root, &disk, budget).unwrap_err();
        assert!(e.contains("apfs"), "{e}");
    }

    /// Unix only: `scratch_fs` reads `statfs`; elsewhere it is a stub, as
    /// tmpfs scratch slots are a Linux server's (the local app needs none).
    #[cfg(unix)]
    #[test]
    fn a_disk_folder_is_not_a_tmpfs() {
        // Under the crate, not the system temp folder: on Linux /tmp is often
        // a tmpfs itself.
        let d = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
        let fs = scratch_fs(d.path()).unwrap();
        assert_ne!(fs.kind, "tmpfs");
        assert!(fs.bytes > 0);
        assert_eq!(Some(fs.dev), device_of(d.path()));
    }

    #[test]
    fn usage_counts_bytes_and_entries_and_stops_early() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir(d.path().join("a")).unwrap();
        std::fs::write(d.path().join("a/f"), vec![0u8; 1000]).unwrap();
        let dir_len = std::fs::metadata(d.path().join("a")).unwrap().len();
        assert_eq!(
            tree_usage(d.path(), u64::MAX),
            Some(dir_len + 1000 + 2 * ENTRY_COST)
        );
        for i in 0..100 {
            std::fs::write(d.path().join(format!("g{i}")), b"").unwrap();
        }
        let n = tree_usage(d.path(), 10 * ENTRY_COST).unwrap();
        assert!(n > 10 * ENTRY_COST && n <= 11 * ENTRY_COST + 1000 + dir_len);
        #[cfg(unix)]
        {
            // A link is counted as itself, never followed.
            std::os::unix::fs::symlink("/", d.path().join("root")).unwrap();
            let n = tree_usage(d.path(), u64::MAX).unwrap();
            assert!(n < dir_len + 1000 + 103 * ENTRY_COST + 4096, "{n}");
        }
    }

    /// The walk by paths (Windows) measures as the walk by handles does,
    /// and fails closed the same ways.
    #[cfg(unix)]
    #[test]
    fn the_path_walk_matches_the_handle_walk() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join("a/b")).unwrap();
        std::fs::write(d.path().join("a/f"), vec![0u8; 1000]).unwrap();
        std::fs::write(d.path().join("a/b/g"), vec![0u8; 5000]).unwrap();
        std::os::unix::fs::symlink("/", d.path().join("root")).unwrap();
        assert_eq!(
            walk_usage(d.path(), u64::MAX),
            tree_usage(d.path(), u64::MAX)
        );
        // Where each stops early depends on the order it reads entries in:
        // both stop past the limit.
        let limit = 2 * ENTRY_COST;
        assert!(walk_usage(d.path(), limit).unwrap() > limit);
        assert!(tree_usage(d.path(), limit).unwrap() > limit);
        assert_eq!(walk_usage(&d.path().join("gone"), u64::MAX), None);
        assert_eq!(walk_usage(&d.path().join("root"), u64::MAX), None);
        // `n` and below it MAX_WALK_DEPTH - 1 folders: deep enough.
        let mut p = d.path().join("n");
        for _ in 1..MAX_WALK_DEPTH {
            p.push("d");
        }
        std::fs::create_dir_all(&p).unwrap();
        assert!(walk_usage(&d.path().join("n"), u64::MAX).is_some());
        assert!(tree_usage(&d.path().join("n"), u64::MAX).is_some());
        p.push("d");
        std::fs::create_dir_all(&p).unwrap();
        assert_eq!(walk_usage(&d.path().join("n"), u64::MAX), None);
        assert_eq!(tree_usage(&d.path().join("n"), u64::MAX), None);
    }

    /// A file or folder removed while the walk runs is skipped, never a
    /// failure (a guest deleting its own temporary files).
    #[test]
    fn the_path_walk_skips_what_is_removed_meanwhile() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().to_path_buf();
        let stop = Arc::new(AtomicBool::new(false));
        let churn = {
            let (root, stop) = (root.clone(), stop.clone());
            std::thread::spawn(move || {
                while !stop.load(Ordering::Relaxed) {
                    for i in 0..50 {
                        let sub = root.join(format!("d{i}"));
                        let _ = std::fs::create_dir(&sub);
                        let _ = std::fs::write(sub.join("f"), b"x");
                        let _ = std::fs::write(root.join(format!("f{i}")), b"x");
                    }
                    for i in 0..50 {
                        let _ = std::fs::remove_dir_all(root.join(format!("d{i}")));
                        let _ = std::fs::remove_file(root.join(format!("f{i}")));
                    }
                }
            })
        };
        let failed = (0..300)
            .filter(|_| walk_usage(&root, u64::MAX).is_none())
            .count();
        stop.store(true, Ordering::Relaxed);
        churn.join().unwrap();
        assert_eq!(failed, 0);
    }

    #[cfg(unix)]
    #[test]
    fn usage_fails_closed() {
        use std::os::unix::fs::PermissionsExt;
        // A folder it can't read.
        let d = tempfile::tempdir().unwrap();
        let locked = d.path().join("locked");
        std::fs::create_dir(&locked).unwrap();
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
        assert_eq!(tree_usage(d.path(), u64::MAX), None);
        assert_eq!(run_usage(d.path(), device_of(d.path()), u64::MAX), u64::MAX);
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o700)).unwrap();
        // A folder that doesn't exist.
        assert_eq!(tree_usage(&d.path().join("gone"), u64::MAX), None);
        // Nesting past MAX_WALK_DEPTH.
        let mut p = d.path().join("n");
        for _ in 0..MAX_WALK_DEPTH + 1 {
            p.push("d");
        }
        std::fs::create_dir_all(&p).unwrap();
        assert_eq!(tree_usage(d.path(), u64::MAX), None);
    }

    #[cfg(unix)]
    #[test]
    fn usage_measures_paths_longer_than_path_max() {
        use std::ffi::CString;
        use std::os::unix::ffi::OsStrExt;
        // Made one step at a time from directory handles, as a guest can:
        // the whole path (over 1,600 bytes) is longer than PATH_MAX.
        let d = tempfile::tempdir().unwrap();
        let name = CString::new("d".repeat(200)).unwrap();
        let root = CString::new(d.path().as_os_str().as_bytes()).unwrap();
        // SAFETY: plain libc calls on valid C strings; every result is checked.
        unsafe {
            let mut fd = libc::open(root.as_ptr(), libc::O_RDONLY | libc::O_DIRECTORY);
            assert!(fd >= 0);
            for _ in 0..8 {
                assert_eq!(libc::mkdirat(fd, name.as_ptr(), 0o700), 0);
                let next = libc::openat(fd, name.as_ptr(), libc::O_RDONLY | libc::O_DIRECTORY);
                assert!(next >= 0);
                libc::close(fd);
                fd = next;
            }
            let big = CString::new("big").unwrap();
            let f = libc::openat(fd, big.as_ptr(), libc::O_CREAT | libc::O_WRONLY, 0o600);
            assert!(f >= 0);
            let buf = vec![0u8; 100_000];
            assert_eq!(libc::write(f, buf.as_ptr().cast(), buf.len()), 100_000);
            libc::close(f);
            libc::close(fd);
        }
        let n = tree_usage(d.path(), u64::MAX).unwrap();
        assert!(n >= 100_000 + 9 * ENTRY_COST, "{n}");
    }

    #[cfg(unix)]
    #[test]
    fn unlinked_open_files_are_counted() {
        use std::io::Write;
        let d = tempfile::tempdir().unwrap();
        let dev = device_of(d.path()).unwrap();
        let before = unlinked_open_bytes(dev).unwrap();
        let path = d.path().join("hidden");
        let mut f = std::fs::File::create(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        f.write_all(&vec![0u8; 3 << 20]).unwrap();
        let during = unlinked_open_bytes(dev).unwrap();
        assert!(during >= before + (3 << 20), "{before} -> {during}");
        drop(f);
        assert!(
            tree_usage(d.path(), u64::MAX).unwrap() < 4096,
            "the walk can't see it"
        );
    }

    #[cfg(unix)]
    #[test]
    fn remove_tree_handles_read_only_folders() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let run = d.path().join("run");
        std::fs::create_dir_all(run.join("a/b")).unwrap();
        std::fs::write(run.join("a/b/f"), "x").unwrap();
        let ro = std::fs::Permissions::from_mode(0o500);
        std::fs::set_permissions(run.join("a/b"), ro.clone()).unwrap();
        std::fs::set_permissions(run.join("a"), ro).unwrap();
        assert!(
            std::fs::remove_dir_all(&run).is_err(),
            "a plain remove fails"
        );
        remove_tree(&run).unwrap();
        assert!(!run.exists());
        remove_tree(&run).unwrap(); // already gone is fine
    }
}
