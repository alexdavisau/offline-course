//! The local app's sync client (design §3.11).
//!
//! A profile is paired with one server account. Each sync pushes, then
//! pulls:
//!
//! - **Events** whose `seq` is past `pushed_seq` and whose learner is in
//!   the profile's identity set go up in batches. The cursor moves only
//!   after a 2xx, so a crash mid-push means a harmless re-push. Pulled
//!   events are stored with `INSERT OR IGNORE`.
//! - **Working files** whose text differs from what last went up go up
//!   with the server `seq` they were based on, so the server's conflict
//!   rule can keep both versions. Pulled files are written into the
//!   working copy unless the local file changed since; a `.conflict` copy
//!   from the server is written beside its file. Tombstones delete.
//! - **Preferences**: the later save wins.
//!
//! A 413 (or a 422 for one file) halves the batch until the culprit stands
//! alone and is skipped with its reason: no request is retried in a loop.
//! A clock refusal stops the sync with a message for the learner. The
//! device token is never logged.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::sync::Arc;
use std::time::{Duration, Instant};

use hyper::{Method, StatusCode};
use serde::Serialize;
use serde_json::{json, Value};
use tokio::sync::{Mutex, Notify};

use super::http::{server_origin, Auth, Client, HttpError};
use super::local::{FileKey, FileMark, SyncStore};
use super::{
    FilePush, PairRequest, PairResponse, PairedUser, PullResponse, PushResponse, Rejected,
    MAX_PULL, MAX_PUSH_EVENTS, MAX_PUSH_FILES,
};
use crate::accounts::files::{
    WorkFile, BAD_CLOCK, CONFLICT_SUFFIX, MAX_EDIT_AGE_SECS, MAX_FILE_BYTES,
};
use crate::accounts::prefs::Prefs;
use crate::accounts::token::digest;
use crate::check::files::safe_join;
use crate::module::{Lesson, Module};
use crate::progress::{Event, EventKind, Learner, ProgressStore};
use crate::web::SharedModules;
use crate::work_store::{may_store, stored_names};
use crate::workspace::Workspace;

const PAIR: &str = "/api/sync/pair";
const PUSH: &str = "/api/sync/push";
const PULL: &str = "/api/sync/pull";
const UNPAIR: &str = "/api/sync/unpair";

/// How long the loop waits after a local change before syncing, so a burst
/// of saves goes up together.
pub const DEBOUNCE: Duration = Duration::from_secs(2);
/// How often a paired profile syncs when nothing else prompts it.
pub const EVERY: Duration = Duration::from_secs(60);
/// The waits between tries while the server can't be reached.
pub const BACKOFF: [Duration; 4] = [
    Duration::from_secs(5),
    Duration::from_secs(30),
    Duration::from_secs(120),
    Duration::from_secs(300),
];
/// The most file text one push carries; the server takes 16 MB.
const MAX_PUSH_FILE_BYTES: usize = 8 * 1024 * 1024;

/// What the learner reads when the server refuses this computer's clock.
pub const CLOCK_MESSAGE: &str = "The server says this computer's clock looks wrong, so sync has \
     stopped. Set the date and time correctly, then choose Sync now.";
/// What the learner reads when the server no longer knows the device.
pub const REPAIR_MESSAGE: &str =
    "The server no longer accepts this computer. Unpair it, then pair it again.";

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
    pub pushed_files: usize,
    pub pulled_files: usize,
    /// Files the server kept both versions of.
    pub conflicts: usize,
    /// Events the server refused, with its reasons.
    pub rejected: Vec<Rejected>,
    /// What couldn't go up, and why, for the person.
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
        (!parts.is_empty()).then(|| parts.join("; "))
    }
}

#[derive(Debug)]
pub enum SyncError {
    NotPaired,
    AlreadyPaired,
    /// The server address won't do (an `https://` one included).
    BadUrl(String),
    /// The server didn't answer.
    Offline(String),
    /// The server refused this computer's clock.
    Clock,
    /// The server's answer was over the response cap even one item at a time.
    TooLarge,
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
            SyncError::BadUrl(m) => f.write_str(m),
            SyncError::Offline(m) => write!(f, "Can't reach the server ({m})"),
            SyncError::Clock => f.write_str(CLOCK_MESSAGE),
            SyncError::TooLarge => f.write_str("The server's answer was too large to read"),
            SyncError::Refused(_, m) => f.write_str(m),
            SyncError::Local(e) => write!(f, "Sync failed on this computer: {e:#}"),
        }
    }
}

