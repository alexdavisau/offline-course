//! The local app's sync client (design §3.11).
//!
//! A profile is paired with one server account. Each sync pushes, then
//! pulls:
//!
//! - **Events** whose `seq` is past `pushed_seq` and whose learner is in
//!   the profile's identity set go up in batches. The cursor moves only
//!   after a 2xx, so a crash mid-push means a harmless re-push. Pulled
//!   events are stored with `INSERT OR IGNORE`, except any that name
//!   another profile on this computer: an unpaired profile is never joined
//!   to a paired one from the server's side.
//! - **Working files** whose text differs from what last went up go up
//!   with the server `seq` they were based on, so the server's conflict
//!   rule can keep both versions. A file deleted here since it last synced
//!   (a dismissed `.conflict` copy, or one a Reset removed) goes up as a
//!   tombstone. Pulled files are written into the working copy unless the
//!   local file changed since; a `.conflict` copy from the server is
//!   written beside its file, and tombstones delete. Files of a module or
//!   lesson not installed here wait, and apply when it arrives
//!   ([`SyncClient::modules_changed`]).
//! - **Preferences**: the later save wins; a tie goes to the server.
//!
//! A 413 (or a 422 for one file) halves the batch until the culprit stands
//! alone and is skipped with its reason: no request is retried in a loop.
//! A pull takes at most [`MAX_PAGES`] pages, and stops at a server whose
//! cursors don't move forward. A clock refusal stops the sync with a
//! message for the learner. Database and file work runs on blocking
//! threads. The device token is never logged.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use hyper::{Method, StatusCode};
use serde::Serialize;
use serde_json::{json, Value};
use tokio::sync::{Mutex, Notify};

use super::bundle::{self, Bundle, MAX_WIRE_BYTES};
use super::http::{server_origin, Auth, Client, HttpError};
use super::local::{FileKey, FileMark, SyncState, SyncStore};
use super::{
    FilePush, PairRequest, PairResponse, PairedUser, PrefsPush, PullResponse, PushResponse,
    Rejected, MAX_PULL, MAX_PUSH_EVENTS, MAX_PUSH_FILES,
};
use crate::accounts::files::{
    conflict_name, PutOutcome, WorkFile, BAD_CLOCK, CONFLICT_SUFFIX, MAX_EDIT_AGE_SECS,
    MAX_FILE_BYTES,
};
use crate::accounts::token::digest;
use crate::check::files::safe_join;
use crate::diag::Diagnostic;
use crate::module::{downloads_dir, is_identifier, parse_version, Lesson, Module};
use crate::progress::{Event, EventKind, EventPage, Learner, ProgressStore};
use crate::web::SharedModules;
use crate::work_store::{may_store, stored_names};
use crate::workspace::Workspace;

const PAIR: &str = "/api/sync/pair";
const PUSH: &str = "/api/sync/push";
const PULL: &str = "/api/sync/pull";
const UNPAIR: &str = "/api/sync/unpair";
const MODULES: &str = "/api/sync/modules";

/// How long the loop waits after a local change before syncing, so a burst
/// of saves goes up together.
pub const DEBOUNCE: Duration = Duration::from_secs(2);
/// How often a paired profile syncs when nothing else prompts it.
pub const EVERY: Duration = Duration::from_secs(60);
/// The waits between tries while the server can't be reached (or a pull
/// had to stop early).
pub const BACKOFF: [Duration; 4] = [
    Duration::from_secs(5),
    Duration::from_secs(30),
    Duration::from_secs(120),
    Duration::from_secs(300),
];
/// How long one module download may take: a bundle is up to 20 MB, far
/// more than a sync answer, so it has its own deadline.
pub const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(120);
/// What the learner reads when a download runs past [`DOWNLOAD_TIMEOUT`].
pub const DOWNLOAD_TOO_SLOW: &str =
    "The download took too long. Check the connection to the server, then try again.";
/// The most pull pages one sync reads; the rest follows after a backoff.
pub const MAX_PAGES: usize = 100;
/// The most file text one push carries; the server takes 16 MB.
const MAX_PUSH_FILE_BYTES: usize = 8 * 1024 * 1024;

/// What the learner reads when the server refuses this computer's clock.
pub const CLOCK_MESSAGE: &str = "The server says this computer's clock looks wrong, so sync has \
     stopped. Set the date and time correctly, then choose Sync now.";
/// What the learner reads for a pairing stored with an `http://` address
/// that [`server_origin`] now refuses: its token is never sent again.
pub const PAIR_AGAIN: &str = "This pairing uses plain http://, which sync no longer uses. Unpair, then pair again with the server's https:// address and a new key.";
/// What the learner reads when the server no longer knows the device.
pub const REPAIR_MESSAGE: &str =
    "The server no longer accepts this computer. Unpair it, then pair it again.";

/// A module the paired server offers (`GET /api/sync/modules`).
#[derive(Debug, Clone, PartialEq, Serialize, serde::Deserialize)]
pub struct RemoteModule {
    pub id: String,
    pub version: String,
    pub title: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub requires: Vec<String>,
    /// The bundle's content in bytes.
    #[serde(default)]
    pub size: u64,
    #[serde(default)]
    pub glyph: Option<String>,
    #[serde(default)]
    pub accent: Option<String>,
}

/// Why a download didn't install.
#[derive(Debug)]
pub enum DownloadError {
    /// Pairing, the network or the server.
    Sync(SyncError),
    /// Not offered here: already installed, or shadowed by the modules folder.
    NotOffered(String),
    /// The bundle failed its checks and was not installed.
    Invalid(Vec<Diagnostic>),
}

impl std::fmt::Display for DownloadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DownloadError::Sync(e) => write!(f, "{e}"),
            DownloadError::NotOffered(m) => f.write_str(m),
            DownloadError::Invalid(d) => write!(
                f,
                "The module from the server has {} problem(s), so it wasn't installed",
                d.len()
            ),
        }
    }
}

