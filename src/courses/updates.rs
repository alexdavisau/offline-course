//! The daily course update check, its optional Kuma push, and **Update**
//! / **Update all** (Plan 2e Task 6).
//!
//! **The check** ([`check_all`]) goes through every GitHub source that
//! isn't removed. It resolves the source's ref to a commit (one request);
//! a commit it has already seen is done. A new one is downloaded, read and
//! vetted as an import is ([`super::vet`]), on the import slot, which the
//! check **waits** for instead of being refused (E8). Whatever it finds is
//! installed as `ready`, never activated: a new version, and a course the
//! source never had, wait for **Update**; a removed course stays removed.
//! A version that fails vetting installs nothing and is listed, with its
//! diagnostics, until the source's next change. The first check runs
//! [`FIRST_CHECK_AFTER`] start-up, then one every `--update-check-hours`
//! ([`run_schedule`], its clock injected through [`Sleeper`]); **Check
//! now** runs one at most once a [`CHECK_NOW_EVERY`].
//!
//! **The Kuma push** ([`report`]) is optional (C5): only when the secret
//! [`PUSH_SECRET`] is set, which only `trainer secret set` can do (E11).
//! After a complete run it sends `GET <push url>?status=up&msg=<n sources,
//! m updates>`, or `status=down&msg=<k of n failed: owner/repo: reason>`
//! when any source failed; a missed run is Kuma's to notice (its
//! heartbeat). The message never holds a URL, a token or a path, and a
//! failed push is one log line without the URL, never a failed check.
//! With no push URL there is no push, one line at start-up
//! ([`NO_PUSH_LINE`]), nothing per check and nothing fails; the result
//! shows on the Updates screen and in `/healthz` either way.
//!
//! **Update** ([`apply`]) activates each chosen course's ready version
//! through [`swap::swap_held`], all under one hold of the library gate and
//! with one reload at the end. A course a live event uses is skipped,
//! naming the event, as is one whose closed event's final board can't be
//! kept first: an update never changes a course a live event uses.

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use hyper::header::{HeaderValue, ACCEPT, USER_AGENT};
use hyper::Method;
use serde::Serialize;
use serde_json::{json, Value};
use tokio::sync::OwnedMutexGuard;

use super::github::{self, SourceError};
use super::https::{self, Connector, TlsConnector};
use super::package;
use super::policy::Managed;
use super::secrets::{Secret, SecretStore};
use super::sources::{secret_name, Source};
use super::swap::{self, Change};
use super::vet::{self, JobState, Outcome};
use super::{Course, CourseState, CourseStore, LogEntry, Origin, Refusal, VersionState};
use crate::accounts::{unix_seconds, User};
use crate::module::parse_version;
use crate::server::{LogSink, PublicOrigin, Scheme, ServerState};
use crate::web::{AppState, LibrarySource};

/// The secret holding the Kuma push URL (C5). Set only at the command
/// line: no route can name it (source tokens are `source-<12 hex>`).
pub const PUSH_SECRET: &str = "update-check-push-url";
/// When the first check runs after start-up.
pub const FIRST_CHECK_AFTER: Duration = Duration::from_secs(10 * 60);
/// **Check now** runs at most this often (counted from the last check's
/// start, scheduled or not).
pub const CHECK_NOW_EVERY: Duration = Duration::from_secs(60);
/// How long a push may take.
pub const PUSH_TIMEOUT: Duration = Duration::from_secs(10);
/// The most of Kuma's answer read.
const MAX_PUSH_ANSWER: usize = 64 * 1024;
/// The longest push URL taken.
pub const MAX_PUSH_URL: usize = 2048;
/// The one line a server with no push URL writes, at start-up.
pub const NO_PUSH_LINE: &str = "course update check: no Kuma push configured";
/// What the Updates screen says above its list.
pub const LIVE_EVENT_NOTICE: &str = "An update never changes a course a live event is using: \
     Update skips it, naming the event, until the event closes.";
/// **Check now** within [`CHECK_NOW_EVERY`] of the last check.
pub const CHECK_TOO_SOON: &str =
    "The update check ran less than a minute ago; try again in a minute";

/// Why a source's part of a check failed. Each message is fixed or a
/// job's own fixed reason: never a URL, a header or a token.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// GitHub: its fixed message ([`SourceError::message`]).
    Fetch(SourceError),
    /// The source's import job stopped before its end (the sandbox stayed
    /// busy, it ran past its deadline): the job's reason.
    Interrupted(String),
    /// The server's own secret or course store failed (the detail is in
    /// the server log).
    Store,
}