impl std::error::Error for SyncError {}

impl SyncError {
    /// The server couldn't be reached: back off and try again later.
    pub fn is_offline(&self) -> bool {
        matches!(self, SyncError::Offline(_))
    }
}

impl From<anyhow::Error> for SyncError {
    fn from(e: anyhow::Error) -> Self {
        SyncError::Local(e)
    }
}

impl From<io::Error> for SyncError {
    fn from(e: io::Error) -> Self {
        SyncError::Local(e.into())
    }
}

impl From<HttpError> for SyncError {
    fn from(e: HttpError) -> Self {
        match e {
            HttpError::BadUrl(m) => SyncError::BadUrl(m),
            HttpError::Unreachable(m) => SyncError::Offline(m),
            HttpError::TooLarge => SyncError::TooLarge,
            e @ HttpError::BadResponse(_) => {
                SyncError::Refused(StatusCode::BAD_GATEWAY, e.to_string())
            }
        }
    }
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

/// A working file waiting to go up.
struct Pending {
    key: FileKey,
    push: FilePush,
    sha: String,
}

/// What pulling one file did.
enum Applied {
    Written,
    /// The local file changed since it last synced: left alone, so its
    /// next push meets the server's conflict rule.
    KeptLocal,
    Skipped,
}

pub struct SyncClient {
    http: Client,
    store: Arc<ProgressStore>,
    sync: SyncStore,
    workspace: Arc<Workspace>,
    modules: Arc<SharedModules>,
    device_id: String,
    /// One sync (or pairing) at a time.
    running: Mutex<()>,
    /// A local change or a new pairing: sync soon.
    kick: Notify,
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
            store,
            sync: SyncStore::open(db)?,
            workspace,
            modules,
            device_id: device_id.to_string(),
            running: Mutex::new(()),
            kick: Notify::new(),
        })
    }

    /// The same client with another HTTP client (tests: a smaller response cap).
    pub fn with_http(mut self, http: Client) -> Self {
        self.http = http;
        self
    }

    /// The bookkeeping tables: pairings, cursors, file marks, preferences.
    pub fn sync_store(&self) -> &SyncStore {
        &self.sync
    }

    /// Asks the loop for a sync shortly (after [`DEBOUNCE`]).
    pub fn nudge(&self) {
        self.kick.notify_one();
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
        if self.sync.state(&learner.id)?.is_some() {
            return Err(SyncError::AlreadyPaired);
        }
        let body = serde_json::to_value(PairRequest {
            device_id: self.device_id.clone(),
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
        if !self.sync.add(
            &learner.id,
            &base,
            &paired.user.id,
            &paired.user.display_name,
            &paired.device_token,
        )? {
            return Err(SyncError::AlreadyPaired);
        }
        let link = Event {
            event_id: uuid::Uuid::new_v4().to_string(),
            learner_id: learner.id.clone(),
            device_id: self.device_id.clone(),
            module_id: String::new(),
            module_version: String::new(),
            lesson_id: String::new(),
            kind: EventKind::LearnerLinked,
            detail: json!({"local_id": learner.id, "server_id": paired.user.id}),
            at: now(),
        };
        self.store.append(&link)?;
        self.nudge();
        Ok(PairInfo {
            server_url: base,
            user: paired.user,
        })
    }

    /// Unpairs the profile: revokes the device on the server when it
    /// answers, then forgets the pairing here. Events, files and
    /// preferences stay. `Ok(true)` when the server heard of it.
    pub async fn unpair(&self, local: &str) -> Result<bool, SyncError> {
        let _one = self.running.lock().await;
        let st = self.sync.state(local)?.ok_or(SyncError::NotPaired)?;
        let told = match self
            .call(&st.server_url, &st.device_token, Method::POST, UNPAIR, None)
            .await
        {
            // 401: the server had already forgotten the device.
            Ok((status, _)) => status.is_success() || status == StatusCode::UNAUTHORIZED,
            Err(_) => false,
        };
        self.sync.remove(local)?;
        Ok(told)
    }

    /// Pushes, then pulls, for one paired profile, and records how it went
    /// for the status route.
    pub async fn sync_once(&self, local: &str) -> Result<SyncReport, SyncError> {
        let _one = self.running.lock().await;
        let mut report = SyncReport::default();
        let outcome = self.round(local, &mut report).await;
        match &outcome {
            Ok(()) => {
                self.sync.set_ok(local, now())?;
                if let Some(problem) = report.problem() {
                    self.sync.set_error(local, &problem, false)?;
                }
            }
            Err(SyncError::NotPaired) => {}
            Err(e) => self.sync.set_error(local, &e.to_string(), e.is_offline())?,
        }
        outcome.map(|()| report)
    }

    async fn round(&self, local: &str, report: &mut SyncReport) -> Result<(), SyncError> {
        self.push(local, report).await?;
        if self.pull(local, report).await? > 0 {
            // A file changed here while the server's version came down:
            // push it against its old base, so the server keeps both.
            self.push(local, report).await?;
            self.pull(local, report).await?;
        }
        Ok(())
    }

    /// The `/api/sync-client/status` answer for a profile.
    pub fn status(&self, local: &str) -> anyhow::Result<Value> {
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
        let state = match (&st.last_error, st.offline) {
            (Some(_), true) => "offline",
            (Some(_), false) => "error",
            (None, _) => "online",
        };
        Ok(json!({
            "state": state,
            "server_url": st.server_url,
            "user": st.server_user_name,
            "last_ok_at": st.last_ok_at,
            "queued": queued,
            "error": st.last_error,
        }))
    }

    /// Runs forever: every paired profile syncs at start, every
    /// [`EVERY`], [`DEBOUNCE`] after a [`nudge`](Self::nudge), and with
    /// [`BACKOFF`] while its server can't be reached.
    pub async fn run_loop(self: Arc<Self>) {
        let mut next: HashMap<String, Instant> = HashMap::new();
        let mut misses: HashMap<String, usize> = HashMap::new();
        loop {
            let paired = match self.sync.paired() {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("sync: cannot read the pairings: {e:#}");
                    vec![]
                }
            };
            for st in &paired {
                let id = &st.local_learner_id;
                if next.get(id).is_some_and(|t| *t > Instant::now()) {
                    continue;
                }
                let wait = match self.sync_once(id).await {
                    Err(e) if e.is_offline() => {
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
                    // Due now, unless waiting out an unreachable server.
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

    fn paired(&self, local: &str) -> Result<super::local::SyncState, SyncError> {
        self.sync.state(local)?.ok_or(SyncError::NotPaired)
    }

    async fn push(&self, local: &str, report: &mut SyncReport) -> Result<(), SyncError> {
        self.push_events(local, report).await?;
        self.push_files(local, report).await?;
        self.push_prefs(local, report).await
    }

    /// Events of the identity set past `pushed_seq`, in batches. A 413
    /// halves the batch; one event alone that is still too large stops
    /// the sync. Events refused for the clock are held back (the cursor
    /// stops before the first) and stop the sync with [`CLOCK_MESSAGE`].
    async fn push_events(&self, local: &str, report: &mut SyncReport) -> Result<(), SyncError> {
        let st = self.paired(local)?;
        let mut after = st.pushed_seq;
        let mut batch = MAX_PUSH_EVENTS;
        loop {
            let ids = self.store.identity_set(local)?;
            let page = self.store.events_after(&ids, after, batch)?;
            let Some(last) = page.last_seq else {
                return Ok(());
            };
            if page.events.is_empty() {
                // Only kinds this binary doesn't know: nothing to send.
                after = last;
                self.sync.set_pushed_seq(local, after)?;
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
            if status == StatusCode::PAYLOAD_TOO_LARGE && batch > 1 {
                batch = (batch / 2).max(1);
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
                self.sync.set_pushed_seq(local, upto)?;
                return Err(SyncError::Clock);
            }
            after = last;
            self.sync.set_pushed_seq(local, after)?;
            if page.read < batch {
                return Ok(());
            }
        }
    }

    /// The profile's working files whose text differs from what last went
    /// up. A file never synced that still holds its starter text stays.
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
                for name in stored_names(l) {
                    if let Some(p) = self.pending_file(local, m, l, name, now, skipped)? {
                        out.push(p);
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
        let (bytes, meta) = match fs::read(&path).and_then(|b| Ok((b, fs::metadata(&path)?))) {
            Ok(r) => r,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => {
                skipped.push(format!("{place} can't be read: {e}"));
                return Ok(None);
            }
        };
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
        let key = FileKey {
            local_learner_id: local.to_string(),
            module_id: m.id.clone(),
            lesson_key: l.key.clone(),
            revision: i64::from(l.revision),
            name: name.to_string(),
        };
        let sha = digest(&content);
        let mark = self.sync.file_mark(&key)?;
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
        };
        Ok(Some(Pending { key, push, sha }))
    }

    /// Changed working files, in batches of at most 200 files and 8 MB. A
    /// 413 or 422 splits the batch in two; a file that is refused alone
    /// is skipped with the server's reason.
    async fn push_files(&self, local: &str, report: &mut SyncReport) -> Result<(), SyncError> {
        let st = self.paired(local)?;
        let pending = self.pending_files(local, &mut report.skipped)?;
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
            for (p, outcome) in chunk.iter().zip(resp.files) {
                let base_seq = match outcome {
                    crate::accounts::files::PutOutcome::Stored { seq } => {
                        report.pushed_files += 1;
                        Some(seq)
                    }
                    crate::accounts::files::PutOutcome::Unchanged { seq } => Some(seq),
                    // The pull brings the winner and the `.conflict` copy;
                    // until then the base stays, and what was sent is safe.
                    crate::accounts::files::PutOutcome::Conflict { .. } => {
                        report.conflicts += 1;
                        p.push.base_seq
                    }
                };
                self.sync.set_file_mark(
                    &p.key,
                    &FileMark {
                        base_seq,
                        pushed_sha256: Some(p.sha.clone()),
                    },
                )?;
            }
        }
        Ok(())
    }

    /// The profile's preferences, when saved here since they last went up.
    async fn push_prefs(&self, local: &str, report: &mut SyncReport) -> Result<(), SyncError> {
        let st = self.paired(local)?;
        let Some((prefs, updated_at, pushed)) = self.sync.prefs(local)? else {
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
        self.sync.prefs_pushed(local, updated_at)?;
        Ok(())
    }

    /// Pulls every page past the cursors. Returns how many files were left
    /// alone because they changed here. A page over the response cap is
    /// asked for again smaller, down to one item.
    async fn pull(&self, local: &str, report: &mut SyncReport) -> Result<usize, SyncError> {
        let mut limit = MAX_PULL;
        let mut kept = 0;
        loop {
            let st = self.paired(local)?;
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
            let new = self.store.append_all(&page.events)?;
            report.pulled_events += new.iter().filter(|n| **n).count();
            for f in &page.files {
                match self.apply_file(local, f)? {
                    Applied::Written => report.pulled_files += 1,
                    Applied::KeptLocal => kept += 1,
                    Applied::Skipped => {}
                }
            }
            if let Some(p) = &page.prefs {
                if let Ok(prefs) = serde_json::from_value::<Prefs>(p.json.clone()) {
                    self.sync.take_server_prefs(local, &prefs, p.updated_at)?;
                }
            }
            self.sync
                .set_cursors(local, page.events_next, page.files_next)?;
            if !page.more {
                return Ok(kept);
            }
        }
    }

    /// Writes one pulled file into the profile's working copy, through the
    /// checked join. Files of modules, lessons or revisions this app
    /// doesn't have are skipped.
    fn apply_file(&self, local: &str, f: &WorkFile) -> anyhow::Result<Applied> {
        let set = self.modules.snapshot();
        let Some(m) = set.modules.iter().find(|m| m.id == f.module_id) else {
            return Ok(Applied::Skipped);
        };
        let Some(l) = m.lesson(&f.lesson_key) else {
            return Ok(Applied::Skipped);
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
            .map_err(|e| anyhow::anyhow!("{}/{}: {e}", m.id, l.key))?;
        if f.name.ends_with(CONFLICT_SUFFIX) {
            if f.deleted {
                remove_if_present(&path)?;
            } else {
                fs::write(&path, &f.content)?;
            }
            return Ok(Applied::Written);
        }
        let key = FileKey {
            local_learner_id: local.to_string(),
            module_id: m.id.clone(),
            lesson_key: l.key.clone(),
            revision: f.revision,
            name: f.name.clone(),
        };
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
