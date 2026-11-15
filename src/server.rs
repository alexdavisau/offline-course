//! The `serve` role (design §3.5–3.6): its configuration and startup.
//!
//! The server is reached through public origins (the LAN address, the
//! tunnel's https name) and may sit behind trusted proxies. Both come from
//! the `[server]` table of `{data_dir}/config.toml`, and `trainer serve`
//! flags replace them.

use std::collections::HashMap;
use std::fmt;
use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use anyhow::{anyhow, bail, Context};
use serde::Deserialize;

use crate::accounts::devices::DeviceStore;
use crate::accounts::files::FileStore;
use crate::accounts::invite::InviteStore;
use crate::accounts::prefs::PrefsStore;
use crate::accounts::ratelimit::RateLimiter;
use crate::accounts::session::SessionStore;
use crate::accounts::{AccountStore, Clock, SystemClock};
use crate::eventmode::EventStore;

/// Where `trainer serve` listens unless `--bind` says otherwise.
pub const DEFAULT_BIND: &str = "0.0.0.0:8747";
/// The data directory inside the container.
pub const DEFAULT_DATA_DIR: &str = "/data";
/// `trainer serve` flags. A list flag given at all replaces that list from
/// `config.toml`; one never given leaves the file's list in place.
#[derive(clap::Args, Debug, Clone, Default)]
pub struct ServeArgs {
    /// Address and port to listen on [default: 0.0.0.0:8747]
    #[arg(long)]
    pub bind: Option<SocketAddr>,
    /// Where progress, accounts and `config.toml` live [default: /data]
    #[arg(long)]
    pub data_dir: Option<String>,
    /// A folder of modules to load read-only, for development and tests.
    /// The deployed server has none: it starts with no courses, and they
    /// are imported (an upload or a GitHub source)
    #[arg(long)]
    pub modules: Option<PathBuf>,
    /// A URL learners reach the server by, e.g. https://trainer.example.org (repeatable)
    #[arg(long = "public-origin", value_name = "URL")]
    pub public_origins: Vec<String>,
    /// A proxy whose X-Forwarded-For is believed: ADDR or ADDR/N (repeatable)
    #[arg(long = "trusted-proxy", value_name = "ADDR[/N]")]
    pub trusted_proxies: Vec<String>,
    /// Create an admin account with this username, then exit
    #[arg(long, value_name = "USERNAME")]
    pub create_admin: Option<String>,
    /// Read the new admin's password from standard input
    #[arg(long, requires = "create_admin")]
    pub password_stdin: bool,
    /// Run learners' Python and SQL in the sandbox, with the Python runtime
    /// in DIR (python.wasm and lib/); without it no learner code runs
    #[arg(long, value_name = "DIR", requires = "sandbox_scratch")]
    pub sandbox_runtime: Option<PathBuf>,
    /// The sandbox's scratch folder: one sized tmpfs per slot at DIR/0, DIR/1, …
    #[arg(long, value_name = "DIR", requires = "sandbox_runtime")]
    pub sandbox_scratch: Option<PathBuf>,
    /// Sandbox runs at once; each needs its own scratch tmpfs at DIR/0 …
    /// DIR/<N-1> [default: $TRAINER_SANDBOX_SLOTS, else 4]
    #[arg(long, value_name = "N", requires = "sandbox_runtime")]
    pub sandbox_slots: Option<usize>,
    /// Each sandbox run's memory, in MiB
    /// [default: $TRAINER_SANDBOX_SLOT_MEMORY_MB, else 256]
    #[arg(long, value_name = "MIB", requires = "sandbox_runtime")]
    pub sandbox_slot_memory_mb: Option<u64>,
    /// The size of each slot's scratch tmpfs, in MiB; a run may write 8 MiB
    /// less [default: $TRAINER_SANDBOX_SLOT_SCRATCH_MB, else 24]
    #[arg(long, value_name = "MIB", requires = "sandbox_runtime")]
    pub sandbox_slot_scratch_mb: Option<u64>,
    /// Testing only: repeat the sandbox's self-test every SECS instead of
    /// every 300; a pass then counts for 2 × SECS + 60 s
    #[arg(long, value_name = "SECS", requires = "sandbox_runtime", hide = true)]
    pub sandbox_selftest_secs: Option<u64>,
    /// Development only: accept scratch slot folders that aren't each their
    /// own sized tmpfs (and make missing ones). A production server must not
    /// use it
    #[arg(long, requires = "sandbox_runtime")]
    pub sandbox_dev_scratch: bool,
    /// Which imported courses a facilitator manages: `all`, or `own` (the
    /// ones they imported) [default: all]
    #[arg(long, value_enum, value_name = "SCOPE")]
    pub facilitator_course_scope: Option<crate::courses::policy::FacilitatorScope>,
    /// Hours between the daily course update checks, 1 to 168; the first
    /// runs ten minutes after start-up [default: 24]
    #[arg(long, value_name = "HOURS", value_parser = clap::value_parser!(u64).range(1..=168))]
    pub update_check_hours: Option<u64>,
    /// A folder of packaged apps for the "Get the app" page: it holds
    /// `<version>/SHA256SUMS` and the files that list names, as
    /// `scripts/package` writes them. Without it the page lists nothing
    #[arg(long, value_name = "DIR")]
    pub downloads_dir: Option<PathBuf>,
}

/// Hours between course update checks unless `--update-check-hours`
/// says otherwise.
pub const DEFAULT_UPDATE_CHECK_HOURS: u64 = 24;

/// The sandbox's capacity, one setting each: a flag, else this variable.
pub const ENV_SLOTS: &str = "TRAINER_SANDBOX_SLOTS";
pub const ENV_SLOT_MEMORY_MB: &str = "TRAINER_SANDBOX_SLOT_MEMORY_MB";
pub const ENV_SLOT_SCRATCH_MB: &str = "TRAINER_SANDBOX_SLOT_SCRATCH_MB";

/// The sandbox flags of `trainer serve`, when `--sandbox-runtime` is given.
/// `None` is the sandbox's default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SandboxFlags {
    pub runtime: PathBuf,
    pub scratch: PathBuf,
    pub slots: Option<usize>,
    pub slot_memory_mb: Option<u64>,
    pub slot_scratch_mb: Option<u64>,
    pub selftest_every: Option<std::time::Duration>,
    pub dev_scratch: bool,
}

impl ServeArgs {
    /// The sandbox flags, if the sandbox is asked for, with the capacity
    /// variables ([`ENV_SLOTS`] and friends) for the flags not given.
    pub fn sandbox_flags(&self) -> anyhow::Result<Option<SandboxFlags>> {
        self.sandbox_flags_with(|k| std::env::var(k).ok())
    }

