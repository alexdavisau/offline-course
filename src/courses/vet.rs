//! Import vetting jobs (Plan 2e): every course read from a package is
//! checked before anyone can see it, and nothing of it runs on the host.
//!
//! Per course, in this order (E3): the version rules
//! ([`CourseStore::plan_install_files`]); staging ([`layout::stage`]:
//! unpack, load, `static_problems`); with the sandbox on, the vetting
//! runner on the staged folder ([`crate::validate::vet_in_sandbox`]: each
//! sandboxable lesson's check against its solution, which must pass, and
//! its starter, which must fail); then, unless it's a dry run,
//! [`layout::commit`] and the `cm_versions` row; then, for a **new** id
//! only, activation and a reload (no event can use an id never loaded). An
//! update stays `ready`. A course that fails anywhere has its staging
//! folder dropped, so nothing of it stays on disk. Vetting never calls
//! `validate_module`, whose host runner runs code natively. The
//! scheduler's job ([`run_scheduled`], the daily check) activates and
//! restores nothing: what it installs stays `ready` for **Update**.
//!
//! One job runs at a time, off the async workers. A person's second import
//! is refused ([`ANOTHER_IMPORT`], or [`CHECK_RUNNING`] while the
//! scheduler's runs); the scheduler's job waits for the slot instead, so a
//! person's import never makes the daily check fail (E8). Jobs are kept in
//! memory with the last [`KEPT_JOBS`] reports. Each writes `job_started`
//! and `job_ended` rows to `cm_log`; at start-up, [`recover`] gives every
//! `job_started` without an end a `job_interrupted` row, and moves any
//! version folder without a `cm_versions` row (a crash between commit and
//! record, or a `progress.db` restored from before that install) aside to
//! `.orphan-*`, never deleting it, so that version can be imported again
//! (E37). A crashed job's `.staging-*` folder is swept by the library load
//! once it is [`crate::module::STALE_STAGING`] old; a live job's never is
//! (`bundle::is_held`), however long it runs.
//!
//! A job has a deadline ([`DEADLINE`], [`Jobs::set_deadline`]), counted
//! from when it takes the slot: past it, the job stops before its next
//! course, before committing one, and before each sandbox run (a run
//! already started ends within its own check timeout), and ends
//! [`TOOK_TOO_LONG`], with nothing of the unfinished course left.

use std::collections::{HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::json;
use tokio::sync::{watch, OwnedSemaphorePermit, Semaphore};

use super::package::{Bundle, Package};
use super::swap::{self, Change};
use super::visibility::{self, Visibility};
use super::{layout, CourseState, CourseStore, InstallPlan, LogEntry, Origin, Refusal};
use crate::diag::Diagnostic;
use crate::server::LogSink;
use crate::web::{AppState, LibrarySource, SharedModules};

/// A job's id.
pub type JobId = String;

/// How many jobs (and their reports) are kept in memory.
pub const KEPT_JOBS: usize = 20;
/// A person's import while another person's runs.
pub const ANOTHER_IMPORT: &str = "Another import is running";
/// A person's import while the scheduler's daily check runs.
pub const CHECK_RUNNING: &str = "The daily check is running; try again in a minute";
/// Why a lesson got only the static checks, as its report says.
pub const STATICALLY_ONLY: &str = "checked statically only";
/// The longest a job may hold the import slot, by default.
pub const DEADLINE: Duration = Duration::from_secs(10 * 60);
/// The longest an upload's body may take to arrive, by default. The
/// upload holds the import slot while it arrives (Task 5 review I1), so
/// a slow or stalled body must not hold it indefinitely (re-review N4):
/// 25 MB in two minutes is about 1.7 Mbit/s.
pub const BODY_DEADLINE: Duration = Duration::from_secs(120);
pub use crate::validate::TOOK_TOO_LONG;

/// What became of one course.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    /// Installed and active: a new id, an upload's update (through
    /// [`super::swap`]), or a removed course restored by its re-import.
    Installed,
    /// An update, installed and waiting to be activated; from the daily
    /// check, also a course its source never had (the check activates
    /// nothing).
    Ready,
    /// That version is already installed with the same content.
    Noop,
    /// Not installed: see its diagnostics.
    Refused,
    /// An upload's update that a live event holds back: installed as
    /// `ready`, waiting in "Updates available"; its diagnostics name the
    /// event.
    WaitingForEvent,
}

impl Outcome {
    fn as_str(self) -> &'static str {
        match self {
            Outcome::Installed => "installed",
            Outcome::Ready => "ready",
            Outcome::Noop => "noop",
            Outcome::Refused => "refused",
            Outcome::WaitingForEvent => "waiting_for_event",
        }
    }
}

/// A lesson that got only the static checks, and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SkippedLesson {
    pub key: String,
    pub reason: String,
}