impl Failure {
    pub fn message(&self) -> String {
        match self {
            Failure::Fetch(e) => e.message().to_string(),
            Failure::Interrupted(why) => why.clone(),
            Failure::Store => "the server's course or secret store failed".to_string(),
        }
    }
}

/// A version a check found that vetting refused: nothing of it was
/// installed. `course` and `version` are `None` when the repository's
/// archive couldn't be read as a package at all.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Refused {
    /// `owner/repo`.
    pub source: String,
    pub course: Option<String>,
    pub version: Option<String>,
    pub diagnostics: Vec<String>,
}

/// What one check found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckSummary {
    /// When it started, Unix seconds.
    pub at: i64,
    /// The sources checked (removed ones aren't).
    pub sources: usize,
    /// Sources whose commit hadn't changed: one request each.
    pub unchanged: usize,
    /// Versions installed as `ready`, as `id@version`.
    pub new_versions: Vec<String>,
    /// Versions found that vetting refused.
    pub refused: Vec<Refused>,
    /// Sources whose part failed, as `owner/repo`, and why.
    pub failed: Vec<(String, Failure)>,
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

impl CheckSummary {
    fn empty(at: i64) -> Self {
        CheckSummary {
            at,
            sources: 0,
            unchanged: 0,
            new_versions: Vec::new(),
            refused: Vec::new(),
            failed: Vec::new(),
        }
    }

    /// Whether every source's part completed.
    pub fn ok(&self) -> bool {
        self.failed.is_empty()
    }

    /// Kuma's `status`: `up` after a complete run, else `down`.
    pub fn kuma_status(&self) -> &'static str {
        if self.ok() {
            "up"
        } else {
            "down"
        }
    }

    /// Kuma's `msg`: `n sources, m updates` (and how many were refused),
    /// or `k of n failed: owner/repo: reason; …`.
    pub fn kuma_message(&self) -> String {
        if self.ok() {
            let mut m = format!(
                "{}, {}",
                plural(self.sources, "source", "sources"),
                plural(self.new_versions.len(), "update", "updates")
            );
            if !self.refused.is_empty() {
                m.push_str(&format!(", {} refused", self.refused.len()));
            }
            m
        } else {
            let why: Vec<String> = self
                .failed
                .iter()
                .map(|(s, f)| format!("{s}: {}", f.message()))
                .collect();
            format!(
                "{} of {} failed: {}",
                self.failed.len(),
                self.sources,
                why.join("; ")
            )
        }
    }

    pub fn to_json(&self) -> Value {
        json!({
            "at": self.at,
            "ok": self.ok(),
            "sources": self.sources,
            "unchanged": self.unchanged,
            "new_versions": self.new_versions,
            "refused": self.refused,
            "failed": self
                .failed
                .iter()
                .map(|(s, f)| json!({ "source": s, "reason": f.message() }))
                .collect::<Vec<_>>(),
        })
    }
}

/// Why **Check now** was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotNow {
    /// A check is running ([`vet::CHECK_RUNNING`], 409).
    Running,
    /// The last one started under [`CHECK_NOW_EVERY`] ago (429).
    TooSoon,
}

/// The checks' state, in memory (`ServerState.updates`): the last result,
/// when the last one started, the one-at-a-time hold, and how an `https:`
/// push reaches its host.
pub struct Updates {
    last: Mutex<Option<CheckSummary>>,
    started_at: Mutex<Option<i64>>,
    running: Arc<tokio::sync::Mutex<()>>,
    /// TCP then TLS for an `https:` push: [`TlsConnector::webpki`] in
    /// production; tests swap in one trusting a test-only CA (E12).
    tls: Mutex<Arc<dyn Connector>>,
}

impl Default for Updates {
    fn default() -> Self {
        Updates {
            last: Mutex::default(),
            started_at: Mutex::default(),
            running: Arc::default(),
            tls: Mutex::new(Arc::new(TlsConnector::webpki())),
        }
    }
}

impl std::fmt::Debug for Updates {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Updates")
    }
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// One check's hold: while it lives no other check starts.
pub struct CheckHold {
    _hold: OwnedMutexGuard<()>,
}

impl Updates {
    /// The last check's result, if one has run since start-up.
    pub fn last(&self) -> Option<CheckSummary> {
        lock(&self.last).clone()
    }

    /// Whether a check is running.
    pub fn running(&self) -> bool {
        self.running.try_lock().is_err()
    }

    /// `/healthz`'s `updates`: `{last_check, ok}`, both null before the
    /// first check. Nothing else: the route is public.
    pub fn health(&self) -> Value {
        match &*lock(&self.last) {
            Some(s) => json!({ "last_check": s.at, "ok": s.ok() }),
            None => json!({ "last_check": null, "ok": null }),
        }
    }