impl From<SyncError> for DownloadError {
    fn from(e: SyncError) -> Self {
        DownloadError::Sync(e)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct PairInfo {
    pub server_url: String,
    pub user: PairedUser,
}

/// What one sync did.
#[derive(Debug, Clone, Default, Serialize)]
pub struct SyncReport {
    /// Events the server stored that it didn't have.
    pub pushed_events: usize,
    /// Events stored here that weren't.
    pub pulled_events: usize,
    /// Files (and deletions) the server stored.
    pub pushed_files: usize,
    pub pulled_files: usize,
    /// Files the server kept both versions of.
    pub conflicts: usize,
    /// Events the server refused, with its reasons.
    pub rejected: Vec<Rejected>,
    /// Pulled events not stored because they name another profile here.
    pub refused_pulled: usize,
    /// What couldn't sync, and why, for the person.
    pub skipped: Vec<String>,
}

impl SyncReport {
    /// Something the learner should hear about, though the sync finished.
    pub fn problem(&self) -> Option<String> {
        let mut parts = self.skipped.clone();
        if let Some(r) = self.rejected.first() {
            parts.push(format!(
                "the server refused {} event(s): {}",
                self.rejected.len(),
                r.reason
            ));
        }
        if self.refused_pulled > 0 {
            parts.push(format!(
                "{} event(s) from the server named another profile on this computer and were \
                 not kept",
                self.refused_pulled
            ));
        }
        (!parts.is_empty()).then(|| parts.join("; "))
    }
}

#[derive(Debug)]
pub enum SyncError {
    NotPaired,
    AlreadyPaired,
    /// The server address won't do (a plain `http://` one off this
    /// computer included).
    BadUrl(String),
    /// The server didn't answer.
    Offline(String),
    /// The server refused this computer's clock.
    Clock,
    /// The server's answer was over the response cap even one item at a time.
    TooLarge,
    /// The pull stopped early: too many pages, or cursors that didn't move
    /// forward. Tried again after a backoff.
    Stalled(String),
    /// Unpairing stopped this sync.
    Cancelled,
    /// The server said no; the message is for the person.
    Refused(StatusCode, String),
    Local(anyhow::Error),
}

impl std::fmt::Display for SyncError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SyncError::NotPaired => f.write_str("This profile isn't paired with a server"),
            SyncError::AlreadyPaired => {
                f.write_str("This profile is already paired. Unpair it first.")
            }
            SyncError::BadUrl(m) | SyncError::Stalled(m) => f.write_str(m),
            SyncError::Offline(m) => write!(f, "Can't reach the server ({m})"),
            SyncError::Clock => f.write_str(CLOCK_MESSAGE),
            SyncError::TooLarge => f.write_str("The server's answer was too large to read"),
            SyncError::Cancelled => f.write_str("Sync stopped: the profile was unpaired"),
            SyncError::Refused(_, m) => f.write_str(m),
            SyncError::Local(e) => write!(f, "Sync failed on this computer: {e:#}"),
        }
    }
}

impl std::error::Error for SyncError {}

impl SyncError {
    /// The server couldn't be reached.
    pub fn is_offline(&self) -> bool {
        matches!(self, SyncError::Offline(_))
    }

    /// Wait out [`BACKOFF`] before the next try.
    pub fn backs_off(&self) -> bool {
        matches!(self, SyncError::Offline(_) | SyncError::Stalled(_))
    }
}

impl From<anyhow::Error> for SyncError {
    fn from(e: anyhow::Error) -> Self {
        SyncError::Local(e)
    }
}

impl From<HttpError> for SyncError {
    fn from(e: HttpError) -> Self {
        match e {
            HttpError::BadUrl(m) => SyncError::BadUrl(m),
            HttpError::Unreachable(m) => SyncError::Offline(m),
            HttpError::TooLarge => SyncError::TooLarge,
            e @ (HttpError::BadResponse(_) | HttpError::Redirect) => {
                SyncError::Refused(StatusCode::BAD_GATEWAY, e.to_string())
            }
        }
    }
}

/// Whether a stored pairing's address is one sync still uses (an older
/// `http://` LAN pairing isn't).
fn usable_url(server_url: &str) -> bool {
    server_origin(server_url).is_ok()
}

/// The refusal for a stored pairing [`usable_url`] refuses.
fn pair_again() -> SyncError {
    SyncError::Refused(StatusCode::UPGRADE_REQUIRED, PAIR_AGAIN.to_string())
}

/// The server's `{"error": …}` text, or its status.
fn server_message(status: StatusCode, v: &Value) -> String {
    match v.get("error").and_then(Value::as_str) {
        Some(m) if !m.is_empty() => m.to_string(),
        _ => format!("The server answered {status}"),
    }
}

/// A refusal from a device route.
fn refusal(status: StatusCode, v: &Value) -> SyncError {
    let message = server_message(status, v);
    if status == StatusCode::BAD_REQUEST && message == BAD_CLOCK {
        return SyncError::Clock;
    }
    if status == StatusCode::UNAUTHORIZED {
        return SyncError::Refused(status, REPAIR_MESSAGE.to_string());
    }
    SyncError::Refused(status, message)
}

fn parse<T: serde::de::DeserializeOwned>(v: Value) -> Result<T, SyncError> {
    serde_json::from_value(v).map_err(|e| {
        SyncError::Refused(
            StatusCode::BAD_GATEWAY,
            format!("The server's answer can't be read: {e}"),
        )
    })
}

fn now() -> i64 {
    crate::accounts::unix_seconds(std::time::SystemTime::now())
}

/// A lesson file as it starts, if the lesson has one.
fn starter(l: &Lesson, name: &str) -> Option<String> {
    fs::read_to_string(safe_join(&l.dir, name).ok()?).ok()
}

fn remove_if_present(path: &std::path::Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        r => r,
    }
}

/// A file's `edited_at`: its modification time, kept inside the window
/// the server accepts. The server still judges the clock: `now` is this
/// computer's.
fn edited_at(meta: &fs::Metadata, now: i64) -> i64 {
    let mtime = meta
        .modified()
        .map(crate::accounts::unix_seconds)
        .unwrap_or(now);
    mtime.clamp(now - MAX_EDIT_AGE_SECS + 24 * 60 * 60, now)
}

/// A working file (or a deletion) waiting to go up.
struct Pending {
    key: FileKey,
    push: FilePush,
    /// The content's SHA-256; `None` for a deletion.
    sha: Option<String>,
}

/// What pulling one file did.
enum Applied {
    Written,
    /// The local file changed since it last synced: left alone, so its
    /// next push meets the server's conflict rule.
    KeptLocal,
    /// Another revision of the lesson: not this app's to keep.
    Skipped,
    /// Its module or lesson isn't installed here: kept to apply later.
    Waiting,
}

/// What applying one pull page did.
#[derive(Default)]
struct PageOutcome {
    new_events: usize,
    refused_events: usize,
    written: usize,
    kept: usize,
    skipped: Vec<String>,
}

/// The stores and folders the client reads and writes, shared with its
/// blocking tasks.
struct Inner {
    store: Arc<ProgressStore>,
    sync: SyncStore,
    workspace: Arc<Workspace>,
    modules: Arc<SharedModules>,
    device_id: String,
    data_dir: std::path::PathBuf,
}

/// Ends one [`SyncClient::unpair`] in the count however it returns.
struct Unpairing<'a>(&'a SyncClient);

impl Drop for Unpairing<'_> {
    fn drop(&mut self) {
        self.0.unpairing.fetch_sub(1, Ordering::SeqCst);
        self.0.unpaired.notify_waiters();
    }
}