/// One course's part of a job's report.
#[derive(Clone, Debug, Serialize)]
pub struct CourseReport {
    pub id: String,
    pub version: String,
    /// On a dry run, what would have become of it; nothing was installed.
    pub outcome: Outcome,
    pub dry_run: bool,
    /// What refused it, naming files by their place in the course.
    pub diagnostics: Vec<String>,
    pub skipped_lessons: Vec<SkippedLesson>,
    /// Files in its folder left out (dotfiles, `__pycache__/`).
    pub skipped_files: Vec<String>,
}

/// What a job did.
#[derive(Clone, Debug, Default, Serialize)]
pub struct JobReport {
    pub courses: Vec<CourseReport>,
    /// Package files outside every course folder, left out.
    pub skipped_files: Vec<String>,
}

/// Where a job is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum JobState {
    /// Waiting for the import slot (the scheduler's job only).
    Waiting,
    Running,
    Done,
    /// Stopped before the end, never because of a course: the sandbox
    /// stayed busy, or the job failed itself.
    Interrupted {
        reason: String,
    },
}

/// One job as the manage screens see it.
#[derive(Clone, Debug, Serialize)]
pub struct Job {
    pub id: JobId,
    /// The person's user id; `None` for the scheduler.
    pub by: Option<String>,
    pub dry_run: bool,
    #[serde(flatten)]
    pub state: JobState,
    pub lessons_checked: usize,
    pub lessons_total: usize,
    pub report: JobReport,
}

impl Job {
    pub fn finished(&self) -> bool {
        matches!(self.state, JobState::Done | JobState::Interrupted { .. })
    }
}

/// Who holds the import slot.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Holder {
    Person,
    Scheduler,
}

/// The import slot and the jobs kept in memory. One per server
/// (`ServerState.jobs`).
pub struct Jobs {
    slot: Arc<Semaphore>,
    holder: Mutex<Option<Holder>>,
    jobs: Mutex<VecDeque<Job>>,
    changed: watch::Sender<()>,
    deadline: Mutex<Duration>,
    body_deadline: Mutex<Duration>,
    #[cfg(feature = "sandbox")]
    busy: Mutex<crate::validate::BusyPolicy>,
}

impl Default for Jobs {
    fn default() -> Self {
        Self {
            slot: Arc::new(Semaphore::new(1)),
            holder: Mutex::new(None),
            jobs: Mutex::new(VecDeque::new()),
            changed: watch::channel(()).0,
            deadline: Mutex::new(DEADLINE),
            body_deadline: Mutex::new(BODY_DEADLINE),
            #[cfg(feature = "sandbox")]
            busy: Mutex::new(Default::default()),
        }
    }
}

impl std::fmt::Debug for Jobs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Jobs")
    }
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Jobs {
    /// The job `id`, if it is still kept.
    pub fn get(&self, id: &str) -> Option<Job> {
        lock(&self.jobs).iter().find(|j| j.id == id).cloned()
    }

    /// The kept jobs, oldest first.
    pub fn list(&self) -> Vec<Job> {
        lock(&self.jobs).iter().cloned().collect()
    }

    /// Waits until job `id` has finished and returns it; `None` if it
    /// isn't kept.
    pub async fn wait(&self, id: &str) -> Option<Job> {
        let mut rx = self.changed.subscribe();
        loop {
            match self.get(id) {
                Some(j) if !j.finished() => {}
                other => return other,
            }
            if rx.changed().await.is_err() {
                return self.get(id);
            }
        }
    }

    /// How vetting treats a busy sandbox (tests shorten the wait).
    #[cfg(feature = "sandbox")]
    pub fn set_busy_policy(&self, p: crate::validate::BusyPolicy) {
        *lock(&self.busy) = p;
    }

    /// How long a job may hold the slot (default [`DEADLINE`]); jobs
    /// started afterwards use it.
    pub fn set_deadline(&self, d: Duration) {
        *lock(&self.deadline) = d;
    }

    /// How long an upload's body may take to arrive while it holds the
    /// slot (default [`BODY_DEADLINE`]; tests shorten it).
    pub fn set_body_deadline(&self, d: Duration) {
        *lock(&self.body_deadline) = d;
    }

    pub fn body_deadline(&self) -> Duration {
        *lock(&self.body_deadline)
    }

    /// Whether `permit` is this server's import slot.
    fn holds(&self, permit: &OwnedSemaphorePermit) -> bool {
        Arc::ptr_eq(permit.semaphore(), &self.slot)
    }

    fn refusal(&self) -> Refusal {
        Refusal::Conflict(
            match *lock(&self.holder) {
                Some(Holder::Scheduler) => CHECK_RUNNING,
                _ => ANOTHER_IMPORT,
            }
            .to_string(),
        )
    }

    fn add(&self, job: Job) {
        let mut jobs = lock(&self.jobs);
        jobs.push_back(job);
        while jobs.len() > KEPT_JOBS {
            match jobs.iter().position(Job::finished) {
                Some(i) => {
                    jobs.remove(i);
                }
                None => break,
            }
        }
        drop(jobs);
        self.changed.send_replace(());
    }

    fn update(&self, id: &str, f: impl FnOnce(&mut Job)) {
        if let Some(j) = lock(&self.jobs).iter_mut().find(|j| j.id == id) {
            f(j);
        }
        self.changed.send_replace(());
    }
}