    /// The hold for **Check now** at `now` (Unix seconds), refused while a
    /// check runs or within [`CHECK_NOW_EVERY`] of the last one's start.
    pub fn try_begin(&self, now: i64) -> Result<CheckHold, NotNow> {
        let hold = self
            .running
            .clone()
            .try_lock_owned()
            .map_err(|_| NotNow::Running)?;
        let mut started = lock(&self.started_at);
        if started.is_some_and(|t| now - t < CHECK_NOW_EVERY.as_secs() as i64) {
            return Err(NotNow::TooSoon);
        }
        *started = Some(now);
        Ok(CheckHold { _hold: hold })
    }

    /// How an `https:` push connects from now on (tests).
    pub fn set_tls_connector(&self, c: Arc<dyn Connector>) {
        *lock(&self.tls) = c;
    }

    fn tls(&self) -> Arc<dyn Connector> {
        lock(&self.tls).clone()
    }

    /// The hold for the scheduler: it waits for a running check to end.
    pub async fn begin(&self, now: i64) -> CheckHold {
        let hold = self.running.clone().lock_owned().await;
        *lock(&self.started_at) = Some(now);
        CheckHold { _hold: hold }
    }
}

/// How the scheduler waits (its injected clock). Production:
/// [`TokioSleeper`].
pub trait Sleeper: Send + Sync {
    fn sleep(&self, d: Duration) -> Pin<Box<dyn Future<Output = ()> + Send>>;
}

/// Waits on tokio's timer.
pub struct TokioSleeper;

impl Sleeper for TokioSleeper {
    fn sleep(&self, d: Duration) -> Pin<Box<dyn Future<Output = ()> + Send>> {
        Box::pin(tokio::time::sleep(d))
    }
}

/// The scheduler: says once whether a push is configured, then checks
/// [`FIRST_CHECK_AFTER`] start-up and every `every` after each check
/// ends. Never returns: a check that panics is logged loudly
/// ([`CHECK_PANICKED`]) and the next one runs at the next interval.
pub async fn run_schedule(state: AppState, every: Duration, sleeper: Arc<dyn Sleeper>) {
    run_schedule_with(state, every, sleeper, Arc::new(scheduled_check)).await
}

fn scheduled_check(state: AppState) -> Pin<Box<dyn Future<Output = ()> + Send>> {
    Box::pin(async move {
        check_and_report(&state, None).await;
    })
}

/// The start of the line logged when a scheduled check panics.
pub const CHECK_PANICKED: &str = "course update check: PANICKED";

/// One scheduled check (a test seam: [`run_schedule`] passes the real one).
#[doc(hidden)]
pub type ScheduledCheck =
    Arc<dyn Fn(AppState) -> Pin<Box<dyn Future<Output = ()> + Send>> + Send + Sync>;

/// [`run_schedule`] with `check` as each check. Each runs in its own
/// task, so a panic in it ends that check only (its holds unwind with
/// it), never the schedule.
#[doc(hidden)]
pub async fn run_schedule_with(
    state: AppState,
    every: Duration,
    sleeper: Arc<dyn Sleeper>,
    check: ScheduledCheck,
) {
    let Some(server) = state.server.clone() else {
        return;
    };
    match push_secret(&server) {
        Some(_) => {}
        None => (server.log)(NO_PUSH_LINE.to_string()),
    }
    sleeper.sleep(FIRST_CHECK_AFTER).await;
    loop {
        // The panic hook has already printed the panic itself (stderr);
        // its message isn't repeated here, as it could hold anything.
        // Nothing aborts the check's task, so an error is a panic.
        if tokio::spawn(check(state.clone())).await.is_err() {
            let hours = every.as_secs() / 3600;
            (server.log)(format!(
                "{CHECK_PANICKED}; the scheduler carries on, and the next check runs in {hours} hour{}",
                if hours == 1 { "" } else { "s" }
            ));
        }
        sleeper.sleep(every).await;
    }
}

/// Starts [`run_schedule`] on tokio's timer (`serve`).
pub fn spawn(state: AppState, every: Duration) -> tokio::task::JoinHandle<()> {
    tokio::spawn(run_schedule(state, every, Arc::new(TokioSleeper)))
}

/// The push URL, read now (E39); `None` when it isn't set or can't be
/// read (that is logged, without the value).
fn push_secret(server: &ServerState) -> Option<Secret> {
    match SecretStore::open(&server.config.data_dir).and_then(|s| s.get(PUSH_SECRET)) {
        Ok(v) => v,
        Err(e) => {
            (server.log)(format!(
                "course update check: the secret store failed, so nothing is pushed: {e:#}"
            ));
            None
        }
    }
}

