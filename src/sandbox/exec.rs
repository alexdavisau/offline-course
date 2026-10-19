//! The server's executor (Plan 2c): Python checks, `sql_rows` checks and
//! both Run buttons inside the sandbox, through the same [`Exec`] seam the
//! local app's `NativeExec` fills, so the fail-line protocol, row comparison
//! and Run's output are read the same way in both roles. SQL is in
//! [`super::sql`].
//!
//! What a run sees (Decisions: what the sandbox sees):
//! - a check: `/work`, the learner's files (writable copies), and
//!   `/module`, read-only, holding only the module's `_lib/` and `_data/`,
//!   the plain files of the lesson's chapter folder and the lesson's own
//!   folder. Never `solutions/`, `assets/`, other lessons or anything else
//!   at the module root;
//! - Python Run: `/work` only;
//! - SQL (a `sql_rows` query or SQL Run): only the runner (`/runner`) and
//!   the run's seed and query (`/job`). The query is the learner's file
//!   from [`LessonInputs`], never `ctx.work_dir`.
//!
//! Each also gets the standard library and `/tmp` from the sandbox itself.
//!
//! One executor serves one request (a check or a Run). Its first job takes
//! the user's quota ([`super::Quotas`]) and a slot; every later job of the
//! request (a `criteria` check's goals) runs in that same slot, one after
//! another, each in a fresh run folder. Both are given back when the
//! executor is dropped. A refusal (quota or busy) fails that job and every
//! later one, and [`SandboxExec::refusal`] says which it was.

use std::fs;
use std::io::Read;
use std::path::{Component, Path};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use super::{
    Admitted, Job, Mount, QuotaRefusal, RunOutcome, Sandbox, SandboxError, Slot, BUSY_MESSAGE,
    BUSY_RETRY, MAX_INPUT_FILES, MAX_MODULE_INPUT_BYTES, MODULE, WORK,
};
use crate::accounts::Clock;
use crate::check::command::ProcessOutput;
use crate::check::exec::{Exec, SqlFailure, SqlResult};
use crate::check::sqlrun::{learner_error, SqlRunOutput};
use crate::check::CheckContext;
use crate::module::{Lesson, Module};

/// One lesson's files for its runs: the learner's working files and the
/// module files a check may read, each a relative `/`-separated name and its
/// bytes. The module part is read from disk when this is made, never
/// follows a link, and is refused past `MAX_MODULE_INPUT_BYTES` or
/// `MAX_INPUT_FILES`. The working files are checked against the per-file
/// and per-lesson caps when a run mounts them.
#[derive(Debug, Clone)]
pub struct LessonInputs {
    work: Vec<(String, Vec<u8>)>,
    module: Vec<(String, Vec<u8>)>,
}

impl LessonInputs {
    /// `work` is the learner's files as stored (or their starters).
    pub fn new(m: &Module, l: &Lesson, work: Vec<(String, Vec<u8>)>) -> Result<Self, String> {
        Ok(Self {
            work,
            module: module_files(m, l)?,
        })
    }

    pub fn work_names(&self) -> impl Iterator<Item = &str> {
        self.work.iter().map(|(n, _)| n.as_str())
    }

    pub fn module_names(&self) -> impl Iterator<Item = &str> {
        self.module.iter().map(|(n, _)| n.as_str())
    }
}

/// Why a request ran nothing: the server's state (every slot busy), or
/// the user's quota.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    Busy,
    Quota(QuotaRefusal),
}

impl Refusal {
    /// When the page may try again.
    pub fn retry_after(&self) -> Duration {
        match self {
            Refusal::Busy => BUSY_RETRY,
            Refusal::Quota(q) => q.retry_after(),
        }
    }

    /// The learner-readable reason.
    pub fn message(&self) -> String {
        match self {
            Refusal::Busy => BUSY_MESSAGE.to_string(),
            Refusal::Quota(q) => q.message(),
        }
    }
}

/// Whose request this is, for the quota.
struct Requester {
    user: String,
    clock: Arc<dyn Clock>,
}

#[derive(Default)]
struct Held {
    /// Dropped in this order: the slot, then the user's in-flight mark.
    slot: Option<Slot>,
    admitted: Option<Admitted>,
    refused: Option<Refusal>,
    /// The worst outcome of the request's runs so far.
    outcome: Option<RunOutcome>,
    /// How long it waited for its slot (or until it was refused as busy).
    waited: Duration,
    /// When every run must have ended (a goals check's budget,
    /// [`Exec::set_deadline`]).
    deadline: Option<Instant>,
}