/// A person's hold on the import slot, taken before anything of an
/// import is read or fetched (an upload's body, a GitHub zipball), so at
/// most one import's bytes are in memory at a time (E28) and a second
/// person is refused at once. Handed to [`run_reserved`]; dropping it
/// unused frees the slot.
pub struct Reservation {
    permit: Option<OwnedSemaphorePermit>,
    jobs: Arc<Jobs>,
}

impl Drop for Reservation {
    fn drop(&mut self) {
        if self.permit.take().is_some() {
            *lock(&self.jobs.holder) = None;
        }
    }
}

impl std::fmt::Debug for Reservation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Reservation")
    }
}

impl Jobs {
    /// The import slot for a person, now or never: refused with
    /// [`ANOTHER_IMPORT`] (or [`CHECK_RUNNING`]) while any job holds it.
    pub fn reserve(self: &Arc<Self>) -> Result<Reservation, Refusal> {
        let p = self
            .slot
            .clone()
            .try_acquire_owned()
            .map_err(|_| self.refusal())?;
        *lock(&self.holder) = Some(Holder::Person);
        Ok(Reservation {
            permit: Some(p),
            jobs: self.clone(),
        })
    }

    /// The import slot for the scheduler's daily check: it **waits** for
    /// the slot, never refused (E8), and holds it before anything is
    /// fetched, as a person's import does. While it holds the slot a
    /// person's import is refused with [`CHECK_RUNNING`]. Handed to
    /// [`run_scheduled`].
    pub async fn reserve_waiting(self: &Arc<Self>) -> Reservation {
        let p = self
            .slot
            .clone()
            .acquire_owned()
            .await
            .expect("the import slot is never closed");
        *lock(&self.holder) = Some(Holder::Scheduler);
        Reservation {
            permit: Some(p),
            jobs: self.clone(),
        }
    }
}

/// Everything a job's blocking body needs.
struct Ctx {
    id: JobId,
    /// For [`super::swap`]: an upload's update activates through it.
    app: AppState,
    jobs: Arc<Jobs>,
    store: Arc<CourseStore>,
    modules: Arc<SharedModules>,
    modules_dir: Option<PathBuf>,
    data_dir: PathBuf,
    #[cfg(feature = "sandbox")]
    sandbox: Option<Arc<crate::sandbox::Sandbox>>,
    #[cfg(feature = "sandbox")]
    busy: crate::validate::BusyPolicy,
    /// How long it may hold the slot, and when that runs out (set once it
    /// holds the slot).
    limit: Duration,
    until: Instant,
    log: LogSink,
    by: Option<String>,
    origin: Origin,
    dry_run: bool,
    /// The rule a new course gets (an upload's `visibility`); `None`
    /// leaves the default, visible to all.
    visibility: Option<Visibility>,
    /// The scheduler's job ([`run_scheduled`]): it installs what it finds
    /// as `ready` and never activates or restores anything; **Update**
    /// does. Set only by `run_scheduled`, never inferred from `by`.
    never_activate: bool,
    /// Who a course new to the store is recorded as imported by when no
    /// person imports it: the daily check's source's adder, so they can
    /// manage it under `--facilitator-course-scope own`.
    owner: Option<String>,
}

/// Starts a job that vets and installs `package`'s courses from `origin`,
/// as `by` (a user id; `None` is the scheduler), and returns its id at
/// once; [`Jobs::get`] and [`Jobs::wait`] follow it. A dry run stages and
/// vets, then drops the folder: no folder, row or reload. Refused with
/// 409 while another job holds the slot, unless `by` is `None`: the
/// scheduler's job waits for it. Call it inside a tokio runtime.
pub fn run(
    state: &AppState,
    package: Package,
    origin: Origin,
    by: Option<&str>,
    dry_run: bool,
) -> Result<JobId, Refusal> {
    start(state, None, package, origin, by, dry_run, None, None)
}

/// [`run`], giving each course the package installs as new the rule
/// `visibility` before it is activated, so it is never visible to anyone
/// else, even for a moment. Courses it updates keep theirs.
pub fn run_with_visibility(
    state: &AppState,
    package: Package,
    origin: Origin,
    by: Option<&str>,
    dry_run: bool,
    visibility: Option<Visibility>,
) -> Result<JobId, Refusal> {
    start(state, None, package, origin, by, dry_run, visibility, None)
}

/// [`run_with_visibility`] for a person (`by`) who already holds the slot:
/// `reservation` (from [`Jobs::reserve`] on this server's jobs) is the
/// job's slot. `visibility` is the rule a new course gets (`None`: the
/// default, visible to all).
pub fn run_reserved(
    state: &AppState,
    reservation: Reservation,
    package: Package,
    origin: Origin,
    by: &str,
    dry_run: bool,
    visibility: Option<Visibility>,
) -> Result<JobId, Refusal> {
    start(
        state,
        Some(reservation),
        package,
        origin,
        Some(by),
        dry_run,
        visibility,
        None,
    )
}