pub struct SyncClient {
    http: Client,
    inner: Arc<Inner>,
    /// One sync (or pairing) at a time.
    running: Mutex<()>,
    /// A local change or a new pairing: sync soon.
    kick: Notify,
    /// Bumped by unpair; a sync that sees it change stops.
    generation: AtomicU64,
    cancel: Notify,
    /// Unpairings under way, counted before `generation` is bumped and
    /// dropped once the pairing is forgotten; `unpaired` wakes
    /// [`SyncClient::settled`] when it falls.
    unpairing: AtomicU64,
    unpaired: Notify,
    /// Each paired profile's server module list, from its last good sync.
    remote: std::sync::Mutex<HashMap<String, Vec<RemoteModule>>>,
    /// [`DOWNLOAD_TIMEOUT`], or shorter in tests.
    download_timeout: Duration,
}

impl SyncClient {
    /// The client for the local app keeping its data in `progress.db` at
    /// `db` (the same file `store` uses).
    pub fn open(
        db: &std::path::Path,
        store: Arc<ProgressStore>,
        workspace: Arc<Workspace>,
        modules: Arc<SharedModules>,
        device_id: &str,
    ) -> anyhow::Result<Self> {
        Ok(SyncClient {
            http: Client::new(),
            inner: Arc::new(Inner {
                store,
                sync: SyncStore::open(db)?,
                workspace,
                modules,
                device_id: device_id.to_string(),
                data_dir: db
                    .parent()
                    .map(std::path::Path::to_path_buf)
                    .unwrap_or_default(),
            }),
            running: Mutex::new(()),
            kick: Notify::new(),
            generation: AtomicU64::new(0),
            cancel: Notify::new(),
            unpairing: AtomicU64::new(0),
            unpaired: Notify::new(),
            remote: std::sync::Mutex::new(HashMap::new()),
            download_timeout: DOWNLOAD_TIMEOUT,
        })
    }

    /// The same client with another download deadline (tests).
    pub fn with_download_timeout(mut self, timeout: Duration) -> Self {
        self.download_timeout = timeout;
        self
    }

    /// The same client with another HTTP client (tests: a smaller response cap).
    pub fn with_http(mut self, http: Client) -> Self {
        self.http = http;
        self
    }

    /// The bookkeeping tables: pairings, cursors, file marks, preferences.
    pub fn sync_store(&self) -> &SyncStore {
        &self.inner.sync
    }

    /// Asks the loop for a sync shortly (after [`DEBOUNCE`]).
    pub fn nudge(&self) {
        self.kick.notify_one();
    }