/// One check, as `by` (a user id; `None` is the scheduler): waits for any
/// running check to end, then [`run_held`].
pub async fn check_and_report(state: &AppState, by: Option<&str>) -> CheckSummary {
    let Some(server) = state.server.clone() else {
        return CheckSummary::empty(0);
    };
    let hold = server.updates.begin(unix_seconds(server.clock.now())).await;
    run_held(state.clone(), by.map(str::to_string), hold).await
}

/// One check under its `hold`: [`check_all`], then its result kept for
/// the Updates screen and `/healthz`, its `check_ended` row in `cm_log`,
/// and the push, if one is configured ([`report`]).
pub async fn run_held(state: AppState, by: Option<String>, hold: CheckHold) -> CheckSummary {
    let Some(server) = state.server.clone() else {
        return CheckSummary::empty(0);
    };
    let summary = check_all(&state, server.clock.now()).await;
    *lock(&server.updates.last) = Some(summary.clone());
    if let Some(store) = swap::course_store(&state) {
        let row = store.append_log(&LogEntry {
            actor: by.as_deref(),
            action: "check_ended",
            course_id: None,
            source_id: None,
            outcome: if summary.ok() { "ok" } else { "failed" },
            data: summary.to_json(),
        });
        if let Err(e) = row {
            (server.log)(format!(
                "course update check: its log row wasn't written: {e}"
            ));
        }
    }
    let push = push_secret(&server);
    let tls = server.updates.tls();
    report_with(&summary, push.as_ref(), &server.log, tls.as_ref()).await;
    drop(hold);
    summary
}

/// Checks every source that isn't removed, in the order they were added
/// (see the module docs), and returns what it found. `now` is when it
/// started. Takes no check hold: [`check_and_report`] does.
pub async fn check_all(state: &AppState, now: SystemTime) -> CheckSummary {
    let mut summary = CheckSummary::empty(unix_seconds(now));
    let (Some(server), Some(store)) = (state.server.clone(), swap::course_store(state)) else {
        return summary;
    };
    let sources = match store.sources() {
        Ok(s) => s,
        Err(e) => {
            (server.log)(format!(
                "course update check: the course store failed: {e:#}"
            ));
            summary.failed.push(("courses".to_string(), Failure::Store));
            return summary;
        }
    };
    summary.sources = sources.len();
    for s in &sources {
        check_source(state, &server, &store, s, &mut summary).await;
    }
    summary
}

/// What a source's last check found, for an unchanged commit to keep.
fn last_result(s: &Source) -> Value {
    s.last_result_json
        .as_deref()
        .and_then(|r| serde_json::from_str::<Value>(r).ok())
        .filter(Value::is_object)
        .unwrap_or_else(|| json!({}))
}

/// The versions source `s`'s last recorded check refused (still listed
/// on the Updates screen until the source changes again).
pub fn refused_of(s: &Source) -> Vec<Refused> {
    let result = last_result(s);
    let mut out = Vec::new();
    if let Some(problems) = result.get("problems").and_then(Value::as_array) {
        out.push(Refused {
            source: s.full_name(),
            course: None,
            version: None,
            diagnostics: strings(problems),
        });
    }
    for c in result
        .get("courses")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if c["outcome"] == "refused" {
            out.push(Refused {
                source: s.full_name(),
                course: c["id"].as_str().map(str::to_string),
                version: c["version"].as_str().map(str::to_string),
                diagnostics: c["diagnostics"]
                    .as_array()
                    .map(|d| strings(d))
                    .unwrap_or_default(),
            });
        }
    }
    out
}

fn strings(v: &[Value]) -> Vec<String> {
    v.iter()
        .filter_map(|d| d.as_str().map(str::to_string))
        .collect()
}