    /// [`ServeArgs::sandbox_flags`], reading the variables with `env`.
    pub fn sandbox_flags_with(
        &self,
        env: impl Fn(&str) -> Option<String>,
    ) -> anyhow::Result<Option<SandboxFlags>> {
        let Some(runtime) = self.sandbox_runtime.clone() else {
            return Ok(None);
        };
        // A flag, else its variable; then within its bounds.
        let setting = |flag: Option<u64>, var: &str, name: &str, lo: u64, hi: u64| {
            let (v, from) = match (flag, env(var)) {
                (Some(v), _) => (v, format!("--{name}")),
                (None, Some(text)) => {
                    let v = text
                        .trim()
                        .parse::<u64>()
                        .map_err(|_| anyhow!("{var} is {text:?}, not a whole number"))?;
                    (v, var.to_string())
                }
                (None, None) => return Ok(None),
            };
            if !(lo..=hi).contains(&v) {
                bail!("{from} is {v}; it must be from {lo} to {hi}");
            }
            anyhow::Ok(Some(v))
        };
        let slots = setting(
            self.sandbox_slots.map(|n| n as u64),
            ENV_SLOTS,
            "sandbox-slots",
            1,
            64,
        )?;
        let slot_memory_mb = setting(
            self.sandbox_slot_memory_mb,
            ENV_SLOT_MEMORY_MB,
            "sandbox-slot-memory-mb",
            64,
            4096,
        )?;
        let slot_scratch_mb = setting(
            self.sandbox_slot_scratch_mb,
            ENV_SLOT_SCRATCH_MB,
            "sandbox-slot-scratch-mb",
            16,
            1024,
        )?;
        if self.sandbox_selftest_secs == Some(0) {
            bail!("--sandbox-selftest-secs must be at least 1");
        }
        Ok(Some(SandboxFlags {
            runtime,
            scratch: self.sandbox_scratch.clone().unwrap_or_default(),
            slots: slots.map(|n| n as usize),
            slot_memory_mb,
            slot_scratch_mb,
            selftest_every: self
                .sandbox_selftest_secs
                .map(std::time::Duration::from_secs),
            dev_scratch: self.sandbox_dev_scratch,
        }))
    }
}

/// Where the server role writes its auth log lines (failed logins). The
/// real server prints them to standard error; tests capture them.
pub type LogSink = Arc<dyn Fn(String) + Send + Sync>;

/// The run log's line for one request's runs in the sandbox (Plan 2c Q6):
/// the user id, the lesson id, the kind (`check`, `run` for a Python Run,
/// `sql` for a SQL Run), how long it took, how much of that it waited for
/// a slot (`wait`, the queue: the measure for sizing the slots) and how it
/// ended (`ok`,
/// `timeout`, `oom`, `trap`, `scratch`, `error`, or a refusal: `busy`,
/// `inflight`, `quota`). Ids only: never a file's content or the run's
/// output.
pub fn run_log_line(
    user: &str,
    lesson: &str,
    kind: &str,
    took: std::time::Duration,
    waited: std::time::Duration,
    outcome: &str,
) -> String {
    format!(
        "sandbox run: user {user} lesson {lesson} kind {kind} ms {} wait {} outcome {outcome}",
        took.as_millis(),
        waited.as_millis()
    )
}

/// At most one refusal line per user and outcome this often.
pub const REFUSAL_LOG_EVERY: std::time::Duration = std::time::Duration::from_secs(60);

/// The run log (Plan 2c Q6). Every run that started gets its own line.
/// Refusals (`busy`, `inflight`, `quota`) cost the server nothing to
/// give, so a client could otherwise make it write a line per request at
/// any rate: they are logged at most once per user and outcome every
/// [`REFUSAL_LOG_EVERY`], and the next line logged for them ends
/// `suppressed N`, the number left out since the last one.
#[derive(Default)]
pub struct RunLog {
    /// (user, outcome) → when its last refusal line was written, and how
    /// many have been left out since.
    refusals: Mutex<HashMap<(String, String), (SystemTime, u64)>>,
}

impl RunLog {
    #[allow(clippy::too_many_arguments)]
    pub fn record(
        &self,
        sink: &LogSink,
        now: SystemTime,
        user: &str,
        lesson: &str,
        kind: &str,
        took: std::time::Duration,
        waited: std::time::Duration,
        outcome: &str,
        refusal: bool,
    ) {
        let mut line = run_log_line(user, lesson, kind, took, waited, outcome);
        if refusal {
            let mut map = self.refusals.lock().unwrap_or_else(|e| e.into_inner());
            let fresh = |since: SystemTime| {
                now.duration_since(since)
                    .is_ok_and(|age| age < REFUSAL_LOG_EVERY)
            };
            // Forget users with nothing left out once their window ends.
            map.retain(|_, (since, left_out)| fresh(*since) || *left_out > 0);
            let key = (user.to_string(), outcome.to_string());
            match map.get_mut(&key) {
                Some((since, left_out)) if fresh(*since) => {
                    *left_out += 1;
                    return;
                }
                Some((since, left_out)) => {
                    if *left_out > 0 {
                        line.push_str(&format!(" suppressed {left_out}"));
                    }
                    (*since, *left_out) = (now, 0);
                }
                None => {
                    map.insert(key, (now, 0));
                }
            }
        }
        sink(line);
    }
}

/// The time, log and GitHub access the server role uses; tests replace
/// them.
#[derive(Clone)]
pub struct ServerHooks {
    pub clock: Arc<dyn Clock>,
    pub log: LogSink,
    /// How course sources reach GitHub (E12): in production the real
    /// hosts over TLS with `webpki-roots`; in tests a connector that dials
    /// a local stub for each GitHub host name, keeping the name for SNI,
    /// `Host` and the pinning rule.
    pub github: crate::courses::github::GithubHooks,
}

impl Default for ServerHooks {
    fn default() -> Self {
        ServerHooks {
            clock: Arc::new(SystemClock),
            // Never panics (`eprintln!` would on a closed stderr): the
            // run log is written from `SandboxExec`'s `Drop`, perhaps while
            // a check is already unwinding, where a panic aborts.
            log: Arc::new(|line| {
                use std::io::Write;
                let _ = writeln!(std::io::stderr(), "{line}");
            }),
            github: Default::default(),
        }
    }
}

/// How many password checks may run at once. Each Argon2id check holds
/// about 19 MiB for a few hundred milliseconds, so this bounds both memory
/// and CPU however many sign-ins arrive together.
pub const MAX_CONCURRENT_VERIFIES: usize = 4;
/// How long a sign-in waits for a free check before getting 503.
pub const VERIFY_WAIT: std::time::Duration = std::time::Duration::from_secs(2);

/// The global cap on concurrent password checks, with counters the tests
/// read: how many checks ran, and the most that ran at once.
pub struct VerifyGate {
    slots: Arc<tokio::sync::Semaphore>,
    running: AtomicUsize,
    peak: AtomicUsize,
    total: AtomicUsize,
}

/// One running password check; dropping it frees the slot. It is owned, so
/// it moves into the blocking task and stays held until the check really
/// ends, even if the request is dropped first.
pub struct VerifySlot {
    gate: Arc<VerifyGate>,
    _permit: tokio::sync::OwnedSemaphorePermit,
}