    /// Runs `f` on a blocking thread.
    async fn blocking<T: Send + 'static>(
        &self,
        f: impl FnOnce(&Inner) -> anyhow::Result<T> + Send + 'static,
    ) -> Result<T, SyncError> {
        let inner = self.inner.clone();
        tokio::task::spawn_blocking(move || f(&inner))
            .await
            .map_err(|e| SyncError::Local(e.into()))?
            .map_err(SyncError::Local)
    }

    /// Pairs `learner` with the account a pairing key belongs to: sends
    /// `Authorization: Pairing <key>`, keeps the device token, and records
    /// one `learner_linked` event joining the profile to the account.
    pub async fn pair(
        &self,
        server_url: &str,
        key: &str,
        learner: &Learner,
        device_name: &str,
    ) -> Result<PairInfo, SyncError> {
        let origin = server_origin(server_url)?;
        let base = origin.origin();
        let _one = self.running.lock().await;
        let id = learner.id.clone();
        if self.blocking(move |i| i.sync.state(&id)).await?.is_some() {
            return Err(SyncError::AlreadyPaired);
        }
        let body = serde_json::to_value(PairRequest {
            device_id: self.inner.device_id.clone(),
            device_name: device_name.to_string(),
            local_learner_id: learner.id.clone(),
        })
        .map_err(anyhow::Error::from)?;
        let auth = Auth::Pairing(key.trim().to_string());
        let (status, v) = self
            .http
            .request(
                Method::POST,
                &format!("{base}{PAIR}"),
                Some(&auth),
                Some(&body),
            )
            .await?;
        if !status.is_success() {
            // A wrong key is the server's own words, not "pair again".
            return Err(SyncError::Refused(status, server_message(status, &v)));
        }
        let paired: PairResponse = parse(v)?;
        let (id, account) = (learner.id.clone(), paired.user.id.clone());
        if let Some(other) = self
            .blocking(move |i| i.account_used_by_other(&id, &account))
            .await?
        {
            // Two profiles on one account would share progress: give the
            // server its new device back.
            let _ = self
                .call(&base, &paired.device_token, Method::POST, UNPAIR, None)
                .await;
            return Err(SyncError::Refused(
                StatusCode::CONFLICT,
                format!(
                    "That account is, or was, paired with the profile {other} on this computer. \
                     Each account belongs to one profile here: sign in to the server as this \
                     person instead."
                ),
            ));
        }
        let (id, url, user) = (learner.id.clone(), base.clone(), paired.user.clone());
        let token = paired.device_token.clone();
        let added = self
            .blocking(move |i| i.sync.add(&id, &url, &user.id, &user.display_name, &token))
            .await?;
        if !added {
            // Paired meanwhile: give the server its new device back.
            let _ = self
                .call(&base, &paired.device_token, Method::POST, UNPAIR, None)
                .await;
            return Err(SyncError::AlreadyPaired);
        }
        let link = Event {
            event_id: uuid::Uuid::new_v4().to_string(),
            learner_id: learner.id.clone(),
            device_id: self.inner.device_id.clone(),
            module_id: String::new(),
            module_version: String::new(),
            lesson_id: String::new(),
            kind: EventKind::LearnerLinked,
            detail: json!({"local_id": learner.id, "server_id": paired.user.id}),
            at: now(),
        };
        self.blocking(move |i| i.store.append(&link)).await?;
        self.nudge();
        Ok(PairInfo {
            server_url: base,
            user: paired.user,
        })
    }

    /// Unpairs the profile: stops any sync in flight, revokes the device
    /// on the server when it answers, then forgets the pairing here.
    /// Events, files and preferences stay. `Ok(true)` when the server heard.
    /// A pairing stored with a refused `http://` address is forgotten here
    /// without contacting the server (`Ok(false)`): its token is never sent.
    pub async fn unpair(&self, local: &str) -> Result<bool, SyncError> {
        // Counted before the bump: a sync that sees the bump and stops then
        // finds this unpairing in `settled`, even if it reaches the lock
        // first (multi-threaded: the bump and the lock below are not one step).
        self.unpairing.fetch_add(1, Ordering::SeqCst);
        let _done = Unpairing(self);
        self.generation.fetch_add(1, Ordering::SeqCst);
        self.cancel.notify_waiters();
        let _one = self.running.lock().await;
        let st = self.state(local).await?;
        let told = if !usable_url(&st.server_url) {
            false
        } else {
            match self
                .call(&st.server_url, &st.device_token, Method::POST, UNPAIR, None)
                .await
            {
                // 401: the server had already forgotten the device.
                Ok((status, _)) => status.is_success() || status == StatusCode::UNAUTHORIZED,
                Err(_) => false,
            }
        };
        let id = local.to_string();
        self.blocking(move |i| i.sync.remove(&id)).await?;
        self.remote_cache().remove(local);
        Ok(told)
    }

    /// Resolves once unpair has bumped the generation past `start`.
    async fn cancelled(&self, start: u64) {
        loop {
            let notified = self.cancel.notified();
            tokio::pin!(notified);
            notified.as_mut().enable();
            if self.generation.load(Ordering::SeqCst) != start {
                return;
            }
            notified.await;
        }
    }

    /// Pushes, then pulls, for one paired profile, and records how it went
    /// for the status route. Unpairing stops it at once.
    pub async fn sync_once(&self, local: &str) -> Result<SyncReport, SyncError> {
        let start = self.generation.load(Ordering::SeqCst);
        let _one = self.running.lock().await;
        let mut report = SyncReport::default();
        let outcome = tokio::select! {
            r = self.round(local, &mut report) => r,
            _ = self.cancelled(start) => Err(SyncError::Cancelled),
        };
        let id = local.to_string();
        match &outcome {
            Ok(()) => {
                let problem = report.problem();
                self.blocking(move |i| {
                    i.sync.set_ok(&id, now())?;
                    if let Some(p) = problem {
                        i.sync.set_error(&id, &p, false)?;
                    }
                    Ok(())
                })
                .await?;
            }
            Err(SyncError::NotPaired | SyncError::Cancelled) => {}
            Err(e) => {
                let (message, offline) = (e.to_string(), e.is_offline());
                self.blocking(move |i| i.sync.set_error(&id, &message, offline))
                    .await?;
            }
        }
        outcome.map(|()| report)
    }

    async fn round(&self, local: &str, report: &mut SyncReport) -> Result<(), SyncError> {
        // An old `http://` pairing: nothing is sent, the person re-pairs.
        if !usable_url(&self.state(local).await?.server_url) {
            return Err(pair_again());
        }
        self.push(local, report).await?;
        if self.pull(local, report).await? > 0 {
            // A file changed here while the server's version came down:
            // push it against its old base, so the server keeps both.
            self.push(local, report).await?;
            self.pull(local, report).await?;
        }
        self.refresh_remote(local).await;
        Ok(())
    }

    fn remote_cache(&self) -> std::sync::MutexGuard<'_, HashMap<String, Vec<RemoteModule>>> {
        // The map is replaced whole per profile; a poisoned lock still holds a valid one.
        self.remote.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Reads the server's module list into the cache. A server that
    /// can't list its modules (an older one) leaves the cache as it was:
    /// the list is an extra, never a reason for a sync to fail.
    async fn refresh_remote(&self, local: &str) {
        let Ok(st) = self.state(local).await else {
            return;
        };
        let got = self
            .call(&st.server_url, &st.device_token, Method::GET, MODULES, None)
            .await;
        if let Ok((status, v)) = got {
            if status.is_success() {
                if let Ok(mut list) = serde_json::from_value::<Vec<RemoteModule>>(v) {
                    // Only names a download could install: never a path.
                    list.retain(|r| is_identifier(&r.id) && parse_version(&r.version).is_some());
                    self.remote_cache().insert(local.to_string(), list);
                }
            }
        }
    }

    /// The paired server's modules this computer could download for the
    /// profile, as of its last good sync: not from this computer's modules
    /// folder (which always wins), and newer than any version downloaded.
    pub fn offered(&self, local: &str) -> Vec<RemoteModule> {
        let list = self.remote_cache().get(local).cloned().unwrap_or_default();
        list.into_iter()
            .filter(|r| self.inner.not_offered(&r.id, &r.version).is_none())
            .collect()
    }

    /// Downloads one module version from the profile's server, installs
    /// it into `{data}/modules/<id>@<version>/` ([`bundle::install`]: the
    /// bundle is checked statically and nothing in it runs), reloads the
    /// library and applies working files that were waiting for it.
    /// Returns the installed folder.
    pub async fn download(
        &self,
        local: &str,
        id: &str,
        version: &str,
    ) -> Result<std::path::PathBuf, DownloadError> {
        if !is_identifier(id) || parse_version(version).is_none() {
            return Err(DownloadError::NotOffered(format!(
                "{id:?} {version:?} isn't a module id and MAJOR.MINOR.PATCH version"
            )));
        }
        if let Some(why) = self.inner.not_offered(id, version) {
            return Err(DownloadError::NotOffered(why));
        }
        let st = self.state(local).await?;
        if !usable_url(&st.server_url) {
            return Err(pair_again().into());
        }
        // Only what the server listed at the last good sync.
        if !self
            .offered(local)
            .iter()
            .any(|r| r.id == id && r.version == version)
        {
            return Err(DownloadError::NotOffered(format!(
                "The server doesn't offer {id} {version}. Choose Sync now, then try again."
            )));
        }
        let path = format!("{MODULES}/{id}/{version}");
        // A bundle is bigger than any sync answer: up to 20 MB of content.
        let http = self
            .http
            .clone()
            .with_max_response(MAX_WIRE_BYTES)
            // The deadline below fires first, with the download's message.
            .with_timeout(self.download_timeout + Duration::from_secs(1));
        let auth = Auth::Bearer(st.device_token.clone());
        let url = format!("{}{path}", st.server_url);
        let fetch = http.request(Method::GET, &url, Some(&auth), None);
        let (status, v) = tokio::time::timeout(self.download_timeout, fetch)
            .await
            .map_err(|_| SyncError::Stalled(DOWNLOAD_TOO_SLOW.to_string()))?
            .map_err(SyncError::from)?;
        if !status.is_success() {
            return Err(refusal(status, &v).into());
        }
        let b: Bundle = serde_json::from_value(v).map_err(|e| {
            DownloadError::Invalid(vec![Diagnostic {
                file: format!("{id}@{version}").into(),
                line: None,
                message: format!("the server's bundle can't be read: {e}"),
            }])
        })?;
        if b.id != id || b.version != version {
            return Err(DownloadError::Invalid(vec![Diagnostic {
                file: format!("{id}@{version}").into(),
                line: None,
                message: format!(
                    "asked for {id}@{version}, the server sent {}@{}",
                    b.id, b.version
                ),
            }]));
        }
        // Where it came from, for the trust prompt before its code runs.
        let origin = server_origin(&st.server_url)
            .map(|o| o.origin())
            .unwrap_or_else(|_| st.server_url.clone());
        let installed = tokio::task::spawn_blocking({
            let inner = self.inner.clone();
            move || -> Result<std::path::PathBuf, DownloadError> {
                let path = bundle::install(&inner.data_dir, &b).map_err(DownloadError::Invalid)?;
                // Recorded before the reload makes the module usable; a
                // failure leaves it "unknown", which still asks.
                let recorded = inner
                    .sync
                    .set_module_source(&b.id, &b.version, &origin, now());
                inner.modules.reload();
                recorded.map_err(|e| DownloadError::Sync(SyncError::Local(e)))?;
                Ok(path)
            }
        })
        .await
        .map_err(|e| SyncError::Local(e.into()))??;
        self.modules_changed().await?;
        Ok(installed)
    }

    /// Waits for any sync, pairing or unpairing in progress to finish.
    pub async fn settled(&self) {
        loop {
            let unpaired = self.unpaired.notified();
            tokio::pin!(unpaired);
            unpaired.as_mut().enable();
            if self.unpairing.load(Ordering::SeqCst) == 0 {
                break;
            }
            unpaired.await;
        }
        drop(self.running.lock().await);
    }

    /// Applies files that were waiting for their module or lesson, for
    /// every paired profile. The module download (Task 10) calls this once
    /// a module is installed; every sync also does it first.
    pub async fn modules_changed(&self) -> Result<(), SyncError> {
        let _one = self.running.lock().await;
        self.blocking(|i| {
            for st in i.sync.paired()? {
                i.apply_waiting(&st.local_learner_id)?;
            }
            Ok(())
        })
        .await
    }

    /// The `/api/sync-client/status` answer for a profile.
    pub async fn status(&self, local: &str) -> Result<Value, SyncError> {
        let local = local.to_string();
        self.blocking(move |i| i.status(&local)).await
    }

    /// Runs forever: every paired profile syncs at start, every
    /// [`EVERY`], [`DEBOUNCE`] after a [`nudge`](Self::nudge), and with
    /// [`BACKOFF`] while its server can't be reached. Profiles sync one
    /// after another, so on a computer with several paired profiles an
    /// unreachable server delays the others by up to the request timeout.
    pub async fn run_loop(self: Arc<Self>) {
        let mut next: HashMap<String, Instant> = HashMap::new();
        let mut misses: HashMap<String, usize> = HashMap::new();
        loop {
            let paired = match self.blocking(|i| i.sync.paired()).await {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("sync: cannot read the pairings: {e}");
                    vec![]
                }
            };
            for st in &paired {
                let id = &st.local_learner_id;
                if next.get(id).is_some_and(|t| *t > Instant::now()) {
                    continue;
                }
                let wait = match self.sync_once(id).await {
                    Err(e) if e.backs_off() => {
                        let n = misses.entry(id.clone()).or_insert(0);
                        let wait = BACKOFF[(*n).min(BACKOFF.len() - 1)];
                        *n += 1;
                        wait
                    }
                    _ => {
                        misses.remove(id);
                        EVERY
                    }
                };
                next.insert(id.clone(), Instant::now() + wait);
            }
            next.retain(|id, _| paired.iter().any(|s| &s.local_learner_id == id));
            let until = next
                .values()
                .min()
                .copied()
                .unwrap_or_else(|| Instant::now() + EVERY);
            tokio::select! {
                _ = self.kick.notified() => {
                    tokio::time::sleep(DEBOUNCE).await;
                    // Due now, unless waiting out a backoff.
                    next.retain(|id, _| misses.contains_key(id));
                }
                _ = tokio::time::sleep_until(until.into()) => {}
            }
        }
    }

    async fn call(
        &self,
        server_url: &str,
        token: &str,
        method: Method,
        path: &str,
        body: Option<&Value>,
    ) -> Result<(StatusCode, Value), SyncError> {
        let auth = Auth::Bearer(token.to_string());
        Ok(self
            .http
            .request(method, &format!("{server_url}{path}"), Some(&auth), body)
            .await?)
    }

    async fn state(&self, local: &str) -> Result<SyncState, SyncError> {
        let id = local.to_string();
        self.blocking(move |i| i.sync.state(&id))
            .await?
            .ok_or(SyncError::NotPaired)
    }

    async fn push(&self, local: &str, report: &mut SyncReport) -> Result<(), SyncError> {
        self.push_events(local, report).await?;
        self.push_files(local, report).await?;
        self.push_prefs(local, report).await
    }

    /// Events of the identity set past `pushed_seq`, in batches. A 413
    /// halves what was sent; one event alone that is still too large stops
    /// the sync. Events refused for the clock are held back (the cursor
    /// stops before the first) and stop the sync with [`CLOCK_MESSAGE`].
    async fn push_events(&self, local: &str, report: &mut SyncReport) -> Result<(), SyncError> {
        let st = self.state(local).await?;
        let mut after = st.pushed_seq;
        let mut batch = MAX_PUSH_EVENTS;
        loop {
            let id = local.to_string();
            let page: EventPage = self
                .blocking(move |i| i.events_to_push(&id, after, batch))
                .await?;
            let Some(last) = page.last_seq else {
                return Ok(());
            };
            if page.events.is_empty() {
                // Only kinds this binary doesn't know, or another profile's
                // events: nothing to send.
                after = last;
                self.set_pushed_seq(local, after).await?;
                continue;
            }
            let body = json!({"events": page.events});
            let (status, v) = self
                .call(
                    &st.server_url,
                    &st.device_token,
                    Method::POST,
                    PUSH,
                    Some(&body),
                )
                .await?;
            if status == StatusCode::PAYLOAD_TOO_LARGE && page.read > 1 {
                batch = (page.read / 2).max(1);
                continue;
            }
            if !status.is_success() {
                return Err(refusal(status, &v));
            }
            let resp: PushResponse = parse(v)?;
            report.pushed_events += resp.accepted;
            let held = resp
                .rejected
                .iter()
                .filter(|r| r.reason == BAD_CLOCK)
                .filter_map(|r| page.events.iter().position(|e| e.event_id == r.event_id))
                .min();
            report
                .rejected
                .extend(resp.rejected.into_iter().filter(|r| r.reason != BAD_CLOCK));
            if let Some(i) = held {
                let upto = if i == 0 { after } else { page.seqs[i - 1] };
                self.set_pushed_seq(local, upto).await?;
                return Err(SyncError::Clock);
            }
            after = last;
            self.set_pushed_seq(local, after).await?;
            if page.read < batch {
                return Ok(());
            }
        }
    }

    async fn set_pushed_seq(&self, local: &str, seq: i64) -> Result<(), SyncError> {
        let id = local.to_string();
        self.blocking(move |i| i.sync.set_pushed_seq(&id, seq))
            .await
    }

    /// Changed working files and deletions, in batches of at most 200
    /// files and 8 MB. A 413 or 422 splits the batch in two; a file that is
    /// refused alone is skipped with the server's reason.
    async fn push_files(&self, local: &str, report: &mut SyncReport) -> Result<(), SyncError> {
        let st = self.state(local).await?;
        let id = local.to_string();
        let (pending, skipped) = self
            .blocking(move |i| {
                let mut skipped = Vec::new();
                let pending = i.pending_files(&id, &mut skipped)?;
                Ok((pending, skipped))
            })
            .await?;
        report.skipped.extend(skipped);
        let mut queue: Vec<Vec<Pending>> = Vec::new();
        let mut chunk: Vec<Pending> = Vec::new();
        let mut bytes = 0;
        for p in pending {
            let size = p.push.content.len();
            if !chunk.is_empty()
                && (chunk.len() == MAX_PUSH_FILES || bytes + size > MAX_PUSH_FILE_BYTES)
            {
                queue.push(std::mem::take(&mut chunk));
                bytes = 0;
            }
            bytes += size;
            chunk.push(p);
        }
        if !chunk.is_empty() {
            queue.push(chunk);
        }
        while let Some(mut chunk) = queue.pop() {
            let files: Vec<&FilePush> = chunk.iter().map(|p| &p.push).collect();
            let (status, v) = self
                .call(
                    &st.server_url,
                    &st.device_token,
                    Method::POST,
                    PUSH,
                    Some(&json!({ "files": files })),
                )
                .await?;
            let refused_alone = matches!(
                status,
                StatusCode::PAYLOAD_TOO_LARGE | StatusCode::UNPROCESSABLE_ENTITY
            );
            if refused_alone && chunk.len() > 1 {
                let back = chunk.split_off(chunk.len() / 2);
                queue.push(chunk);
                queue.push(back);
                continue;
            }
            if refused_alone {
                let p = &chunk[0];
                report.skipped.push(format!(
                    "{} in {}/{}: {}",
                    p.key.name,
                    p.key.module_id,
                    p.key.lesson_key,
                    server_message(status, &v)
                ));
                continue;
            }
            if !status.is_success() {
                return Err(refusal(status, &v));
            }
            let resp: PushResponse = parse(v)?;
            let mut marks = Vec::with_capacity(chunk.len());
            for (p, outcome) in chunk.into_iter().zip(resp.files) {
                let mark = match (&p.sha, outcome) {
                    // A deletion applied: the tombstone's seq.
                    (None, PutOutcome::Deleted { seq }) => {
                        report.pushed_files += 1;
                        FileMark {
                            base_seq: Some(seq),
                            pushed_sha256: None,
                        }
                    }
                    // The server kept a newer version: it comes back down
                    // with the next pull.
                    (None, _) => FileMark {
                        base_seq: p.push.base_seq,
                        pushed_sha256: None,
                    },
                    (Some(sha), PutOutcome::Conflict { .. }) => {
                        // The pull brings the winner and the `.conflict`
                        // copy; until then the base stays, and what was
                        // sent is safe.
                        report.conflicts += 1;
                        FileMark {
                            base_seq: p.push.base_seq,
                            pushed_sha256: Some(sha.clone()),
                        }
                    }
                    (Some(sha), outcome) => {
                        if matches!(outcome, PutOutcome::Stored { .. }) {
                            report.pushed_files += 1;
                        }
                        FileMark {
                            base_seq: Some(outcome.seq()),
                            pushed_sha256: Some(sha.clone()),
                        }
                    }
                };
                marks.push((p.key, mark));
            }
            self.blocking(move |i| {
                for (key, mark) in &marks {
                    i.sync.set_file_mark(key, mark)?;
                }
                Ok(())
            })
            .await?;
        }
        Ok(())
    }

    /// The profile's preferences, when saved here since they last went up.
    async fn push_prefs(&self, local: &str, report: &mut SyncReport) -> Result<(), SyncError> {
        let st = self.state(local).await?;
        let id = local.to_string();
        // The stored JSON, keys this app doesn't know included: the server
        // keeps them for the apps that do.
        let Some((prefs, updated_at, pushed)) =
            self.blocking(move |i| i.sync.prefs_json(&id)).await?
        else {
            return Ok(());
        };
        if pushed == Some(updated_at) {
            return Ok(());
        }
        let body = json!({"prefs": {"json": prefs, "updated_at": updated_at}});
        let (status, v) = self
            .call(
                &st.server_url,
                &st.device_token,
                Method::POST,
                PUSH,
                Some(&body),
            )
            .await?;
        if status == StatusCode::UNPROCESSABLE_ENTITY {
            report
                .skipped
                .push(format!("preferences: {}", server_message(status, &v)));
        } else if !status.is_success() {
            return Err(refusal(status, &v));
        }
        // Stored, older than the server's (the pull brings those) or refused
        // with its reason: either way not sent again until the next save.
        let id = local.to_string();
        self.blocking(move |i| i.sync.prefs_pushed(&id, updated_at))
            .await
    }

    /// Pulls pages past the cursors, at most [`MAX_PAGES`] of them. Returns
    /// how many files were left alone because they changed here. A page
    /// over the response cap is asked for again smaller, down to one item;
    /// cursors that go backwards, or a "more" that doesn't move them, stop
    /// the pull ([`SyncError::Stalled`]).
    async fn pull(&self, local: &str, report: &mut SyncReport) -> Result<usize, SyncError> {
        let id = local.to_string();
        let waiting = self.blocking(move |i| i.apply_waiting(&id)).await?;
        report.pulled_files += waiting.written;
        report.skipped.extend(waiting.skipped);
        let mut limit = MAX_PULL;
        let mut kept = 0;
        let mut pages = 0;
        loop {
            let st = self.state(local).await?;
            if pages == MAX_PAGES {
                return Err(SyncError::Stalled(format!(
                    "The server had more than {MAX_PAGES} pages for one sync; the rest follows \
                     shortly"
                )));
            }
            pages += 1;
            let path = format!(
                "{PULL}?events_after={}&files_after={}&limit={limit}",
                st.events_after, st.files_after
            );
            let (status, v) = match self
                .call(&st.server_url, &st.device_token, Method::GET, &path, None)
                .await
            {
                Err(SyncError::TooLarge) if limit > 1 => {
                    limit = (limit / 4).max(1);
                    continue;
                }
                r => r?,
            };
            if !status.is_success() {
                return Err(refusal(status, &v));
            }
            let page: PullResponse = parse(v)?;
            let backwards = page.events_next < st.events_after || page.files_next < st.files_after;
            let stuck = page.more
                && page.events_next == st.events_after
                && page.files_next == st.files_after;
            if backwards || stuck {
                return Err(SyncError::Stalled(
                    "The server's sync answers aren't moving forward, so sync has paused"
                        .to_string(),
                ));
            }
            let more = page.more;
            let id = local.to_string();
            let outcome = self.blocking(move |i| i.apply_page(&id, page)).await?;
            report.pulled_events += outcome.new_events;
            report.refused_pulled += outcome.refused_events;
            report.pulled_files += outcome.written;
            report.skipped.extend(outcome.skipped);
            kept += outcome.kept;
            if !more {
                return Ok(kept);
            }
        }
    }
}