/// The scheduler's job (the daily check, Plan 2e Task 6) on the slot it
/// waited for ([`Jobs::reserve_waiting`]). Nothing it finds is activated:
/// a new version, or a course the source never had, is installed as
/// `ready`, and a removed course stays removed (and isn't vetted). A
/// course new to the store is recorded as imported by `owner`, the
/// source's adder (Task 6 review I1).
pub fn run_scheduled(
    state: &AppState,
    reservation: Reservation,
    package: Package,
    origin: Origin,
    owner: Option<String>,
) -> Result<JobId, Refusal> {
    let scheduled = Scheduled { owner };
    start(
        state,
        Some(reservation),
        package,
        origin,
        None,
        false,
        None,
        Some(scheduled),
    )
}

/// What marks a job as the scheduler's, and who its new courses belong to.
struct Scheduled {
    owner: Option<String>,
}

#[allow(clippy::too_many_arguments)]
fn start(
    state: &AppState,
    reservation: Option<Reservation>,
    package: Package,
    origin: Origin,
    by: Option<&str>,
    dry_run: bool,
    visibility: Option<Visibility>,
    scheduled: Option<Scheduled>,
) -> Result<JobId, Refusal> {
    let server = state
        .server
        .as_ref()
        .ok_or_else(|| Refusal::Conflict("course imports are on the server only".into()))?;
    let Some(LibrarySource::Server {
        modules_dir,
        data_dir,
        courses,
    }) = state.modules.source()
    else {
        return Err(Refusal::Conflict(
            "this server's library can't take imported courses".into(),
        ));
    };
    let handle = tokio::runtime::Handle::try_current()
        .map_err(|_| Refusal::Store(anyhow::anyhow!("vet::run needs a tokio runtime")))?;
    let jobs = server.jobs.clone();
    // A person never waits: the slot is free (or already theirs) or the
    // import is refused.
    let permit = match (by, reservation) {
        (_, Some(mut r)) => {
            if !Arc::ptr_eq(&r.jobs, &jobs) {
                return Err(Refusal::Store(anyhow::anyhow!(
                    "an import slot from another server"
                )));
            }
            // The job now owns the slot; the holder stays a person.
            r.permit.take()
        }
        (Some(_), None) => {
            let p = jobs
                .slot
                .clone()
                .try_acquire_owned()
                .map_err(|_| jobs.refusal())?;
            *lock(&jobs.holder) = Some(Holder::Person);
            Some(p)
        }
        (None, None) => None,
    };
    let id = uuid::Uuid::new_v4().to_string();
    jobs.add(Job {
        id: id.clone(),
        by: by.map(str::to_string),
        dry_run,
        state: if permit.is_some() {
            JobState::Running
        } else {
            JobState::Waiting
        },
        lessons_checked: 0,
        lessons_total: 0,
        report: JobReport {
            courses: Vec::new(),
            skipped_files: package.skipped.clone(),
        },
    });
    let ctx = Ctx {
        id: id.clone(),
        app: state.clone(),
        jobs: jobs.clone(),
        store: courses.clone(),
        modules: state.modules.clone(),
        modules_dir: modules_dir.clone(),
        data_dir: data_dir.clone(),
        #[cfg(feature = "sandbox")]
        sandbox: state.sandbox.clone(),
        #[cfg(feature = "sandbox")]
        busy: *lock(&jobs.busy),
        limit: *lock(&jobs.deadline),
        until: Instant::now(),
        log: server.log.clone(),
        by: by.map(str::to_string),
        origin,
        dry_run,
        visibility,
        never_activate: scheduled.is_some(),
        owner: scheduled.and_then(|s| s.owner),
    };
    handle.spawn(async move {
        let permit = match permit {
            Some(p) => p,
            None => match jobs.slot.clone().acquire_owned().await {
                Ok(p) => {
                    *lock(&jobs.holder) = Some(Holder::Scheduler);
                    jobs.update(&ctx.id, |j| j.state = JobState::Running);
                    p
                }
                Err(_) => return,
            },
        };
        let mut ctx = ctx;
        ctx.until = Instant::now() + ctx.limit;
        let (id, store, log) = (ctx.id.clone(), ctx.store.clone(), ctx.log.clone());
        let by = ctx.by.clone();
        // The body holds the slot too, as the proof `quarantine_orphans` takes.
        let permit = Arc::new(permit);
        let slot = permit.clone();
        let body = move || work(ctx, &slot, package.bundles);
        let state = match tokio::task::spawn_blocking(body).await {
            Ok(s) => s,
            // The body panicked: its end row is written here instead.
            Err(_) => {
                let reason = "interrupted: the import stopped unexpectedly".to_string();
                end(&store, &log, &id, by.as_deref(), &reason);
                JobState::Interrupted { reason }
            }
        };
        *lock(&jobs.holder) = None;
        drop(permit);
        jobs.update(&id, |j| j.state = state);
    });
    Ok(id)
}