impl Drop for VerifySlot {
    fn drop(&mut self) {
        self.gate.running.fetch_sub(1, Ordering::SeqCst);
    }
}

impl VerifyGate {
    pub fn new(slots: usize) -> Self {
        VerifyGate {
            slots: Arc::new(tokio::sync::Semaphore::new(slots)),
            running: AtomicUsize::new(0),
            peak: AtomicUsize::new(0),
            total: AtomicUsize::new(0),
        }
    }

    /// A slot, or `None` when none frees up within `wait`. Waiting is
    /// bounded by the caller's own limit: each waiter is one sign-in that
    /// already holds its rate-limit reservations.
    pub async fn enter(self: &Arc<Self>, wait: std::time::Duration) -> Option<VerifySlot> {
        let permit = tokio::time::timeout(wait, self.slots.clone().acquire_owned())
            .await
            .ok()?
            .ok()?;
        let now = self.running.fetch_add(1, Ordering::SeqCst) + 1;
        self.peak.fetch_max(now, Ordering::SeqCst);
        self.total.fetch_add(1, Ordering::SeqCst);
        Some(VerifySlot {
            gate: self.clone(),
            _permit: permit,
        })
    }

    /// The most checks that ran at the same time.
    pub fn peak(&self) -> usize {
        self.peak.load(Ordering::SeqCst)
    }

    /// How many checks have run.
    pub fn total(&self) -> usize {
        self.total.load(Ordering::SeqCst)
    }
}

/// What the server role knows beyond the local app's state: its config,
/// accounts, sessions, invite links and the login rate limiter.
pub struct ServerState {
    pub config: ServerConfig,
    pub accounts: Arc<AccountStore>,
    pub sessions: Arc<SessionStore>,
    pub invites: InviteStore,
    /// Working files and answer drafts, per user (never on disk).
    pub files: Arc<FileStore>,
    pub prefs: PrefsStore,
    /// Theme approval and availability, and the app name (Phase 15).
    pub theme_access: crate::theme::access::ThemeAccessStore,
    /// Pairing keys and paired devices' tokens.
    pub devices: DeviceStore,
    /// Events, their tables, rosters and logs (Plan 2d).
    pub events: Arc<EventStore>,
    /// Who is polling each event's status, in memory only (Task 7).
    pub presence: Arc<crate::eventmode::presence::Presence>,
    /// Each event's live board, cached by change token (Task 7).
    pub boards: Arc<crate::eventmode::board::BoardCache>,
    pub limiter: RateLimiter,
    pub verify_gate: Arc<VerifyGate>,
    /// The sandbox's run log, which rate-limits refusal lines.
    pub run_log: RunLog,
    /// Course import jobs: the one-at-a-time slot and the last reports
    /// (Plan 2e).
    pub jobs: Arc<crate::courses::vet::Jobs>,
    /// The library gate (Plan 2e, E1): a course change
    /// ([`crate::courses::swap`]) holds it to write across its live-event
    /// check, its commit and the reload; creating an event, opening its
    /// lobby and Start hold it to read across their module snapshot and
    /// their write, so an event never opens on a version a change is
    /// replacing. Never held across an `.await`.
    pub library_gate: Arc<std::sync::RwLock<()>>,
    /// Who may manage which course (`--facilitator-course-scope`).
    pub course_policy: crate::courses::policy::CoursePolicy,
    /// The course update checks: the last result and the one-at-a-time
    /// hold (Plan 2e Task 6).
    pub updates: Arc<crate::courses::updates::Updates>,
    /// How course sources reach GitHub ([`ServerHooks::github`]).
    pub github: crate::courses::github::GithubHooks,
    /// Manage → Insights' one cached computation (Plan 2g).
    pub insights: Arc<crate::insights::cache::InsightsCache>,
    /// Answers a phone sent for a deleted course, and the versions
    /// permanently deleted (Phase 17, PWA design section 3.6).
    pub offline_saved: Arc<crate::offline::saved::SavedStore>,
    pub clock: Arc<dyn Clock>,
    pub log: LogSink,
}

impl ServerState {
    /// Opens the account, session, invite, working-file, prefs, device and event tables in
    /// `{data_dir}/progress.db`.
    pub fn open(config: ServerConfig, hooks: ServerHooks) -> anyhow::Result<Arc<Self>> {
        let db = config.data_dir.join("progress.db");
        let accounts = Arc::new(AccountStore::open(&db)?);
        let sessions = Arc::new(SessionStore::open(
            &db,
            accounts.clone(),
            hooks.clock.clone(),
        )?);
        let invites =
            InviteStore::open(&db, accounts.clone(), sessions.clone(), hooks.clock.clone())?;
        let device_id = crate::progress::device_id(&config.data_dir)?;
        let files = Arc::new(FileStore::open(&db, hooks.clock.clone(), &device_id)?);
        let prefs = PrefsStore::open(&db)?;
        // The first start of this version stores the name the header
        // showed until now, and approves the theme everyone saw for
        // everyone, so the upgrade changes nothing visibly.
        let theme_access = crate::theme::access::ThemeAccessStore::open(
            &db,
            crate::accounts::unix_seconds(hooks.clock.now()),
            || {
                let store = crate::theme::ThemeStore::new(&config.data_dir);
                (store.app_name(), store.active().name)
            },
        )?;
        let devices = DeviceStore::open(&db, hooks.clock.clone())?;
        let events = Arc::new(
            EventStore::open(&db, accounts.clone(), hooks.clock.clone())?
                .with_audit(hooks.log.clone()),
        );
        let course_policy =
            crate::courses::policy::CoursePolicy::new(config.facilitator_course_scope);
        let offline_saved = Arc::new(crate::offline::saved::SavedStore::open(&db)?);
        Ok(Arc::new(ServerState {
            config,
            accounts,
            sessions,
            invites,
            files,
            prefs,
            theme_access,
            devices,
            events,
            presence: Default::default(),
            boards: Default::default(),
            limiter: RateLimiter::new(),
            verify_gate: Arc::new(VerifyGate::new(MAX_CONCURRENT_VERIFIES)),
            run_log: RunLog::default(),
            jobs: Default::default(),
            library_gate: Default::default(),
            course_policy,
            updates: Default::default(),
            github: hooks.github,
            insights: Default::default(),
            offline_saved,
            clock: hooks.clock,
            log: hooks.log,
        }))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerConfig {
    pub bind: SocketAddr,
    pub public_origins: Vec<PublicOrigin>,
    pub trusted_proxies: Vec<IpNet>,
    pub cookie_secure: CookieSecure,
    pub data_dir: PathBuf,
    /// `--modules`: a folder of read-only modules, for development and
    /// tests. `None` on the deployed server (Plan 2e.1), which starts with
    /// no courses.
    pub modules_dir: Option<PathBuf>,
    /// Which courses a facilitator manages (Plan 2e, Alex Q1: `all`).
    pub facilitator_course_scope: crate::courses::policy::FacilitatorScope,
    /// Hours between course update checks (`--update-check-hours`, 1–168).
    pub update_check_hours: u64,
    /// `--downloads-dir`: the packaged apps the server offers (Plan 10).
    pub downloads_dir: Option<PathBuf>,
}

/// When session cookies carry `Secure`. `Auto` decides per request: yes
/// for a request that reached us over https (see `web::auth::cookie_secure`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CookieSecure {
    #[default]
    Auto,
    Always,
    Never,
}

/// The `[server]` table of `config.toml`; other tables (`[theme]`) are not ours.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct FileServer {
    #[serde(default)]
    public_origins: Option<Vec<String>>,
    #[serde(default)]
    trusted_proxies: Option<Vec<String>>,
    #[serde(default)]
    cookie_secure: Option<CookieSecure>,
}