impl Inner {
    /// Why the server's `id` `version` isn't offered for download here:
    /// the module comes from this computer's modules folder, or that
    /// version (or a newer one) is already downloaded.
    fn not_offered(&self, id: &str, version: &str) -> Option<String> {
        let downloads = downloads_dir(&self.data_dir);
        let set = self.modules.snapshot();
        for m in set.modules.iter().filter(|m| m.id == id) {
            if !m.root.starts_with(&downloads) {
                return Some(format!(
                    "{} comes from this computer's modules folder, which always wins over a download",
                    m.title
                ));
            }
            if let (Some(have), Some(want)) = (parse_version(&m.version), parse_version(version)) {
                if have >= want {
                    return Some(format!(
                        "{} {} is already on this computer",
                        m.title, m.version
                    ));
                }
            }
        }
        None
    }

    fn status(&self, local: &str) -> anyhow::Result<Value> {
        let Some(st) = self.sync.state(local)? else {
            return Ok(json!({
                "state": "unpaired", "server_url": null, "user": null,
                "last_ok_at": null, "queued": 0, "error": null,
            }));
        };
        let ids = self.store.identity_set(local)?;
        let queued = self
            .store
            .count_after(&ids, &self.device_id, st.pushed_seq)?;
        let (state, error) = match (&st.last_error, st.offline) {
            _ if !usable_url(&st.server_url) => ("repair", Some(PAIR_AGAIN.to_string())),
            (Some(_), true) => ("offline", st.last_error.clone()),
            (Some(_), false) => ("error", st.last_error.clone()),
            (None, _) => ("online", None),
        };
        Ok(json!({
            "state": state,
            "server_url": st.server_url,
            "user": st.server_user_name,
            "last_ok_at": st.last_ok_at,
            "queued": queued,
            "error": error,
        }))
    }