/// One source's part of a check, into `summary`; each outcome is recorded
/// on the source (`cm_sources.last_*`). A commit is recorded only once its
/// job has finished, so an interrupted one is tried again next time.
async fn check_source(
    state: &AppState,
    server: &ServerState,
    store: &CourseStore,
    s: &Source,
    summary: &mut CheckSummary,
) {
    let name = s.full_name();
    let record = |commit: Option<&str>, result: Value| {
        if let Err(r) = store.record_check(&s.id, commit, &result) {
            (server.log)(format!(
                "course update check: the check of {name} wasn't recorded: {r}"
            ));
        }
    };
    let fail = |summary: &mut CheckSummary, f: Failure| {
        let mut result = json!({ "ok": false, "error": f.message() });
        if let Failure::Fetch(SourceError::RateLimited { reset }) = &f {
            result["reset"] = json!(reset);
        }
        record(None, result);
        summary.failed.push((name.clone(), f));
    };
    let token = match SecretStore::open(&server.config.data_dir)
        .and_then(|st| st.get(&secret_name(&s.id)))
    {
        Ok(t) => t,
        Err(e) => {
            (server.log)(format!(
                "course update check: the secret store failed for {name}: {e:#}"
            ));
            return fail(summary, Failure::Store);
        }
    };
    let sha = match github::resolve(&server.github, s.repo_ref(), token.as_ref()).await {
        Ok(sha) => sha,
        Err(e) => return fail(summary, Failure::Fetch(e)),
    };
    if s.last_commit.as_deref() == Some(sha.as_str()) {
        summary.unchanged += 1;
        // What the last check found (a refused version) stays listed, on
        // the Updates screen and in Kuma's message (Task 6 review M2).
        summary.refused.extend(refused_of(s));
        let mut result = last_result(s);
        result["ok"] = json!(true);
        result["commit"] = json!(sha);
        result["unchanged"] = json!(true);
        if let Some(o) = result.as_object_mut() {
            o.remove("error");
        }
        return record(Some(&sha), result);
    }
    // Changed: the slot first (waiting, never refused, E8), so one
    // import's bytes are in memory at a time.
    let reservation = server.jobs.reserve_waiting().await;
    let zip = match github::zipball(&server.github, s.repo_ref(), &sha, token.as_ref()).await {
        Ok(z) => z,
        Err(e) => return fail(summary, Failure::Fetch(e)),
    };
    drop(token);
    let under = s.path.clone().unwrap_or_default();
    let read = tokio::task::spawn_blocking(move || package::read_under(&zip, &under)).await;
    let pkg = match read {
        Ok(Ok(p)) => p,
        Ok(Err(diags)) => {
            let diagnostics: Vec<String> = diags.iter().map(ToString::to_string).collect();
            summary.refused.push(Refused {
                source: name.clone(),
                course: None,
                version: None,
                diagnostics: diagnostics.clone(),
            });
            return record(
                Some(&sha),
                json!({ "ok": true, "commit": sha, "problems": diagnostics }),
            );
        }
        Err(e) => {
            (server.log)(format!(
                "course update check: reading {name}'s archive stopped: {e}"
            ));
            return fail(summary, Failure::Store);
        }
    };
    let origin = Origin::Source {
        source: s.id.clone(),
        commit: sha.clone(),
    };
    let job = match vet::run_scheduled(state, reservation, pkg, origin, s.added_by.clone()) {
        Ok(j) => j,
        Err(r) => {
            if let Refusal::Store(e) = &r {
                (server.log)(format!(
                    "course update check: the course store failed: {e:#}"
                ));
            }
            return fail(summary, Failure::Interrupted(r.to_string()));
        }
    };
    let Some(done) = server.jobs.wait(&job).await else {
        return fail(
            summary,
            Failure::Interrupted("the import job's report was lost".to_string()),
        );
    };
    if let JobState::Interrupted { reason } = done.state {
        return fail(summary, Failure::Interrupted(reason));
    }
    let mut courses = Vec::new();
    for c in &done.report.courses {
        match c.outcome {
            Outcome::Ready | Outcome::Installed => {
                summary.new_versions.push(format!("{}@{}", c.id, c.version))
            }
            Outcome::Refused => summary.refused.push(Refused {
                source: name.clone(),
                course: Some(c.id.clone()),
                version: Some(c.version.clone()),
                diagnostics: c.diagnostics.clone(),
            }),
            Outcome::Noop | Outcome::WaitingForEvent => {}
        }
        courses.push(json!({
            "id": c.id,
            "version": c.version,
            "outcome": c.outcome,
            "diagnostics": c.diagnostics,
        }));
    }
    record(
        Some(&sha),
        json!({ "ok": true, "commit": sha, "job": done.id, "courses": courses }),
    );
}

/// Pushes `summary` to Kuma when a push URL is set (C5): `true` when Kuma
/// took it. Not set: nothing, silently. A failed push is one log line
/// without the URL, and never changes the check's result.
pub async fn report(summary: &CheckSummary, push: Option<&Secret>, log: &LogSink) -> bool {
    report_with(summary, push, log, &TlsConnector::webpki()).await
}

/// [`report`], an `https:` push connecting through `tls`.
pub async fn report_with(
    summary: &CheckSummary,
    push: Option<&Secret>,
    log: &LogSink,
    tls: &dyn Connector,
) -> bool {
    let Some(url) = push else {
        return false;
    };
    match push_to(url, summary.kuma_status(), &summary.kuma_message(), tls).await {
        Ok(()) => true,
        Err(why) => {
            log(format!("course update check: the Kuma push failed: {why}"));
            false
        }
    }
}