#[derive(Deserialize, Default)]
struct FileConfig {
    #[serde(default)]
    server: Option<FileServer>,
}

impl ServerConfig {
    /// Reads `{data_dir}/config.toml` (absent is fine) and applies `overrides`.
    pub fn load(data_dir: &Path, overrides: ServeArgs) -> anyhow::Result<Self> {
        let path = data_dir.join("config.toml");
        let file = match std::fs::read_to_string(&path) {
            Ok(text) => toml::from_str::<FileConfig>(&text)
                .with_context(|| format!("{} is not a valid config", path.display()))?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => FileConfig::default(),
            Err(e) => return Err(e).with_context(|| format!("cannot read {}", path.display())),
        };
        let file = file.server.unwrap_or_default();
        let origins = if overrides.public_origins.is_empty() {
            file.public_origins.unwrap_or_default()
        } else {
            overrides.public_origins
        };
        let proxies = if overrides.trusted_proxies.is_empty() {
            file.trusted_proxies.unwrap_or_default()
        } else {
            overrides.trusted_proxies
        };
        let public_origins = origins
            .iter()
            .map(|o| o.parse().with_context(|| format!("public origin {o:?}")))
            .collect::<anyhow::Result<Vec<PublicOrigin>>>()?;
        let trusted_proxies = proxies
            .iter()
            .map(|p| p.parse().with_context(|| format!("trusted proxy {p:?}")))
            .collect::<anyhow::Result<Vec<IpNet>>>()?;
        let bind = match overrides.bind {
            Some(b) => b,
            None => DEFAULT_BIND.parse().expect("valid default bind"),
        };
        Ok(ServerConfig {
            bind,
            public_origins,
            trusted_proxies,
            cookie_secure: file.cookie_secure.unwrap_or_default(),
            data_dir: data_dir.to_path_buf(),
            modules_dir: overrides.modules,
            facilitator_course_scope: overrides.facilitator_course_scope.unwrap_or_default(),
            update_check_hours: overrides
                .update_check_hours
                .unwrap_or(DEFAULT_UPDATE_CHECK_HOURS),
            downloads_dir: overrides.downloads_dir,
        })
    }
}

impl ServerConfig {
    /// The address a local app pairs with. Sync is HTTPS only, so it is the
    /// first `https://` public origin, else the first loopback `http://`
    /// one (development), else `None`: a LAN `http://` address is never
    /// offered, because the local app refuses it.
    pub fn pairing_origin(&self) -> Option<String> {
        let origins = &self.public_origins;
        origins
            .iter()
            .find(|o| o.scheme == Scheme::Https)
            .or_else(|| {
                origins
                    .iter()
                    .find(|o| crate::sync::http::server_origin(&o.origin()).is_ok())
            })
            .map(|o| o.origin())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scheme {
    Http,
    Https,
}

impl Scheme {
    fn as_str(self) -> &'static str {
        match self {
            Scheme::Http => "http",
            Scheme::Https => "https",
        }
    }

    fn default_port(self) -> u16 {
        match self {
            Scheme::Http => 80,
            Scheme::Https => 443,
        }
    }
}

/// A URL the server is reached by: scheme, host and port only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicOrigin {
    pub scheme: Scheme,
    /// Lower case; an IPv6 address keeps its brackets.
    pub host: String,
    /// `None` for the scheme's default port.
    pub port: Option<u16>,
}

impl PublicOrigin {
    /// What a browser sends as `Host`: `host[:port]`.
    pub fn host_header(&self) -> String {
        match self.port {
            Some(p) => format!("{}:{p}", self.host),
            None => self.host.clone(),
        }
    }

    /// What a browser sends as `Origin`: `scheme://host[:port]`.
    pub fn origin(&self) -> String {
        format!("{}://{}", self.scheme.as_str(), self.host_header())
    }
}

impl fmt::Display for PublicOrigin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.origin())
    }
}

impl FromStr for PublicOrigin {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> anyhow::Result<Self> {
        let (scheme, rest) = s
            .split_once("://")
            .ok_or_else(|| anyhow!("must start with http:// or https://"))?;
        let scheme = match scheme.to_ascii_lowercase().as_str() {
            "http" => Scheme::Http,
            "https" => Scheme::Https,
            other => bail!("scheme {other:?} is not http or https"),
        };
        if rest.contains('?') {
            bail!("must not have a query");
        }
        if rest.contains('#') {
            bail!("must not have a fragment");
        }
        let (authority, path) = match rest.find('/') {
            Some(i) => rest.split_at(i),
            None => (rest, ""),
        };
        if !(path.is_empty() || path == "/") {
            bail!("must not have a path");
        }
        if authority.contains('@') {
            bail!("must not have a user name or password");
        }
        let (host, port) = split_host_port(authority)?;
        let port = port.filter(|p| *p != scheme.default_port());
        Ok(PublicOrigin {
            scheme,
            host: host.to_ascii_lowercase(),
            port,
        })
    }
}

/// `host`, `host:port`, `[v6]` or `[v6]:port`. A v6 host comes back in
/// its canonical form (`[0:0::1]` is `[::1]`), as a browser sends it.
fn split_host_port(authority: &str) -> anyhow::Result<(String, Option<u16>)> {
    let (host, port) = if authority.starts_with('[') {
        let end = authority
            .find(']')
            .ok_or_else(|| anyhow!("unclosed [ in host"))?;
        let (host, after) = authority.split_at(end + 1);
        let addr = host[1..end]
            .parse::<std::net::Ipv6Addr>()
            .map_err(|_| anyhow!("{host} is not an IPv6 address"))?;
        let port = match after {
            "" => None,
            p => Some(
                p.strip_prefix(':')
                    .ok_or_else(|| anyhow!("unexpected text after {host}"))?,
            ),
        };
        (format!("[{addr}]"), port)
    } else {
        let (host, port) = match authority.split_once(':') {
            Some((h, p)) => (h, Some(p)),
            None => (authority, None),
        };
        let valid = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-');
        if host.is_empty() || !host.chars().all(valid) {
            bail!("{host:?} is not a host name");
        }
        (host.to_string(), port)
    };
    let port = match port {
        None => None,
        Some(p) => match p.parse::<u16>() {
            Ok(n) if n != 0 && p.bytes().all(|b| b.is_ascii_digit()) => Some(n),
            _ => bail!("{p:?} is not a port"),
        },
    };
    Ok((host, port))
}