    /// Stores one pull page: its events (but none naming another profile
    /// on this computer), its files, its preferences, then the cursors.
    fn apply_page(&self, local: &str, page: PullResponse) -> anyhow::Result<PageOutcome> {
        let mut out = PageOutcome::default();
        let others = self.other_profiles(local)?;
        // An event is refused when anything it names already reaches another
        // profile here, following links: a direct name, or an account that
        // profile is or was paired with. Accepted links never touch another
        // profile's set, so checking against what is stored is enough.
        let mut reach: HashMap<String, bool> = HashMap::new();
        let mut reaches_other = |id: &str| -> anyhow::Result<bool> {
            if let Some(r) = reach.get(id) {
                return Ok(*r);
            }
            let r = self
                .store
                .identity_set(id)?
                .iter()
                .any(|x| others.contains_key(x));
            reach.insert(id.to_string(), r);
            Ok(r)
        };
        let mut refused = Vec::new();
        let mut events = Vec::new();
        for e in page.events {
            let mut names = vec![e.learner_id.clone()];
            if e.kind == EventKind::LearnerLinked {
                names.extend(link_sides(&e).into_iter().map(str::to_string));
            }
            let mut foreign = false;
            for n in &names {
                foreign |= reaches_other(n)?;
            }
            if foreign {
                refused.push(e);
            } else {
                events.push(e);
            }
        }
        out.refused_events = refused.len();
        out.new_events = self
            .store
            .append_all(&events)?
            .into_iter()
            .filter(|n| *n)
            .count();
        for f in &page.files {
            self.apply_one(local, f, &mut out)?;
        }
        if let Some(PrefsPush { json, updated_at }) = &page.prefs {
            // Merged here, so keys the server didn't send (it took this app
            // for an older one) stay; invalid ones are left out.
            self.sync.take_server_prefs(local, json, *updated_at)?;
        }
        self.sync
            .set_cursors(local, page.events_next, page.files_next)?;
        Ok(out)
    }