/// Where a push goes: the URL's scheme, server and path (its own query,
/// such as Kuma's `?status=up&msg=OK&ping=`, dropped).
struct PushTarget {
    origin: PublicOrigin,
    path: String,
}

/// `url` as a push target, or why it can't be one; the reason never
/// repeats any of it.
fn push_target(url: &str) -> Result<PushTarget, &'static str> {
    if url.is_empty() || url.len() > MAX_PUSH_URL || !url.bytes().all(|b| b.is_ascii_graphic()) {
        return Err("a push URL is one line of visible ASCII, with no spaces");
    }
    let base = &url[..url.find(['?', '#']).unwrap_or(url.len())];
    let (scheme, rest) = base
        .split_once("://")
        .ok_or("a push URL starts with http:// or https://")?;
    if !scheme.eq_ignore_ascii_case("http") && !scheme.eq_ignore_ascii_case("https") {
        return Err("a push URL starts with http:// or https://");
    }
    let slash = rest
        .find('/')
        .ok_or("a push URL has a path, as Kuma's /api/push/<token> does")?;
    let (authority, path) = rest.split_at(slash);
    if authority.contains('@') {
        return Err("a push URL can't hold a user name or password");
    }
    let origin: PublicOrigin = format!("{scheme}://{authority}")
        .parse()
        .map_err(|_| "the push URL's host isn't a host name or address with a port")?;
    if origin.scheme == Scheme::Https && origin.port.is_some() {
        return Err("an https push URL must use port 443");
    }
    Ok(PushTarget {
        origin,
        path: path.to_string(),
    })
}

/// Whether `url` can be the push URL (`trainer secret set` asks before
/// storing it); the reason never repeats any of it.
pub fn check_push_url(url: &str) -> Result<(), &'static str> {
    push_target(url).map(|_| ())
}

/// `s` percent-encoded for a query value, by hand (no crate): every byte
/// but the unreserved ones (`A-Z a-z 0-9 - . _ ~`).
pub fn encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// One push: plain HTTP through the existing client (Kuma on Josie is
/// `http://…:3001`), HTTPS through the C3 client on port 443, each within
/// [`PUSH_TIMEOUT`]. Kuma answers `{"ok": true}`; anything else fails.
async fn push_to(url: &Secret, status: &str, msg: &str, tls: &dyn Connector) -> Result<(), String> {
    let target = push_target(url.expose()).map_err(str::to_string)?;
    let path = format!(
        "{}?status={}&msg={}&ping=",
        target.path,
        encode(status),
        encode(msg)
    );
    let answer = match target.origin.scheme {
        Scheme::Http => {
            let full = format!("{}{path}", target.origin.origin());
            crate::sync::http::Client::new()
                .with_timeout(PUSH_TIMEOUT)
                .with_max_response(MAX_PUSH_ANSWER)
                .request(Method::GET, &full, None, None)
                .await
                .map_err(|e| match e {
                    crate::sync::http::HttpError::Unreachable(_) => "no answer".to_string(),
                    _ => "its answer couldn't be read".to_string(),
                })?
        }
        Scheme::Https => {
            let host = target.origin.host.clone();
            let headers = vec![
                (
                    USER_AGENT,
                    HeaderValue::from_static(concat!("trainer/", env!("CARGO_PKG_VERSION"))),
                ),
                (ACCEPT, HeaderValue::from_static("application/json")),
            ];
            let work = https::get(tls, &host, &path, headers, MAX_PUSH_ANSWER, PUSH_TIMEOUT);
            let res = tokio::time::timeout(PUSH_TIMEOUT, work)
                .await
                .map_err(|_| "no answer".to_string())?
                .map_err(|e| match e {
                    https::FetchError::TooLarge => "its answer couldn't be read".to_string(),
                    _ => "no answer".to_string(),
                })?;
            let body = if res.body.is_empty() {
                Value::Null
            } else {
                serde_json::from_slice(&res.body)
                    .map_err(|_| "its answer couldn't be read".to_string())?
            };
            (res.status, body)
        }
    };
    let (status, body) = answer;
    if !status.is_success() {
        return Err(format!("Kuma answered HTTP {}", status.as_u16()));
    }
    if body.get("ok") != Some(&Value::Bool(true)) {
        return Err("Kuma didn't take it".to_string());
    }
    Ok(())
}

// ---------------------------------------------------------------- Update