impl Held {
    fn note(&mut self, o: RunOutcome) {
        self.outcome = self.outcome.max(Some(o));
    }

    /// Gives back the slot, then the user's in-flight mark, before the
    /// request ends: its budget is spent, so it runs nothing more.
    fn release(&mut self) {
        drop(self.slot.take());
        drop(self.admitted.take());
    }

    /// The time left before the deadline: `None` without one.
    fn left(&self) -> Option<Duration> {
        self.deadline
            .map(|d| d.saturating_duration_since(Instant::now()))
    }
}

/// What a run the budget had no time left for gives: stopped by its
/// deadline, with nothing printed.
fn out_of_time() -> ProcessOutput {
    ProcessOutput {
        stdout: String::new(),
        stderr: String::new(),
        exit_code: None,
        timed_out: true,
        truncated: false,
        output_lost: false,
    }
}

/// Called once when a request that tried the sandbox ends, with its
/// outcome, how long it took, and how much of that it waited for a slot
/// (the run log).
pub type OnDone = Box<dyn FnOnce(RunOutcome, Duration, Duration) + Send + Sync>;

/// Runs Python and SQL for checks and Run inside the sandbox.
pub struct SandboxExec {
    sandbox: Arc<Sandbox>,
    inputs: LessonInputs,
    who: Option<Requester>,
    held: Mutex<Held>,
    started: std::time::Instant,
    on_done: Option<OnDone>,
}

/// When the request is over, however it ended (finished, panicked, or its
/// client went away while the blocking work ran on): the slot and the
/// user's in-flight mark are given back first, then `on_done` hears how
/// it went. So every request that tried a run reports exactly once, and a
/// request that sees the report finds the user free again.
impl Drop for SandboxExec {
    fn drop(&mut self) {
        let (outcome, waited) = {
            let mut held = self.lock();
            held.release();
            (held.outcome, held.waited)
        };
        if let (Some(outcome), Some(done)) = (outcome, self.on_done.take()) {
            done(outcome, self.started.elapsed(), waited);
        }
    }
}

impl SandboxExec {
    /// An executor under no user's quota (tests and tools); it still takes
    /// a slot like any other.
    pub fn new(sandbox: Arc<Sandbox>, inputs: LessonInputs) -> Self {
        Self {
            sandbox,
            inputs,
            who: None,
            held: Mutex::default(),
            started: std::time::Instant::now(),
            on_done: None,
        }
    }

    /// The same executor, calling `done` once when it is dropped, if it
    /// tried a run (see the `Drop` impl).
    pub fn on_done(mut self, done: OnDone) -> Self {
        self.on_done = Some(done);
        self
    }

    /// The same executor, under `user`'s quota, by `clock`'s time.
    pub fn for_user(mut self, user: impl Into<String>, clock: Arc<dyn Clock>) -> Self {
        self.who = Some(Requester {
            user: user.into(),
            clock,
        });
        self
    }

    pub fn inputs(&self) -> &LessonInputs {
        &self.inputs
    }

    /// Why this request ran nothing, if it was refused.
    pub fn refusal(&self) -> Option<Refusal> {
        self.lock().refused.clone()
    }

    /// The worst way one of its runs ended; `None` if it tried none.
    pub fn outcome(&self) -> Option<RunOutcome> {
        self.lock().outcome
    }