    /// The other profiles on this computer, by id.
    fn other_profiles(&self, local: &str) -> anyhow::Result<HashMap<String, String>> {
        Ok(self
            .store
            .learners()?
            .into_iter()
            .filter(|l| l.id != local)
            .map(|l| (l.id, l.name))
            .collect())
    }

    /// Ids whose events belong to another profile here: those profiles,
    /// and the accounts each is or was paired with.
    fn foreign_ids(&self, local: &str) -> anyhow::Result<HashSet<String>> {
        let mut out = HashSet::new();
        for (id, _) in self.other_profiles(local)? {
            out.extend(self.store.linked_ids(&id)?);
            out.insert(id);
        }
        out.remove(local);
        Ok(out)
    }

    /// The other profile here that `account` is, or ever was, linked to.
    fn account_used_by_other(&self, local: &str, account: &str) -> anyhow::Result<Option<String>> {
        let others = self.other_profiles(local)?;
        if let Some(st) = self
            .sync
            .paired()?
            .into_iter()
            .find(|st| st.local_learner_id != local && st.server_user_id == account)
        {
            return Ok(others.get(&st.local_learner_id).cloned());
        }
        Ok(self
            .store
            .identity_set(account)?
            .iter()
            .find_map(|id| others.get(id).cloned()))
    }

    /// Events of the profile's identity set past `after`, without any that
    /// belong to another profile here (a backstop: those never leave).
    fn events_to_push(&self, local: &str, after: i64, batch: usize) -> anyhow::Result<EventPage> {
        let ids = self.store.identity_set(local)?;
        let foreign = self.foreign_ids(local)?;
        let mut page = self.store.events_after(&ids, after, batch)?;
        let (events, seqs): (Vec<Event>, Vec<i64>) = std::mem::take(&mut page.events)
            .into_iter()
            .zip(std::mem::take(&mut page.seqs))
            .filter(|(e, _)| {
                !foreign.contains(&e.learner_id)
                    && (e.kind != EventKind::LearnerLinked
                        || !link_sides(e).into_iter().any(|id| foreign.contains(id)))
            })
            .unzip();
        page.events = events;
        page.seqs = seqs;
        Ok(page)
    }

    /// One pulled file into `out`. A file this computer can't write is
    /// skipped with its reason; it doesn't stop the sync.
    fn apply_one(&self, local: &str, f: &WorkFile, out: &mut PageOutcome) -> anyhow::Result<()> {
        match self.apply_file(local, f) {
            Ok(Applied::Written) => out.written += 1,
            Ok(Applied::KeptLocal) => out.kept += 1,
            Ok(Applied::Skipped) => {}
            Ok(Applied::Waiting) => self.sync.add_pending(local, f)?,
            Err(e) => out.skipped.push(format!(
                "{} in {}/{} from the server couldn't be written here: {e:#}",
                f.name, f.module_id, f.lesson_key
            )),
        }
        Ok(())
    }

    /// Applies the files that were waiting for their module or lesson and
    /// now have it; the rest keep waiting.
    fn apply_waiting(&self, local: &str) -> anyhow::Result<PageOutcome> {
        let mut out = PageOutcome::default();
        for f in self.sync.pending(local)? {
            let mut one = PageOutcome::default();
            match self.apply_file(local, &f) {
                Ok(Applied::Waiting) => continue,
                Ok(Applied::Written) => one.written += 1,
                Ok(Applied::KeptLocal) => one.kept += 1,
                Ok(Applied::Skipped) => {}
                Err(e) => one.skipped.push(format!(
                    "{} in {}/{} couldn't be written here: {e:#}",
                    f.name, f.module_id, f.lesson_key
                )),
            }
            self.sync.remove_pending(local, &f)?;
            out.written += one.written;
            out.kept += one.kept;
            out.skipped.extend(one.skipped);
        }
        Ok(out)
    }