/// One course's update as the screen showed it: the version **Update**
/// is to apply.
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wanted {
    pub course: String,
    pub version: String,
}

/// Which courses **Update** applies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Which {
    /// These courses at these versions, in this order (Update, and Update
    /// all from its confirm sheet). Refused whole ([`UPDATE_CHANGED`])
    /// when any named version is no longer the course's ready one.
    Courses(Vec<Wanted>),
    /// Every imported course with a ready update that this person may
    /// manage, at whatever version is ready now (the API's `{all: true}`).
    All,
}

/// Why **Update** applied nothing: a course's ready version isn't the one
/// the screen showed (a check found a newer one, or it was rolled back).
pub const UPDATE_CHANGED: &str =
    "An update changed since this page was loaded, so nothing was applied. Reload Updates and check the versions again";

/// A course updated.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Applied {
    pub course: String,
    pub from: Option<String>,
    pub to: String,
}

/// A course not updated, and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Skipped {
    pub id: String,
    pub reason: String,
}

/// A draft event that now follows an updated course.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DraftFollowing {
    pub event: String,
    pub title: String,
    pub course: String,
}

/// What **Update** did.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ApplyReport {
    pub applied: Vec<Applied>,
    pub skipped: Vec<Skipped>,
    pub drafts_following: Vec<DraftFollowing>,
}

/// Why a course has no update to apply.
pub fn no_update(id: &str) -> String {
    format!("No update is ready for {id}")
}

/// `c`'s highest `ready` version above the active one (any `ready` one
/// for a course the check found that was never active).
pub fn ready_version(store: &CourseStore, c: &Course) -> anyhow::Result<Option<String>> {
    let active = c.active_version.as_deref().and_then(parse_version);
    Ok(store
        .versions(&c.id)?
        .into_iter()
        .find(|v| {
            v.state == VersionState::Ready
                && parse_version(&v.version).is_some_and(|p| Some(p) > active)
        })
        .map(|v| v.version))
}

/// [`apply_blocking`] on a blocking thread.
pub async fn apply(state: &AppState, which: Which, by: &User) -> Result<ApplyReport, Refusal> {
    let (state, by) = (state.clone(), by.clone());
    tokio::task::spawn_blocking(move || apply_blocking(&state, &which, &by))
        .await
        .map_err(|e| Refusal::Store(anyhow::anyhow!("the update stopped: {e}")))?
}