    pub(super) fn sandbox(&self) -> &Sandbox {
        &self.sandbox
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Held> {
        self.held.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Runs `job` in this request's slot, taking the quota and the slot
    /// first if this is its first job, and stopping it at the request's
    /// deadline if that comes first. Once the deadline has passed, the slot
    /// and the user's in-flight mark are given back and every later job
    /// comes back timed out without running. Blocking: call it off the
    /// async workers, as every `Exec` method is.
    pub(super) fn run_job(&self, mut job: Job) -> Result<ProcessOutput, SandboxError> {
        let handle = tokio::runtime::Handle::try_current()
            .map_err(|_| SandboxError::Setup("no async runtime to run on".into()))?;
        let mut held = self.lock();
        if let Some(r) = &held.refused {
            return Err(refused(r));
        }
        if held.left() == Some(Duration::ZERO) {
            held.release();
            held.note(RunOutcome::Timeout);
            return Ok(out_of_time());
        }
        if held.slot.is_none() {
            if let Some(who) = &self.who {
                match self.sandbox.quotas().admit(&who.user, who.clock.now()) {
                    Ok(a) => held.admitted = Some(a),
                    Err(q) => {
                        held.note(match q {
                            QuotaRefusal::StillGoing => RunOutcome::InFlight,
                            QuotaRefusal::TooMany { .. } => RunOutcome::Quota,
                        });
                        let r = Refusal::Quota(q);
                        let e = refused(&r);
                        held.refused = Some(r);
                        return Err(e);
                    }
                }
            }
            let asked = std::time::Instant::now();
            let taken = handle.block_on(self.sandbox.take_slot(self.sandbox.config().slot_wait));
            held.waited = asked.elapsed();
            match taken {
                Ok(slot) => held.slot = Some(slot),
                Err(e) => {
                    if let Some(a) = held.admitted.take() {
                        // Busy is the server's state, not the user's doing.
                        a.refund();
                    }
                    if e == SandboxError::Busy {
                        held.refused = Some(Refusal::Busy);
                        held.note(RunOutcome::Busy);
                    } else {
                        held.note(RunOutcome::Error);
                    }
                    return Err(e);
                }
            }
        }
        // The wait for a slot came out of the budget too.
        match held.left() {
            Some(Duration::ZERO) => {
                held.release();
                held.note(RunOutcome::Timeout);
                return Ok(out_of_time());
            }
            Some(left) => job.deadline = job.deadline.min(left),
            None => {}
        }
        let slot = held.slot.as_ref().expect("taken above");
        let result = handle.block_on(self.sandbox.run_in_slot(slot, job));
        if held.left() == Some(Duration::ZERO) {
            held.release();
        }
        match result {
            Ok((out, outcome)) => {
                held.note(outcome);
                Ok(out)
            }
            Err(e) => {
                held.note(RunOutcome::Error);
                Err(e)
            }
        }
    }

    fn work_mount(&self) -> Mount {
        Mount {
            guest: WORK,
            files: self.inputs.work.clone(),
            writable: true,
        }
    }

    fn run(&self, job: Job) -> Result<ProcessOutput, String> {
        self.run_job(job).map_err(|e| e.to_string())
    }
}

/// The error a refused job returns: the refusal's message, as the check
/// shows it (a busy slot reads [`BUSY_MESSAGE`]).
fn refused(r: &Refusal) -> SandboxError {
    match r {
        Refusal::Busy => SandboxError::Busy,
        Refusal::Quota(q) => SandboxError::Refused(q.message()),
    }
}

impl Exec for SandboxExec {
    fn set_deadline(&self, deadline: Option<Instant>) -> Option<Instant> {
        std::mem::replace(&mut self.lock().deadline, deadline)
    }

    /// At most the sandbox's `max_check_secs`.
    fn check_secs(&self, timeout_secs: u64) -> u64 {
        timeout_secs.min(self.sandbox.config().max_check_secs)
    }

    /// `python /module/<script> <args…>` with `MODULE_DIR=/module`,
    /// `LESSON_DIR=/module/<chapter>/<lesson>` and `WORK_DIR=/work`, in
    /// `/work`, for at most `timeout_secs` (capped by the sandbox's
    /// `max_check_secs`). `script` is the host path `check::module_path`
    /// resolved; it must be one of the mounted module files.
    fn python(
        &self,
        ctx: &CheckContext,
        script: &Path,
        args: &[String],
        timeout_secs: u64,
    ) -> Result<ProcessOutput, String> {
        let rel = relative(ctx.module_dir, script)
            .ok_or_else(|| "the check script is outside the module".to_string())?;
        if !self.inputs.module_names().any(|n| n == rel) {
            return Err(format!(
                "the check script {rel} isn't among the lesson's files the server can see"
            ));
        }
        let lesson = relative(ctx.module_dir, ctx.lesson_dir)
            .ok_or_else(|| "the lesson folder is outside its module".to_string())?;
        let mut argv = vec!["python".to_string(), format!("{MODULE}/{rel}")];
        argv.extend(args.iter().cloned());
        let secs = self.check_secs(timeout_secs);
        self.run(Job {
            argv,
            env: vec![
                ("MODULE_DIR".into(), MODULE.into()),
                ("LESSON_DIR".into(), format!("{MODULE}/{lesson}")),
            ],
            mounts: vec![
                self.work_mount(),
                Mount {
                    guest: MODULE,
                    files: self.inputs.module.clone(),
                    writable: false,
                },
            ],
            deadline: Duration::from_secs(secs),
        })
    }

    /// `python /work/<file>` with only `/work` mounted, for at most
    /// `timeout_secs` (capped by `max_run_secs`). `/work/` is taken off the
    /// paths in its output, as the local app takes off the working copy's.
    fn python_run(
        &self,
        _: &CheckContext,
        file: &str,
        timeout_secs: u64,
    ) -> Result<ProcessOutput, String> {
        let Some(rel) = relative(Path::new(""), Path::new(file)) else {
            return Ok(learner_error(format!(
                "{file} must be a file in the working folder"
            )));
        };
        if !self.inputs.work_names().any(|n| n == rel) {
            return Ok(learner_error(format!("{file} doesn't exist yet")));
        }
        let secs = timeout_secs.min(self.sandbox.config().max_run_secs);
        let mut out = self.run(Job {
            argv: vec!["python".to_string(), format!("{WORK}/{rel}")],
            env: Vec::new(),
            mounts: vec![self.work_mount()],
            deadline: Duration::from_secs(secs),
        })?;
        out.stdout = shorten_work(&out.stdout);
        out.stderr = shorten_work(&out.stderr);
        Ok(out)
    }

    /// The learner's files as stored (or their starters): `ctx.work_dir` is
    /// the lesson folder on the server.
    fn work_files(&self) -> Option<&[(String, Vec<u8>)]> {
        Some(&self.inputs.work)
    }

    /// The seed, then the query's first statement, by SQLite in the
    /// sandbox, under `sql::SQL_DEADLINE`.
    fn sql(
        &self,
        _: &CheckContext,
        seed_sql: &str,
        query_sql: &str,
    ) -> Result<SqlResult, SqlFailure> {
        super::sql::rows(self, seed_sql, query_sql)
    }

    /// SQL Run by SQLite in the sandbox, for at most `timeout_secs` (capped
    /// by `max_run_secs`).
    fn sql_run(
        &self,
        _: &CheckContext,
        seed_sql: &str,
        script_sql: &str,
        echo: bool,
        timeout_secs: u64,
    ) -> Result<SqlRunOutput, String> {
        super::sql::run(self, seed_sql, script_sql, echo, timeout_secs)
    }
}

/// `path` below `base` as a `/`-separated relative name, made only of
/// ordinary components; `None` otherwise.
fn relative(base: &Path, path: &Path) -> Option<String> {
    let rest = path.strip_prefix(base).ok()?;
    let mut parts = Vec::new();
    for c in rest.components() {
        match c {
            Component::Normal(p) => parts.push(p.to_str()?.to_string()),
            Component::CurDir => {}
            _ => return None,
        }
    }
    (!parts.is_empty()).then(|| parts.join("/"))
}

/// Takes `/work/` off paths in Run's output (`File "/work/main.py"` reads
/// `File "main.py"`): only where a path starts, so `a/work/b` is left alone.
fn shorten_work(text: &str) -> String {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| regex::Regex::new(r#"(^|[\s"'(=:,\[])/work/"#).unwrap());
    re.replace_all(text, "$1").into_owned()
}

/// The module files a check of `l` may read: `_lib/` and `_data/` (whole),
/// the plain files of the lesson's chapter folder, and the lesson's own
/// folder (whole). Hidden names and `__pycache__` are left out; a link
/// anywhere is refused.
fn module_files(m: &Module, l: &Lesson) -> Result<Vec<(String, Vec<u8>)>, String> {
    let mut acc = Acc {
        root: &m.root,
        files: Vec::new(),
        bytes: 0,
    };
    for top in ["_lib", "_data"] {
        acc.tree(top, true)?;
    }
    acc.plain_files(&l.chapter_dir)?;
    acc.tree(&format!("{}/{}", l.chapter_dir, l.lesson_dir), false)?;
    Ok(acc.files)
}

struct Acc<'a> {
    root: &'a Path,
    files: Vec<(String, Vec<u8>)>,
    bytes: usize,
}

fn skipped(name: &str) -> bool {
    name.starts_with('.') || name == "__pycache__"
}

fn sorted_entries(dir: &Path) -> Result<Vec<(String, fs::FileType)>, String> {
    let mut out = Vec::new();
    for e in fs::read_dir(dir).map_err(|e| format!("{} can't be read: {e}", dir.display()))? {
        let e = e.map_err(|e| format!("{} can't be read: {e}", dir.display()))?;
        let name = e
            .file_name()
            .to_str()
            .ok_or_else(|| format!("{} holds a name that isn't UTF-8", dir.display()))?
            .to_string();
        let kind = e
            .file_type()
            .map_err(|e| format!("{name} can't be read: {e}"))?;
        if !skipped(&name) {
            out.push((name, kind));
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(out)
}

impl Acc<'_> {
    /// Adds the folder `rel` and everything under it. A missing folder is
    /// fine when `optional` (a module without `_data/`).
    fn tree(&mut self, rel: &str, optional: bool) -> Result<(), String> {
        let path = self.root.join(rel);
        match fs::symlink_metadata(&path) {
            Err(e) if optional && e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(format!("{rel} can't be read: {e}")),
            Ok(m) if m.file_type().is_symlink() => Err(linked(rel)),
            Ok(m) if !m.is_dir() => Err(format!("{rel} is not a folder")),
            Ok(_) => {
                for (name, kind) in sorted_entries(&path)? {
                    let child = format!("{rel}/{name}");
                    if kind.is_symlink() {
                        return Err(linked(&child));
                    } else if kind.is_dir() {
                        self.tree(&child, false)?;
                    } else if kind.is_file() {
                        self.file(&child)?;
                    }
                }
                Ok(())
            }
        }
    }

    /// Adds the files directly in the folder `rel`, not its folders.
    fn plain_files(&mut self, rel: &str) -> Result<(), String> {
        for (name, kind) in sorted_entries(&self.root.join(rel))? {
            let child = format!("{rel}/{name}");
            if kind.is_symlink() {
                return Err(linked(&child));
            } else if kind.is_file() {
                self.file(&child)?;
            }
        }
        Ok(())
    }

    fn file(&mut self, rel: &str) -> Result<(), String> {
        if self.files.len() >= MAX_INPUT_FILES {
            return Err(format!(
                "the lesson's files are more than {MAX_INPUT_FILES}, the most a run can take"
            ));
        }
        let room = MAX_MODULE_INPUT_BYTES - self.bytes;
        let mut data = Vec::new();
        fs::File::open(self.root.join(rel))
            .and_then(|f| f.take(room as u64 + 1).read_to_end(&mut data))
            .map_err(|e| format!("{rel} can't be read: {e}"))?;
        if data.len() > room {
            return Err(format!(
                "the lesson's files come to more than {} MiB, the most a run can take",
                MAX_MODULE_INPUT_BYTES / (1024 * 1024)
            ));
        }
        self.bytes += data.len();
        self.files.push((rel.to_string(), data));
        Ok(())
    }
}

fn linked(rel: &str) -> String {
    format!("{rel} is a symbolic link, which the server doesn't follow")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_names_are_plain() {
        let base = Path::new("/m");
        assert_eq!(
            relative(base, Path::new("/m/_lib/a.py")).as_deref(),
            Some("_lib/a.py")
        );
        assert_eq!(
            relative(base, Path::new("/m/./c/l")).as_deref(),
            Some("c/l")
        );
        assert_eq!(relative(base, Path::new("/m")), None);
        assert_eq!(relative(base, Path::new("/elsewhere/a.py")), None);
        assert_eq!(relative(Path::new(""), Path::new("../a.py")), None);
        assert_eq!(relative(Path::new(""), Path::new("/a.py")), None);
        assert_eq!(
            relative(Path::new(""), Path::new("sub/a.py")).as_deref(),
            Some("sub/a.py")
        );
    }

    #[test]
    fn only_path_starts_are_shortened() {
        let tb =
            "Traceback (most recent call last):\n  File \"/work/main.py\", line 2, in <module>\n";
        assert_eq!(
            shorten_work(tb),
            "Traceback (most recent call last):\n  File \"main.py\", line 2, in <module>\n"
        );
        assert_eq!(
            shorten_work("/work/x a/work/b ['/work/c']"),
            "x a/work/b ['c']"
        );
        assert_eq!(shorten_work("/workshop/x"), "/workshop/x");
    }
}