    /// The profile's working files whose text differs from what last went
    /// up, and files deleted here since they last synced. A file never
    /// synced that still holds its starter text stays.
    fn pending_files(
        &self,
        local: &str,
        skipped: &mut Vec<String>,
    ) -> anyhow::Result<Vec<Pending>> {
        let set = self.modules.snapshot();
        let now = now();
        let mut out = Vec::new();
        for m in &set.modules {
            for l in m.lessons() {
                match self.workspace.dir(local, m, l) {
                    Ok(d) if d.is_dir() => {}
                    _ => continue,
                }
                for own in stored_names(l) {
                    for name in [own.to_string(), conflict_name(own)] {
                        if let Some(p) = self.pending_file(local, m, l, &name, now, skipped)? {
                            out.push(p);
                        }
                    }
                }
            }
        }
        Ok(out)
    }

    fn pending_file(
        &self,
        local: &str,
        m: &Module,
        l: &Lesson,
        name: &str,
        now: i64,
        skipped: &mut Vec<String>,
    ) -> anyhow::Result<Option<Pending>> {
        let place = format!("{name} in {}/{}", m.id, l.key);
        let Ok(path) = self.workspace.synced_path(local, m, l, name) else {
            skipped.push(format!("{place} can't be read safely, so it can't sync"));
            return Ok(None);
        };
        let key = FileKey {
            local_learner_id: local.to_string(),
            module_id: m.id.clone(),
            lesson_key: l.key.clone(),
            revision: i64::from(l.revision),
            name: name.to_string(),
        };
        let found = match fs::read(&path).and_then(|b| Ok((b, fs::metadata(&path)?))) {
            Ok(r) => Some(r),
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            Err(e) => {
                skipped.push(format!("{place} can't be read: {e}"));
                return Ok(None);
            }
        };
        let mark = self.sync.file_mark(&key)?;
        let Some((bytes, meta)) = found else {
            // Gone since it last synced: the deletion goes up.
            let Some(mark) = mark.filter(|m| m.pushed_sha256.is_some()) else {
                return Ok(None);
            };
            let push = FilePush {
                module_id: key.module_id.clone(),
                lesson_key: key.lesson_key.clone(),
                revision: key.revision,
                name: key.name.clone(),
                content: String::new(),
                edited_at: now,
                base_seq: mark.base_seq,
                deleted: true,
            };
            return Ok(Some(Pending {
                key,
                push,
                sha: None,
            }));
        };
        // A `.conflict` copy only ever goes up as a deletion.
        if name.ends_with(CONFLICT_SUFFIX) {
            return Ok(None);
        }
        let Ok(content) = String::from_utf8(bytes) else {
            skipped.push(format!("{place} isn't text, so it can't sync"));
            return Ok(None);
        };
        if content.len() > MAX_FILE_BYTES {
            skipped.push(format!(
                "{place} is over {} KB, so it can't sync",
                MAX_FILE_BYTES / 1024
            ));
            return Ok(None);
        }
        let sha = digest(&content);
        if mark.as_ref().and_then(|m| m.pushed_sha256.as_deref()) == Some(sha.as_str()) {
            return Ok(None);
        }
        if mark.is_none() && starter(l, name).as_deref() == Some(content.as_str()) {
            return Ok(None);
        }
        let push = FilePush {
            module_id: key.module_id.clone(),
            lesson_key: key.lesson_key.clone(),
            revision: key.revision,
            name: key.name.clone(),
            edited_at: edited_at(&meta, now),
            base_seq: mark.and_then(|m| m.base_seq),
            content,
            deleted: false,
        };
        Ok(Some(Pending {
            key,
            push,
            sha: Some(sha),
        }))
    }

    /// Writes one pulled file into the profile's working copy, through the
    /// checked join. Another revision of an installed lesson is skipped; a
    /// file of a module or lesson not installed waits.
    fn apply_file(&self, local: &str, f: &WorkFile) -> anyhow::Result<Applied> {
        let set = self.modules.snapshot();
        let Some(m) = set.modules.iter().find(|m| m.id == f.module_id) else {
            return Ok(Applied::Waiting);
        };
        let Some(l) = m.lesson(&f.lesson_key) else {
            return Ok(Applied::Waiting);
        };
        if i64::from(l.revision) != f.revision || !may_store(l, &f.name) {
            return Ok(Applied::Skipped);
        }
        if !f.deleted {
            // The starters first, so the lesson's other files are there too.
            self.workspace.ensure(local, m, l)?;
        }
        let path = self
            .workspace
            .synced_path(local, m, l, &f.name)
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        let key = FileKey {
            local_learner_id: local.to_string(),
            module_id: m.id.clone(),
            lesson_key: l.key.clone(),
            revision: f.revision,
            name: f.name.clone(),
        };
        if f.name.ends_with(CONFLICT_SUFFIX) {
            // Kept as the server has it; the mark lets a local dismissal
            // go up as a deletion.
            let pushed_sha256 = if f.deleted {
                remove_if_present(&path)?;
                None
            } else {
                fs::write(&path, &f.content)?;
                Some(digest(&f.content))
            };
            self.sync.set_file_mark(
                &key,
                &FileMark {
                    base_seq: Some(f.seq),
                    pushed_sha256,
                },
            )?;
            return Ok(Applied::Written);
        }
        let mark = self.sync.file_mark(&key)?;
        let here = match fs::read_to_string(&path) {
            Ok(c) => Some(c),
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            Err(e) => return Err(e.into()),
        };
        let clean = match &here {
            None => true,
            Some(c) => {
                (!f.deleted && *c == f.content)
                    || mark.as_ref().and_then(|m| m.pushed_sha256.as_deref())
                        == Some(digest(c).as_str())
                    || (mark.is_none() && starter(l, &f.name).as_deref() == Some(c.as_str()))
            }
        };
        if !clean {
            return Ok(Applied::KeptLocal);
        }
        let pushed_sha256 = if f.deleted {
            remove_if_present(&path)?;
            None
        } else {
            if here.as_deref() != Some(f.content.as_str()) {
                fs::write(&path, &f.content)?;
            }
            Some(digest(&f.content))
        };
        self.sync.set_file_mark(
            &key,
            &FileMark {
                base_seq: Some(f.seq),
                pushed_sha256,
            },
        )?;
        Ok(Applied::Written)
    }
}

/// A `learner_linked` event's two sides.
fn link_sides(e: &Event) -> Vec<&str> {
    ["local_id", "server_id"]
        .into_iter()
        .filter_map(|k| e.detail.get(k).and_then(Value::as_str))
        .collect()
}