/// An address range: `a.b.c.d`, `a.b.c.d/n`, or an IPv6 address with an
/// optional `/n`. A bare address is `/32` (IPv4) or `/128` (IPv6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IpNet {
    pub addr: IpAddr,
    pub prefix: u8,
}

impl IpNet {
    /// Whether `ip` is in the range. An IPv4-mapped IPv6 address
    /// (`::ffff:a.b.c.d`, as a dual-stack socket reports a v4 peer) counts as
    /// its IPv4 address.
    pub fn contains(&self, ip: IpAddr) -> bool {
        match (self.addr, ip.to_canonical()) {
            (IpAddr::V4(net), IpAddr::V4(ip)) => {
                let mask = u32::MAX
                    .checked_shl(32 - u32::from(self.prefix))
                    .unwrap_or(0);
                u32::from(net) & mask == u32::from(ip) & mask
            }
            (IpAddr::V6(net), IpAddr::V6(ip)) => {
                let mask = u128::MAX
                    .checked_shl(128 - u32::from(self.prefix))
                    .unwrap_or(0);
                u128::from(net) & mask == u128::from(ip) & mask
            }
            _ => false,
        }
    }
}

impl FromStr for IpNet {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> anyhow::Result<Self> {
        let (addr, prefix) = match s.split_once('/') {
            Some((a, p)) => (a, Some(p)),
            None => (s, None),
        };
        let addr: IpAddr = addr
            .parse()
            .map_err(|_| anyhow!("{addr:?} is not an IP address"))?;
        let max = if addr.is_ipv4() { 32 } else { 128 };
        let prefix = match prefix {
            None => max,
            Some(p) => match p.parse::<u8>() {
                Ok(n) if n <= max && p.bytes().all(|b| b.is_ascii_digit()) => n,
                _ => bail!("{p:?} is not a prefix length of 0 to {max}"),
            },
        };
        // `::ffff:a.b.c.d/n` is the IPv4 range `a.b.c.d/(n - 96)`: peers are
        // compared in their canonical (IPv4) form, so it must be too.
        if let IpAddr::V6(v6) = addr {
            if let Some(v4) = v6.to_ipv4_mapped() {
                if prefix < 96 {
                    bail!("{s:?} is an IPv4-mapped range; its prefix must be 96 to 128");
                }
                return Ok(IpNet {
                    addr: IpAddr::V4(v4),
                    prefix: prefix - 96,
                });
            }
        }
        Ok(IpNet { addr, prefix })
    }
}

/// `trainer serve --create-admin USERNAME`: creates a user with the
/// learner and admin roles in `{data_dir}/progress.db` and returns it.
/// Safe while the server is running (`db::open` waits for its locks).
pub fn create_admin(
    data_dir: &Path,
    username: &str,
    password: &str,
) -> anyhow::Result<crate::accounts::User> {
    use crate::accounts::{AccountStore, UserRole};
    let store = AccountStore::open(&data_dir.join("progress.db"))?;
    Ok(store.create_user(
        username,
        username,
        Some(password),
        &[UserRole::Learner, UserRole::Admin],
    )?)
}

/// The rules, shown before the first prompt.
const PASSWORD_RULES: &str =
    "Password: at least 12 characters, not your username, not a common password.";

/// How many times the terminal asks before giving up.
const PASSWORD_ATTEMPTS: usize = 3;

/// The new admin's password: one line from standard input when
/// `from_stdin` (policy checked first, no retry), otherwise typed twice at
/// the terminal with echo off. The rules are shown first and the first
/// entry is checked before the repeat is asked for.
pub fn read_new_password(from_stdin: bool, username: &str) -> anyhow::Result<String> {
    use std::io::BufRead;
    if from_stdin {
        let mut line = String::new();
        std::io::stdin()
            .lock()
            .read_line(&mut line)
            .context("cannot read the password from standard input")?;
        return stdin_password(&line, username);
    }
    collect_password(username, PASSWORD_ATTEMPTS, &mut prompt_hidden, &mut |m| {
        eprintln!("{m}")
    })
}

/// The password in one line from standard input, checked against the policy
/// straight away (non-interactive, so there is no retry).
fn stdin_password(line: &str, username: &str) -> anyhow::Result<String> {
    let pw = line.strip_suffix('\n').unwrap_or(line);
    let pw = pw.strip_suffix('\r').unwrap_or(pw);
    if pw.is_empty() {
        bail!("no password on standard input");
    }
    crate::accounts::password::check_policy(pw, username).map_err(|e| anyhow!(e))?;
    Ok(pw.to_string())
}

/// The interactive loop behind `read_new_password`, with the reader and the
/// message sink passed in so tests need no terminal. Never prints a password.
fn collect_password(
    username: &str,
    attempts: usize,
    ask: &mut dyn FnMut(&str) -> anyhow::Result<String>,
    say: &mut dyn FnMut(&str),
) -> anyhow::Result<String> {
    say(PASSWORD_RULES);
    let mut last = String::new();
    for _ in 0..attempts {
        let first = ask("New admin password: ")?;
        if let Err(reason) = crate::accounts::password::check_policy(&first, username) {
            say(&reason);
            last = reason;
            continue;
        }
        let second = ask("Repeat the password: ")?;
        if first != second {
            say("The passwords do not match.");
            last = "the passwords do not match".to_string();
            continue;
        }
        return Ok(first);
    }
    bail!("{last}")
}

/// Reads one password from the terminal on stdin with echo turned off.
#[cfg(unix)]
fn prompt_hidden(prompt: &str) -> anyhow::Result<String> {
    prompt_hidden_value(prompt, "password")
}

#[cfg(not(unix))]
fn prompt_hidden(_prompt: &str) -> anyhow::Result<String> {
    bail!("pass --password-stdin on this platform")
}