/// Writes a job's end row and log line.
fn end(store: &CourseStore, log: &LogSink, id: &str, by: Option<&str>, outcome: &str) {
    let _ = store.append_log(&LogEntry {
        actor: by,
        action: "job_ended",
        course_id: None,
        source_id: None,
        outcome,
        data: json!({ "job": id }),
    });
    log(format!("course import job {id}: {outcome}"));
}

/// Whether the job is past its deadline.
fn late(ctx: &Ctx) -> bool {
    Instant::now() >= ctx.until
}

/// A job's body, on a blocking thread holding the import slot (`slot`).
fn work(ctx: Ctx, slot: &OwnedSemaphorePermit, bundles: Vec<Bundle>) -> JobState {
    let by = ctx.by.as_deref();
    let names: Vec<String> = bundles
        .iter()
        .map(|b| format!("{}@{}", b.id, b.version))
        .collect();
    let started = ctx.store.append_log(&LogEntry {
        actor: by,
        action: "job_started",
        course_id: None,
        source_id: ctx.origin.source_id(),
        outcome: "started",
        data: json!({ "job": ctx.id, "dry_run": ctx.dry_run, "courses": names }),
    });
    if started.is_err() {
        let reason = "interrupted: the course store failed".to_string();
        (ctx.log)(format!("course import job {}: {reason}", ctx.id));
        return JobState::Interrupted { reason };
    }
    (ctx.log)(format!(
        "course import job {} started by {}: {}{}",
        ctx.id,
        by.unwrap_or("the scheduler"),
        names.join(", "),
        if ctx.dry_run { " (dry run)" } else { "" }
    ));
    // A crash between an earlier commit and its record (or a restored
    // database) left a folder that would refuse this version again.
    for line in quarantine_orphans(&ctx.store, &ctx.data_dir, &ctx.jobs, slot) {
        (ctx.log)(line);
    }
    let bundled = crate::module::bundled_ids(ctx.modules_dir.as_deref());
    let mut state = JobState::Done;
    let mut reload = false;
    // New courses activated here, not through a swap (which records
    // their saved answers itself).
    let mut activated_here = Vec::new();
    for b in bundles {
        if late(&ctx) {
            state = JobState::Interrupted {
                reason: TOOK_TOO_LONG.to_string(),
            };
            break;
        }
        match course(&ctx, b, &bundled) {
            Ok((report, activated)) => {
                reload |= activated;
                if activated {
                    activated_here.push((report.id.clone(), report.version.clone()));
                }
                (ctx.log)(format!(
                    "course import {}@{}: {}{} by {}",
                    report.id,
                    report.version,
                    report.outcome.as_str(),
                    if report.dry_run { " (dry run)" } else { "" },
                    by.unwrap_or("the scheduler")
                ));
                ctx.jobs.update(&ctx.id, |j| j.report.courses.push(report));
            }
            Err(reason) => {
                state = JobState::Interrupted { reason };
                break;
            }
        }
    }
    if reload {
        ctx.modules.reload();
    }
    // Answers a phone sent for these ids and versions while they weren't
    // here (Phase 17).
    for (id, version) in &activated_here {
        crate::web::replay_logged(&ctx.app, id, version);
    }
    let outcome = match &state {
        JobState::Interrupted { reason } => reason.clone(),
        _ => "done".to_string(),
    };
    end(&ctx.store, &ctx.log, &ctx.id, by, &outcome);
    state
}