/// **Update** and **Update all**, as `by`: under one hold of the library
/// gate, each course's ready version (for named courses, the version
/// named, or nothing at all: [`UPDATE_CHANGED`]) is activated through
/// [`swap::swap_held`] (one `activate`, with its `cm_log` row, per
/// course), then the library reloads once. A course a live event uses,
/// or whose closed event's final board can't be kept, is skipped with the
/// swap's reason; so is a bundled, removed or unknown one, one with no
/// ready update, and (for named courses) one this person may not manage.
/// Blocking: call it off the async workers ([`apply`]).
pub fn apply_blocking(state: &AppState, which: &Which, by: &User) -> Result<ApplyReport, Refusal> {
    let server = state
        .server
        .as_deref()
        .ok_or_else(|| Refusal::Conflict("course changes are on the server only".into()))?;
    let Some(LibrarySource::Server {
        modules_dir,
        courses: store,
        ..
    }) = state.modules.source()
    else {
        return Err(Refusal::Conflict(
            "this server's library can't take imported courses".into(),
        ));
    };
    let bundled = crate::module::bundled_ids(modules_dir);
    let may = |c: &Course| {
        server.course_policy.can_manage(
            by,
            Managed::Imported {
                imported_by: c.imported_by.as_deref(),
            },
        )
    };
    let gate = server
        .library_gate
        .write()
        .unwrap_or_else(|e| e.into_inner());
    // Each course, and the version it was asked for (`None`: whatever is
    // ready).
    let ids: Vec<(String, Option<String>)> = match which {
        Which::Courses(wanted) => {
            let mut seen = std::collections::HashSet::new();
            let wanted: Vec<&Wanted> = wanted.iter().filter(|w| seen.insert(&w.course)).collect();
            // All or nothing, before any swap: a version the screen didn't
            // show is never applied.
            for w in &wanted {
                if let Some(c) = store.course(&w.course).map_err(Refusal::Store)? {
                    let ready = ready_version(store, &c).map_err(Refusal::Store)?;
                    if ready.is_some_and(|r| r != w.version) {
                        return Err(Refusal::Conflict(UPDATE_CHANGED.into()));
                    }
                }
            }
            wanted
                .into_iter()
                .map(|w| (w.course.clone(), Some(w.version.clone())))
                .collect()
        }
        Which::All => {
            let mut ids = Vec::new();
            for c in store.courses().map_err(Refusal::Store)? {
                if c.state == CourseState::Active
                    && !bundled.contains(&c.id)
                    && may(&c)
                    && ready_version(store, &c).map_err(Refusal::Store)?.is_some()
                {
                    ids.push((c.id, None));
                }
            }
            ids
        }
    };
    let mut out = ApplyReport::default();
    let mut reload = false;
    for (id, asked) in ids {
        let skip = |out: &mut ApplyReport, reason: String| {
            out.skipped.push(Skipped {
                id: id.clone(),
                reason,
            })
        };
        if bundled.contains(&id) {
            skip(
                &mut out,
                format!("{id} ships with the server, so only a new server image changes it"),
            );
            continue;
        }
        let Some(c) = store.course(&id).map_err(Refusal::Store)? else {
            skip(&mut out, format!("No course {id}"));
            continue;
        };
        if c.state == CourseState::Removed {
            skip(
                &mut out,
                format!("{id} has been removed; import it again to restore it"),
            );
            continue;
        }
        if !may(&c) {
            skip(
                &mut out,
                format!("You can manage only the courses you imported, and {id} isn't one of them"),
            );
            continue;
        }
        let Some(version) = ready_version(store, &c).map_err(Refusal::Store)? else {
            skip(&mut out, no_update(&id));
            continue;
        };
        // Checked above, under the same gate hold.
        debug_assert!(asked.as_ref().is_none_or(|a| *a == version));
        let change = Change::Activate {
            course: id.clone(),
            version: version.clone(),
        };
        match swap::swap_held(state, &gate, &change, Some(&by.id)) {
            Ok(r) => {
                reload |= r.from != r.to;
                out.drafts_following
                    .extend(r.drafts_following.into_iter().map(|e| DraftFollowing {
                        event: e.id,
                        title: e.title,
                        course: id.clone(),
                    }));
                out.applied.push(Applied {
                    course: id.clone(),
                    from: r.from,
                    to: version,
                });
            }
            Err(Refusal::Store(e)) => {
                (server.log)(format!("courses: the course store failed: {e:#}"));
                skip(&mut out, "the course store failed".to_string());
            }
            Err(r) => skip(&mut out, r.to_string()),
        }
    }
    // One reload for them all, still under the gate.
    if reload {
        state.modules.reload();
    }
    drop(gate);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_keeps_only_unreserved() {
        assert_eq!(encode("2 sources, 1 update"), "2%20sources%2C%201%20update");
        assert_eq!(encode("a/b: c&d=e?"), "a%2Fb%3A%20c%26d%3De%3F");
        assert_eq!(encode("A-z.0_9~"), "A-z.0_9~");
        assert_eq!(encode("é"), "%C3%A9");
    }

    #[test]
    fn push_targets() {
        let t =
            push_target("http://192.168.1.12:3001/api/push/abc?status=up&msg=OK&ping=").unwrap();
        assert_eq!(t.origin.origin(), "http://192.168.1.12:3001");
        assert_eq!(t.path, "/api/push/abc");
        let t = push_target("HTTPS://Kuma.Example.org/api/push/x").unwrap();
        assert_eq!(t.origin.host, "kuma.example.org");
        assert_eq!(t.origin.port, None);
        assert!(push_target("https://kuma.example.org:443/api/push/x").is_ok());
        for bad in [
            "",
            "ftp://host/x",
            "host/x",
            "http://host",
            "http://host:99999/x",
            "http://user:pw@host/x",
            "http://ho st/x",
            "https://host:8443/x",
            "http://host/x\n",
        ] {
            let e = push_target(bad).err().unwrap_or_else(|| panic!("{bad:?}"));
            assert!(!e.contains("host/x"), "{e}");
        }
    }

    #[test]
    fn kuma_messages() {
        let mut s = CheckSummary::empty(1);
        s.sources = 2;
        s.new_versions = vec!["a@1.0.0".into()];
        assert_eq!(
            (s.kuma_status(), s.kuma_message().as_str()),
            ("up", "2 sources, 1 update")
        );
        s.sources = 1;
        s.new_versions.clear();
        assert_eq!(s.kuma_message(), "1 source, 0 updates");
        s.sources = 3;
        s.failed = vec![
            ("o/a".into(), Failure::Fetch(SourceError::Unreachable)),
            ("o/b".into(), Failure::Store),
        ];
        assert_eq!(s.kuma_status(), "down");
        assert_eq!(
            s.kuma_message(),
            "2 of 3 failed: o/a: GitHub unreachable; o/b: the server's course or secret store failed"
        );
    }
}