/// Reads one line from the terminal on stdin with echo turned off; an
/// empty one is refused as "no `what` entered" (`trainer secret set`
/// asks for a value, not a password).
#[cfg(unix)]
pub fn prompt_hidden_value(prompt: &str, what: &str) -> anyhow::Result<String> {
    use std::io::{BufRead, Write};

    /// The settings to put back, for the Ctrl-C handler. Written once
    /// before the handler is installed, and only read after.
    static mut SAVED: Option<libc::termios> = None;

    /// Ctrl-C while echo is off: put the terminal back, then die of SIGINT
    /// as before. tcsetattr, signal and raise are async-signal-safe.
    extern "C" fn on_sigint(sig: libc::c_int) {
        // SAFETY: SAVED was written before this handler was installed;
        // the calls are async-signal-safe.
        unsafe {
            if let Some(t) = &*std::ptr::addr_of!(SAVED) {
                libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, t);
            }
            libc::signal(sig, libc::SIG_DFL);
            libc::raise(sig);
        }
    }

    /// Puts the terminal and the SIGINT handler back however the read ends.
    struct Restore(libc::termios, libc::sighandler_t);
    impl Drop for Restore {
        fn drop(&mut self) {
            // SAFETY: fd 0 is a terminal (checked below) and `self.0` came
            // from tcgetattr on it; `self.1` is the handler signal returned.
            unsafe {
                libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, &self.0);
                libc::signal(libc::SIGINT, self.1);
            }
        }
    }

    // SAFETY: isatty only inspects the descriptor.
    if unsafe { libc::isatty(libc::STDIN_FILENO) } != 1 {
        bail!("standard input is not a terminal; pass --password-stdin");
    }
    // SAFETY: termios is plain data; tcgetattr fills it for a terminal fd.
    let mut term: libc::termios = unsafe { std::mem::zeroed() };
    if unsafe { libc::tcgetattr(libc::STDIN_FILENO, &mut term) } != 0 {
        bail!("cannot read the terminal settings");
    }
    // SAFETY: single-threaded here (before the runtime starts), and the
    // handler is installed only after SAVED is written.
    let old = unsafe {
        *std::ptr::addr_of_mut!(SAVED) = Some(term);
        libc::signal(libc::SIGINT, on_sigint as libc::sighandler_t)
    };
    let restore = Restore(term, old);
    term.c_lflag &= !libc::ECHO;
    term.c_lflag |= libc::ECHONL;
    // SAFETY: as above; `term` is a valid termios for this terminal.
    if unsafe { libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, &term) } != 0 {
        bail!("cannot turn off echo");
    }
    eprint!("{prompt}");
    std::io::stderr().flush()?;
    let mut line = String::new();
    std::io::stdin().lock().read_line(&mut line)?;
    drop(restore);
    let pw = line.trim_end_matches(['\n', '\r']).to_string();
    if pw.is_empty() {
        bail!("no {what} entered");
    }
    Ok(pw)
}

#[cfg(not(unix))]
pub fn prompt_hidden_value(_prompt: &str, _what: &str) -> anyhow::Result<String> {
    bail!("this platform can't read a hidden value; pipe it on standard input")
}

/// The sandbox `serve` asked for, built and self-tested; `None` without
/// `--sandbox-runtime`. Any failure stops the server before it listens.
#[cfg(feature = "sandbox")]
async fn start_sandbox(
    flags: Option<SandboxFlags>,
) -> anyhow::Result<Option<Arc<crate::sandbox::Sandbox>>> {
    use crate::sandbox::{Sandbox, SandboxConfig};
    let Some(flags) = flags else {
        return Ok(None);
    };
    let mut cfg = SandboxConfig::new(flags.runtime, flags.scratch);
    if let Some(n) = flags.slots {
        cfg.slots = n;
    }
    if let Some(mb) = flags.slot_memory_mb {
        cfg.memory_bytes = usize::try_from(mb << 20)?;
    }
    if let Some(mb) = flags.slot_scratch_mb {
        cfg.set_slot_scratch(mb << 20)?;
    }
    cfg.self_test_max_age =
        crate::sandbox::self_test_max_age(sandbox_selftest_every(flags.selftest_every));
    cfg.dev_scratch = flags.dev_scratch;
    if cfg.dev_scratch {
        eprintln!(
            "warning: --sandbox-dev-scratch: scratch slots are not size-capped (development only)"
        );
    }
    // Hashing the runtime and compiling python.wasm take seconds: off the
    // async workers.
    let sandbox = tokio::task::spawn_blocking(move || {
        crate::sandbox::verify_runtime(&cfg.runtime_dir)?;
        Sandbox::new(cfg)
    })
    .await?
    .context("cannot start the sandbox")?;
    sandbox
        .refresh_health()
        .await
        .map_err(|why| anyhow!("the sandbox failed its self-test: {why}"))?;
    Ok(Some(sandbox))
}

/// How often the self-test repeats: [`crate::sandbox::SELF_TEST_EVERY`]
/// unless `--sandbox-selftest-secs` says otherwise.
#[cfg(feature = "sandbox")]
fn sandbox_selftest_every(flag: Option<std::time::Duration>) -> std::time::Duration {
    flag.unwrap_or(crate::sandbox::SELF_TEST_EVERY)
}

/// Repeats the sandbox's self-test every `every` for `/healthz`, and logs
/// each change between passing and failing.
#[cfg(feature = "sandbox")]
fn watch_sandbox(sandbox: Arc<crate::sandbox::Sandbox>, every: std::time::Duration) {
    tokio::spawn(async move {
        let mut ticks = tokio::time::interval_at(tokio::time::Instant::now() + every, every);
        let mut was_ok = true;
        loop {
            ticks.tick().await;
            let now = sandbox.refresh_health().await;
            match (&now, was_ok) {
                (Err(why), true) => eprintln!("{why}"),
                (Ok(()), false) => eprintln!("sandbox: the self-test passes again"),
                _ => {}
            }
            was_ok = now.is_ok();
        }
    });
}