/// One course through the steps; `Err` only when the job must stop (the
/// sandbox stayed busy, or the deadline passed), never because of the
/// course. The flag says whether a new course was activated (the library
/// needs a reload).
fn course(ctx: &Ctx, b: Bundle, bundled: &HashSet<String>) -> Result<(CourseReport, bool), String> {
    let name = format!("{}@{}", b.id, b.version);
    let mut report = CourseReport {
        id: b.id.clone(),
        version: b.version.clone(),
        outcome: Outcome::Refused,
        dry_run: ctx.dry_run,
        diagnostics: Vec::new(),
        skipped_lessons: Vec::new(),
        skipped_files: b.skipped.clone(),
    };
    let by = ctx.by.as_deref();
    let done = |mut report: CourseReport, outcome: Outcome, diags: Vec<String>| {
        report.outcome = outcome;
        report.diagnostics.extend(diags);
        // `install` and `activate` log themselves; the rest is logged here.
        // A dry run's row says what it would have done, under `would`.
        if !matches!(outcome, Outcome::Installed | Outcome::Ready) || ctx.dry_run {
            let _ = ctx.store.append_log(&LogEntry {
                actor: by,
                action: "vet",
                course_id: Some(&report.id),
                source_id: ctx.origin.source_id(),
                outcome: if ctx.dry_run {
                    "dry_run"
                } else {
                    outcome.as_str()
                },
                data: json!({
                    "job": ctx.id,
                    "version": report.version,
                    "would": outcome.as_str(),
                    "problems": report.diagnostics.len(),
                }),
            });
        }
        report
    };
    let text = |d: Vec<Diagnostic>| d.iter().map(ToString::to_string).collect::<Vec<_>>();

    // The daily check leaves a removed course alone: no staging, no
    // vetting, no version nobody would see (Task 6 review M4).
    if ctx.never_activate
        && ctx
            .store
            .course(&b.id)
            .ok()
            .flatten()
            .is_some_and(|c| c.state == CourseState::Removed)
    {
        let why = format!("{name}: removed, so the daily check leaves it alone");
        return Ok((done(report, Outcome::Noop, vec![why]), false));
    }
    let plan = match ctx
        .store
        .plan_install_files(&b.id, &b.version, &b.files, &ctx.origin, bundled)
    {
        Ok(p) => p,
        Err(r) => {
            return Ok((
                done(report, Outcome::Refused, vec![format!("{name}: {r}")]),
                false,
            ))
        }
    };
    // An upload's rule is for a new course: one for an imported course
    // with another rule is refused, never ignored.
    if let Some(rule) = &ctx.visibility {
        let existing = ctx.store.course(&b.id).map_err(|e| e.to_string());
        let differs = match existing {
            Ok(Some(c)) => Visibility::parse(&c.visibility_json).as_ref() != Some(rule),
            Ok(None) => false,
            Err(e) => {
                let why = format!("{name}: the course store failed: {e}");
                return Ok((done(report, Outcome::Refused, vec![why]), false));
            }
        };
        if differs {
            let why = format!("{name}: {}", visibility::upload_rule_conflict(&b.id));
            return Ok((done(report, Outcome::Refused, vec![why]), false));
        }
        // A new course's rule may not orphan an assignment of its id (E10):
        // since Plan 2e.1 an id a server bundled can have them.
        if matches!(plan, InstallPlan::New { .. }) && *rule != Visibility::ALL {
            if let Err(r) = ctx.store.check_import_rule(&b.id, rule) {
                return Ok((
                    done(report, Outcome::Refused, vec![format!("{name}: {r}")]),
                    false,
                ));
            }
        }
    }
    // A removed course comes back when its source imports it again.
    // The scheduler never gets here with one (above).
    let removed = ctx.store.course(&b.id).ok().flatten().is_some_and(|c| {
        c.state == CourseState::Removed && c.source_id.as_deref() == ctx.origin.source_id()
    });
    if plan == InstallPlan::NoOp {
        if !removed {
            // Imported again, the same files (M3): its permanently deleted
            // mark goes and its saved answers are recorded.
            if !ctx.dry_run {
                crate::web::replay_logged(&ctx.app, &report.id, &report.version);
            }
            return Ok((done(report, Outcome::Noop, vec![]), false));
        }
        if ctx.dry_run {
            return Ok((done(report, Outcome::Installed, vec![]), false));
        }
        let change = Change::Restore {
            course: report.id.clone(),
            version: report.version.clone(),
        };
        let (outcome, why) = through_swap(ctx, &change, &name);
        return Ok((done(report, outcome, why), false));
    }
    let staged = match layout::stage(&ctx.data_dir, &b.id, &b.version, &b.files) {
        Ok(s) => s,
        Err(d) => return Ok((done(report, Outcome::Refused, text(d)), false)),
    };
    drop(b);
    let lessons = staged.module().lessons().count();
    ctx.jobs.update(&ctx.id, |j| j.lessons_total += lessons);
    // The vetting runner, or the static checks only (staging made them).
    let (problems, vetting) = vet(ctx, &staged, &name, &mut report)?;
    // Past the deadline nothing more is installed (`staged` goes).
    if late(ctx) {
        return Err(TOOK_TOO_LONG.to_string());
    }
    if !problems.is_empty() {
        return Ok((done(report, Outcome::Refused, problems), false));
    }
    let would = match plan {
        InstallPlan::New { .. } => Outcome::Installed,
        _ => Outcome::Ready,
    };
    if ctx.dry_run {
        // What a real import would do now: an upload's update (or a
        // restore) activates unless a live event holds it back.
        let mut why = Vec::new();
        let would = match would {
            Outcome::Ready if removed || ctx.origin == Origin::Upload => {
                match live_event(ctx, &report.id) {
                    Some(title) => {
                        why.push(format!(
                            "{name} would wait in Updates available: {}",
                            swap::in_use(&title)
                        ));
                        Outcome::WaitingForEvent
                    }
                    None => Outcome::Installed,
                }
            }
            w => w,
        };
        return Ok((done(report, would, why), false));
    }
    let dir = match layout::commit(staged, &ctx.data_dir) {
        Ok(d) => d,
        Err(d) => return Ok((done(report, Outcome::Refused, text(d)), false)),
    };
    let vetting = json!({ "vetting": vetting, "skipped_files": report.skipped_files });
    // A new course's rule goes in with its row, before anything loads it.
    if let Err(r) = ctx.store.record_install_owned(
        &report.id,
        &report.version,
        &plan,
        &ctx.origin,
        &vetting,
        by,
        ctx.visibility.as_ref(),
        ctx.owner.as_deref().or(by),
    ) {
        // Never a folder without its row.
        let _ = std::fs::remove_dir_all(&dir);
        return Ok((
            done(report, Outcome::Refused, vec![format!("{name}: {r}")]),
            false,
        ));
    }
    // Committed, activated or not (M3): the version's permanently deleted
    // mark goes and its saved answers are recorded at it.
    crate::web::replay_logged(&ctx.app, &report.id, &report.version);
    if would == Outcome::Ready {
        // An upload is the explicit act: its update activates now, unless
        // a live event uses the course. A source's update waits for Update.
        let change = if removed {
            Change::Restore {
                course: report.id.clone(),
                version: report.version.clone(),
            }
        } else if ctx.origin == Origin::Upload {
            Change::Activate {
                course: report.id.clone(),
                version: report.version.clone(),
            }
        } else {
            return Ok((done(report, Outcome::Ready, vec![]), false));
        };
        let (outcome, why) = through_swap(ctx, &change, &name);
        return Ok((done(report, outcome, why), false));
    }
    if ctx.never_activate {
        // The daily check found a course its source never had: it waits
        // for Update like any other version it finds.
        return Ok((done(report, Outcome::Ready, vec![]), false));
    }
    match ctx.store.activate(&report.id, &report.version, by) {
        Ok(()) => Ok((done(report, Outcome::Installed, vec![]), true)),
        Err(r) => {
            let why = format!("{name} is installed but couldn't be activated: {r}");
            Ok((done(report, Outcome::Ready, vec![why]), false))
        }
    }
}