/// Runs the server role until it is stopped, with the sandbox `sandbox`
/// asks for (none: no learner code runs).
pub fn run(config: ServerConfig, sandbox: Option<SandboxFlags>) -> anyhow::Result<()> {
    use crate::web::{app, AppState, SharedModules};

    #[cfg(not(feature = "sandbox"))]
    if sandbox.is_some() {
        bail!("this build has no sandbox: --sandbox-runtime needs the `sandbox` feature");
    }

    if config.public_origins.is_empty() {
        eprintln!(
            "warning: no public origins configured; only 127.0.0.1:{} is allowed",
            config.bind.port()
        );
    }
    // Owner-only secrets or no start (§3.12); this also creates the folder.
    crate::courses::secrets::SecretStore::open(&config.data_dir)
        .context("refusing to start: the secrets folder can't be used")?;
    crate::courses::layout::check_no_links(&config.data_dir)
        .context("refusing to start: an imported course folder is a link")?;
    let courses = Arc::new(
        crate::courses::CourseStore::open(
            &config.data_dir.join("progress.db"),
            Arc::new(SystemClock),
        )
        .with_context(|| format!("cannot open courses in {}", config.data_dir.display()))?,
    );
    // Jobs a restart cut short, and version folders left without their
    // record, before anything loads (E37).
    // No server runs yet, so no job can: this slot is the only one.
    let jobs = crate::courses::vet::Jobs::default();
    for line in crate::courses::vet::recover(&courses, &config.data_dir, &jobs)
        .context("refusing to start: the course store can't be checked")?
    {
        println!("{line}");
    }
    // The `--modules` folder if one is given, then each imported course's
    // active version;
    // every reload after this one runs off the async workers.
    let (modules, _) = SharedModules::library(crate::web::LibrarySource::Server {
        modules_dir: config.modules_dir.clone(),
        data_dir: config.data_dir.clone(),
        courses,
    });
    let set = modules.snapshot();
    for d in &set.load_errors {
        println!("{d}");
    }
    match &config.modules_dir {
        Some(dir) => println!(
            "loaded {} modules from --modules {} and the imported courses ({} problems)",
            set.modules.len(),
            dir.display(),
            set.load_errors.len()
        ),
        None => println!(
            "loaded {} imported courses ({} problems)",
            set.modules.len(),
            set.load_errors.len()
        ),
    }
    drop(set);
    let modules = Arc::new(modules);
    let rt = tokio::runtime::Runtime::new()?;
    rt.block_on(async move {
        let listener = tokio::net::TcpListener::bind(config.bind)
            .await
            .with_context(|| format!("cannot bind {}", config.bind))?;
        let mut config = config;
        // `--bind …:0` binds a free port; the guard needs the real one.
        config.bind = listener.local_addr()?;
        let origins: Vec<String> = config.public_origins.iter().map(|o| o.origin()).collect();
        let bound = config.bind;
        let update_check_hours = config.update_check_hours;
        // The stores first: a refused migration must not follow a
        // "listening" line.
        #[allow(unused_mut)]
        let mut state = AppState::server(modules, config)?;
        #[cfg(feature = "sandbox")]
        {
            let every = sandbox_selftest_every(sandbox.as_ref().and_then(|f| f.selftest_every));
            state.sandbox = start_sandbox(sandbox).await?;
            if let Some(sb) = &state.sandbox {
                let c = sb.config();
                println!(
                    "Sandbox: learners' Python and SQL run here ({} slot{}, {} MiB of memory \
                     and a {} MiB scratch tmpfs each; self-test every {} s)",
                    c.slots,
                    if c.slots == 1 { "" } else { "s" },
                    c.memory_bytes >> 20,
                    c.slot_scratch_bytes >> 20,
                    every.as_secs()
                );
                watch_sandbox(sb.clone(), every);
            }
        }
        // The daily course update check (Plan 2e Task 6), with the
        // sandbox in place for its vetting.
        let every = std::time::Duration::from_secs(update_check_hours * 3600);
        crate::courses::updates::spawn(state.clone(), every);
        println!("Training server is listening on {bound}");
        if !origins.is_empty() {
            println!("Public origins: {}", origins.join(", "));
        }
        // The peer address feeds the client-IP rule and the login limiter.
        let service = app(state).into_make_service_with_connect_info::<SocketAddr>();
        axum::serve(listener, service).await?;
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn serve_args(args: &[&str]) -> ServeArgs {
        #[derive(clap::Parser)]
        struct P {
            #[command(flatten)]
            serve: ServeArgs,
        }
        let mut argv = vec!["serve"];
        argv.extend_from_slice(args);
        <P as clap::Parser>::try_parse_from(argv).unwrap().serve
    }

    /// `--facilitator-course-scope`: `all` unless given (Alex Q1), and
    /// both values parse into the server's course policy.
    #[test]
    fn facilitator_course_scope_flag() {
        use crate::courses::policy::FacilitatorScope;
        let data = tempfile::tempdir().unwrap();
        for (args, want) in [
            (&[][..], FacilitatorScope::All),
            (
                &["--facilitator-course-scope", "all"][..],
                FacilitatorScope::All,
            ),
            (
                &["--facilitator-course-scope", "own"][..],
                FacilitatorScope::Own,
            ),
        ] {
            let c = ServerConfig::load(data.path(), serve_args(args)).unwrap();
            assert_eq!(c.facilitator_course_scope, want, "{args:?}");
        }
        #[derive(clap::Parser, Debug)]
        struct P {
            #[command(flatten)]
            serve: ServeArgs,
        }
        let bad = ["serve", "--facilitator-course-scope", "some"];
        assert!(<P as clap::Parser>::try_parse_from(bad).is_err());
    }

    /// Capacity is one setting each: the flag, else its variable, else the
    /// sandbox's default; a bad value is refused, naming where it came from.
    #[test]
    fn sandbox_capacity_flags_fall_back_to_the_environment() {
        let base = ["--sandbox-runtime", "rt", "--sandbox-scratch", "scratch"];
        let no_env = |_: &str| None;
        assert_eq!(serve_args(&[]).sandbox_flags_with(no_env).unwrap(), None);
        let f = serve_args(&base)
            .sandbox_flags_with(no_env)
            .unwrap()
            .unwrap();
        assert_eq!(
            (
                f.slots,
                f.slot_memory_mb,
                f.slot_scratch_mb,
                f.selftest_every
            ),
            (None, None, None, None)
        );
        let env = |k: &str| match k {
            ENV_SLOTS => Some("8".to_string()),
            ENV_SLOT_MEMORY_MB => Some(" 512 ".to_string()),
            ENV_SLOT_SCRATCH_MB => Some("32".to_string()),
            _ => None,
        };
        let f = serve_args(&base).sandbox_flags_with(env).unwrap().unwrap();
        assert_eq!(
            (f.slots, f.slot_memory_mb, f.slot_scratch_mb),
            (Some(8), Some(512), Some(32))
        );
        // A flag wins over its variable.
        let mut args = base.to_vec();
        args.extend([
            "--sandbox-slots",
            "2",
            "--sandbox-slot-memory-mb",
            "128",
            "--sandbox-selftest-secs",
            "5",
        ]);
        let f = serve_args(&args).sandbox_flags_with(env).unwrap().unwrap();
        assert_eq!(
            (
                f.slots,
                f.slot_memory_mb,
                f.slot_scratch_mb,
                f.selftest_every
            ),
            (
                Some(2),
                Some(128),
                Some(32),
                Some(std::time::Duration::from_secs(5))
            )
        );
        let bad = |k: &str| (k == ENV_SLOTS).then(|| "eight".to_string());
        let e = serve_args(&base).sandbox_flags_with(bad).unwrap_err();
        assert_eq!(
            e.to_string(),
            "TRAINER_SANDBOX_SLOTS is \"eight\", not a whole number"
        );
        let zero = |k: &str| (k == ENV_SLOTS).then(|| "0".to_string());
        let e = serve_args(&base).sandbox_flags_with(zero).unwrap_err();
        assert_eq!(
            e.to_string(),
            "TRAINER_SANDBOX_SLOTS is 0; it must be from 1 to 64"
        );
        let mut args = base.to_vec();
        args.extend(["--sandbox-slot-scratch-mb", "8"]);
        let e = serve_args(&args).sandbox_flags_with(no_env).unwrap_err();
        assert_eq!(
            e.to_string(),
            "--sandbox-slot-scratch-mb is 8; it must be from 16 to 1024"
        );
        let mut args = base.to_vec();
        args.extend(["--sandbox-selftest-secs", "0"]);
        assert!(serve_args(&args).sandbox_flags_with(no_env).is_err());
    }

    #[test]
    fn run_log_rate_limits_refusals_only() {
        let lines = Arc::new(Mutex::new(Vec::<String>::new()));
        let sink: LogSink = {
            let lines = lines.clone();
            Arc::new(move |l| lines.lock().unwrap().push(l))
        };
        let log = RunLog::default();
        let t0 = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000);
        let at = |s| t0 + std::time::Duration::from_secs(s);
        let ms = std::time::Duration::from_millis(7);
        for s in 0..5 {
            log.record(&sink, at(s), "u", "m/l", "check", ms, ms, "quota", true);
            log.record(&sink, at(s), "u", "m/l", "check", ms, ms, "ok", false);
        }
        // Another user, and another outcome, have their own windows.
        log.record(&sink, at(5), "v", "m/l", "run", ms, ms, "quota", true);
        log.record(&sink, at(5), "u", "m/l", "run", ms, ms, "inflight", true);
        log.record(&sink, at(60), "u", "m/l", "check", ms, ms, "quota", true);
        log.record(&sink, at(61), "u", "m/l", "check", ms, ms, "quota", true);
        let got = lines.lock().unwrap().clone();
        let quota_u: Vec<&String> = got
            .iter()
            .filter(|l| l.contains("user u ") && l.contains("outcome quota"))
            .collect();
        assert_eq!(quota_u.len(), 2, "{got:?}");
        assert!(quota_u[0].ends_with("outcome quota"), "{got:?}");
        assert!(
            quota_u[1].ends_with("outcome quota suppressed 4"),
            "{got:?}"
        );
        assert_eq!(got.iter().filter(|l| l.ends_with("outcome ok")).count(), 5);
        assert!(got.iter().any(|l| l.contains("user v ")));
        assert!(got.iter().any(|l| l.ends_with("outcome inflight")));
        assert_eq!(got.len(), 2 + 5 + 2, "{got:?}");
    }

    fn run_collect(
        inputs: &[&str],
        attempts: usize,
    ) -> (anyhow::Result<String>, Vec<String>, Vec<String>) {
        let mut it = inputs.iter().map(|s| s.to_string());
        let mut prompts = Vec::new();
        let mut said = Vec::new();
        let r = collect_password(
            "alex",
            attempts,
            &mut |p| {
                prompts.push(p.to_string());
                it.next().ok_or_else(|| anyhow!("out of input"))
            },
            &mut |m| said.push(m.to_string()),
        );
        (r, prompts, said)
    }

    #[test]
    fn password_rules_failure_is_reported_before_any_repeat_prompt() {
        let (r, prompts, said) = run_collect(&["short", "short", "short"], 1);
        assert!(r.is_err());
        assert_eq!(prompts, vec!["New admin password: "]);
        assert!(said[0].starts_with("Password: at least 12"));
        assert!(said[1].contains("at least 12 characters"));
    }

    #[test]
    fn password_retry_after_failure_succeeds() {
        let good = "correct horse battery";
        let (r, prompts, _) = run_collect(&["short", good, good], 3);
        assert_eq!(r.unwrap(), good);
        assert_eq!(prompts.len(), 3);
    }

    #[test]
    fn password_mismatch_restarts_the_attempt() {
        let good = "correct horse battery";
        let (r, _, said) = run_collect(&[good, "other other other", good, good], 3);
        assert_eq!(r.unwrap(), good);
        assert!(said.iter().any(|m| m.contains("do not match")));
    }

    #[test]
    fn password_attempts_are_limited_to_three_with_the_last_reason() {
        let (r, prompts, _) = run_collect(&["a", "b", "c", "unused"], 3);
        assert_eq!(prompts.len(), 3);
        assert!(r
            .unwrap_err()
            .to_string()
            .contains("at least 12 characters"));
    }

    #[test]
    fn password_stdin_fails_fast_with_the_reason() {
        let e = stdin_password("short\n", "alex").unwrap_err().to_string();
        assert!(e.contains("at least 12 characters"));
        assert_eq!(
            stdin_password("correct horse battery\r\n", "alex").unwrap(),
            "correct horse battery"
        );
    }

    #[test]
    fn origins_normalise_default_ports() {
        let o: PublicOrigin = "HTTPS://Trainer.Example.org:443/".parse().unwrap();
        assert_eq!(o.host_header(), "trainer.example.org");
        assert_eq!(o.origin(), "https://trainer.example.org");
        let o: PublicOrigin = "http://192.168.1.22:8747".parse().unwrap();
        assert_eq!(o.host_header(), "192.168.1.22:8747");
        let o: PublicOrigin = "http://[::1]:8080".parse().unwrap();
        assert_eq!(o.origin(), "http://[::1]:8080");
        let o: PublicOrigin = "http://[0:0::1]:8080".parse().unwrap();
        assert_eq!(o.origin(), "http://[::1]:8080");
        let o: PublicOrigin = "http://[FD00::A]".parse().unwrap();
        assert_eq!(o.host_header(), "[fd00::a]");
    }

    #[test]
    fn origins_reject_extras() {
        for bad in [
            "http://u:p@host",
            "http://host/x",
            "http://host?x",
            "http://host#x",
            "ftp://host",
            "host:80",
            "http://host:0",
            "http://host:99999",
            "http://host:",
            "http://",
            "http://[::1",
            "http://a]b",
            "http://a:b:c",
            "http://a[b",
        ] {
            assert!(bad.parse::<PublicOrigin>().is_err(), "{bad}");
        }
    }

    #[test]
    fn ipnet_ranges() {
        let n: IpNet = "10.0.0.0/8".parse().unwrap();
        assert!(n.contains("10.200.1.1".parse().unwrap()));
        assert!(!n.contains("11.0.0.1".parse().unwrap()));
        assert!(n.contains("::ffff:10.1.2.3".parse().unwrap()));
        let all: IpNet = "0.0.0.0/0".parse().unwrap();
        assert!(all.contains("8.8.8.8".parse().unwrap()));
        let v6: IpNet = "fd00::/8".parse().unwrap();
        assert!(v6.contains("fd12::1".parse().unwrap()));
        assert!(!v6.contains("10.0.0.1".parse().unwrap()));
        let mapped: IpNet = "::ffff:172.18.0.0/112".parse().unwrap();
        assert!(mapped.contains("172.18.3.4".parse().unwrap()));
        assert!(mapped.contains("::ffff:172.18.3.4".parse().unwrap()));
        assert!(!mapped.contains("172.19.0.1".parse().unwrap()));
        let host: IpNet = "::ffff:10.0.0.1".parse().unwrap();
        assert_eq!((host.addr, host.prefix), ("10.0.0.1".parse().unwrap(), 32));
        assert!("::ffff:10.0.0.0/95".parse::<IpNet>().is_err());
        let one: IpNet = "::1".parse().unwrap();
        assert_eq!(one.prefix, 128);
        for bad in [
            "10.0.0.0/33",
            "fd00::/129",
            "nope",
            "10.0.0.0/",
            "10.0.0.0/+8",
        ] {
            assert!(bad.parse::<IpNet>().is_err(), "{bad}");
        }
    }
}