/// The title of a live event on `course`, if any (for a dry run's report).
fn live_event(ctx: &Ctx, course: &str) -> Option<String> {
    let server = ctx.app.server.as_ref()?;
    match server.events.live_events_for_module(course) {
        Ok(list) => list.into_iter().next().map(|(_, title, _)| title),
        Err(_) => None,
    }
}

/// `change` through [`swap::swap_blocking`] (this is a blocking thread),
/// for a version just recorded: `Installed` when it is loaded now,
/// `WaitingForEvent` naming the live event that holds it back, otherwise
/// `Ready` with the reason.
fn through_swap(ctx: &Ctx, change: &Change, name: &str) -> (Outcome, Vec<String>) {
    match swap::swap_blocking(&ctx.app, change, ctx.by.as_deref()) {
        Ok(_) => (Outcome::Installed, Vec::new()),
        Err(Refusal::InUse(why)) => (
            Outcome::WaitingForEvent,
            vec![format!("{name} waits in Updates available: {why}")],
        ),
        Err(r) => (
            Outcome::Ready,
            vec![format!("{name} is installed but wasn't activated: {r}")],
        ),
    }
}

/// The vetting runner on a staged course: its problems (files named by
/// their place in the course) and what to record in `vetting_json`. With
/// no sandbox, every lesson is listed as checked statically only.
fn vet(
    ctx: &Ctx,
    staged: &crate::sync::bundle::Staged,
    name: &str,
    report: &mut CourseReport,
) -> Result<(Vec<String>, serde_json::Value), String> {
    let m = staged.module();
    #[cfg(feature = "sandbox")]
    if let Some(sb) = &ctx.sandbox {
        let jobs = ctx.jobs.clone();
        let mut on_lesson = || jobs.update(&ctx.id, |j| j.lessons_checked += 1);
        let v = crate::validate::vet_in_sandbox(m, sb, ctx.busy, ctx.until, &mut on_lesson)?;
        report.skipped_lessons = v
            .statically_only
            .iter()
            .map(|(key, why)| SkippedLesson {
                key: key.clone(),
                reason: format!("{STATICALLY_ONLY}: {why}"),
            })
            .collect();
        let problems = v
            .diagnostics
            .into_iter()
            .map(|d| in_course(d, staged.path(), name).to_string())
            .collect();
        let keys: Vec<&str> = v.statically_only.iter().map(|(k, _)| k.as_str()).collect();
        return Ok((
            problems,
            json!({ "sandbox": true, "lessons_run": v.lessons_run, "statically_only": keys }),
        ));
    }
    #[cfg(not(feature = "sandbox"))]
    let _ = name;
    report.skipped_lessons = m
        .lessons()
        .map(|l| SkippedLesson {
            key: l.key.clone(),
            reason: format!("{STATICALLY_ONLY}: this server has no sandbox to run checks in"),
        })
        .collect();
    let lessons = report.skipped_lessons.len();
    ctx.jobs.update(&ctx.id, |j| j.lessons_checked += lessons);
    let keys: Vec<&str> = report
        .skipped_lessons
        .iter()
        .map(|s| s.key.as_str())
        .collect();
    Ok((
        Vec::new(),
        json!({ "sandbox": false, "lessons_run": 0, "statically_only": keys }),
    ))
}

/// `d` naming its file by its place in the course (`<id>@<version>/…`),
/// not the staging folder.
#[cfg(feature = "sandbox")]
fn in_course(d: Diagnostic, staging: &Path, name: &str) -> Diagnostic {
    d.rebased(staging, name)
}

/// Moves every version folder under `{data}/courses` that has no
/// `cm_versions` row aside to `{data}/courses/.orphan-<unix>-<id>-<version>`,
/// logging each in `cm_log`, and returns a log line for each. Such a folder
/// is either a crash between `layout::commit` and `record_install` or a
/// version installed after the backup a restored `progress.db` came from;
/// the two can't be told apart, so nothing is deleted. An `.orphan-*`
/// folder is never loaded, swept or run, and moving it frees the version
/// for a retry. Only folders an install could have made are touched: an id
/// folder and a version folder, real (never a link), named as an id and a
/// `MAJOR.MINOR.PATCH` version. Only for a holder of `jobs`' import slot
/// (`slot`, checked), so no install is between its two steps.
fn quarantine_orphans(
    store: &CourseStore,
    data_dir: &Path,
    jobs: &Jobs,
    slot: &OwnedSemaphorePermit,
) -> Vec<String> {
    if !jobs.holds(slot) {
        return vec!["courses: orphan check skipped: not holding the import slot".to_string()];
    }
    let real_dir = |p: &Path| std::fs::symlink_metadata(p).is_ok_and(|m| m.is_dir());
    let names = |p: &Path| -> Vec<(String, PathBuf)> {
        let Ok(rd) = std::fs::read_dir(p) else {
            return Vec::new();
        };
        rd.flatten()
            .filter_map(|e| Some((e.file_name().into_string().ok()?, e.path())))
            .filter(|(_, p)| real_dir(p))
            .collect()
    };
    let root = crate::module::courses_dir(data_dir);
    let unix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let mut lines = Vec::new();
    for (id, id_dir) in names(&root) {
        if !crate::module::is_identifier(&id) {
            continue;
        }
        for (version, dir) in names(&id_dir) {
            if crate::module::parse_version(&version).is_none() {
                continue;
            }
            match store.has_version(&id, &version) {
                Ok(true) => continue,
                Ok(false) => {}
                Err(e) => {
                    lines.push(format!("courses: can't check {id} {version}: {e}"));
                    continue;
                }
            }
            let base = format!("{}{unix}-{id}-{version}", crate::module::ORPHAN_PREFIX);
            let to = (1..)
                .map(|n| {
                    if n == 1 {
                        base.clone()
                    } else {
                        format!("{base}-{n}")
                    }
                })
                .find(|n| std::fs::symlink_metadata(root.join(n)).is_err())
                .unwrap_or(base);
            // The same folder as `dir`, so the rename never copies.
            let outcome = match std::fs::rename(&dir, root.join(&to)) {
                Ok(()) => "moved",
                Err(_) => "not_moved",
            };
            let _ = store.append_log(&LogEntry {
                actor: None,
                action: "orphan_moved",
                course_id: Some(&id),
                source_id: None,
                outcome,
                data: json!({ "version": version, "to": to }),
            });
            lines.push(if outcome == "moved" {
                format!(
                    "courses: {id} {version} was on disk without its record (an install cut short, or a database restored from before it): moved to courses/{to}, not loaded; it can be imported again"
                )
            } else {
                format!(
                    "courses: {id} {version} was on disk without its record, and couldn't be moved to courses/{to}"
                )
            });
        }
    }
    lines
}

/// Start-up recovery (E37), before anything loads: each job that logged
/// `job_started` and no end gets a `job_interrupted` row, and orphan
/// version folders are moved aside ([`quarantine_orphans`]) while holding `jobs`'
/// import slot (refused while a job holds it). Returns a line for each
/// thing done.
pub fn recover(store: &CourseStore, data_dir: &Path, jobs: &Jobs) -> anyhow::Result<Vec<String>> {
    let slot = jobs
        .slot
        .clone()
        .try_acquire_owned()
        .map_err(|_| anyhow::anyhow!("an import job is running"))?;
    let mut lines = Vec::new();
    for job in store.unfinished_jobs()? {
        store
            .append_log(&LogEntry {
                actor: None,
                action: "job_interrupted",
                course_id: None,
                source_id: None,
                outcome: "interrupted",
                data: json!({ "job": job }),
            })
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        lines.push(format!(
            "courses: import job {job} was cut short by a restart; marked interrupted"
        ));
    }
    lines.extend(quarantine_orphans(store, data_dir, jobs, &slot));
    Ok(lines)
}
