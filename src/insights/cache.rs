//! The Insights cache (Plan 2g, spec §3.6): one computation for the whole
//! server, served for [`INSIGHTS_CACHE_TTL`] seconds, with single flight.
//!
//! A cached result is served while all three hold:
//! - `now - computed_at < INSIGHTS_CACHE_TTL`, `now` from
//!   `ServerState.clock`;
//! - the module set is the very one it was computed from
//!   (`Weak::ptr_eq`; the cache holds the set weakly, so an old set is freed
//!   once no computation holds it, and a running computation holds it until
//!   `gather_with` returns), so a course activation, update, roll back or
//!   removal (each reloads the library) drops it;
//! - the invalidation generation is unchanged ([`InsightsCache::invalidate`],
//!   for changes that don't reload: assignments, users).
//!
//! The generation and the module set are captured **before** the read
//! (ruling S11): a change made while a computation runs leaves its result
//! stale, so the next request computes again rather than serving, for up
//! to five minutes, numbers that miss the change.
//!
//! **Single flight.** A `tokio::sync::Mutex<()>` is held across each
//! computation, so concurrent callers wait for one result and at most one
//! computation runs at a time. The computation itself is
//! `spawn_blocking(gather → facts)`. An error, or a task that stops, is
//! logged and returned as [`InsightsError::Failed`]; nothing is cached, so
//! a failure is never mistaken for "no data".

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, Weak};

use super::read::{gather_with, ReadStats};
use super::{facts, Facts, INSIGHTS_CACHE_TTL, INSIGHTS_PAGE_ROWS, REFRESH_MIN_GAP};
use crate::accounts::unix_seconds;
use crate::web::{AppState, ModuleSet};

/// Why the cache has no facts to give.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InsightsError {
    /// A refresh started under [`REFRESH_MIN_GAP`] seconds ago; try again
    /// in `retry_after` seconds (at least 1).
    TooSoon { retry_after: i64 },
    /// The read or the computation failed (the cause is logged). Routes
    /// answer 500 with the fixed message.
    Failed,
}

impl std::fmt::Display for InsightsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InsightsError::TooSoon { retry_after } => {
                write!(
                    f,
                    "Insights were refreshed moments ago; try again in {retry_after} s"
                )
            }
            InsightsError::Failed => f.write_str("Insights couldn't be computed"),
        }
    }
}

impl std::error::Error for InsightsError {}

/// The test seam run between pages of a computation's read.
pub type BetweenPages = Arc<dyn Fn() + Send + Sync>;

struct Cached {
    facts: Arc<Facts>,
    computed_at: i64,
    /// The module set the facts were computed from, held weakly so a
    /// course update frees the old set without waiting for the next
    /// Insights request. The pointer comparison in `fresh` is ABA-safe: a
    /// `Weak` keeps the allocation (not the value) alive, so a new set
    /// can't be allocated at this address while the cache holds it.
    modules: Weak<ModuleSet>,
    generation: u64,
}

/// One server's Insights cache (`ServerState.insights`).
pub struct InsightsCache {
    /// Shared with the blocking task, which stores its own result, so a
    /// computation whose caller went away still fills the cache.
    slot: Arc<Mutex<Option<Cached>>>,
    /// Held across a computation (single flight). The blocking task owns
    /// the guard until it finishes, so a caller that goes away mid-way
    /// (a closed tab) never lets a second computation start beside it.
    flight: Arc<tokio::sync::Mutex<()>>,
    generation: AtomicU64,
    computations: AtomicU64,
    /// When the last refresh started.
    last_refresh: Mutex<Option<i64>>,
    /// The last successful read's stats.
    last_stats: Arc<Mutex<Option<ReadStats>>>,
    page_rows: usize,
    between_pages: Option<BetweenPages>,
}

impl Default for InsightsCache {
    fn default() -> Self {
        Self::new()
    }
}

impl InsightsCache {
    pub fn new() -> Self {
        InsightsCache {
            slot: Arc::default(),
            flight: Arc::new(tokio::sync::Mutex::new(())),
            generation: AtomicU64::new(0),
            computations: AtomicU64::new(0),
            last_refresh: Mutex::new(None),
            last_stats: Arc::default(),
            page_rows: INSIGHTS_PAGE_ROWS,
            between_pages: None,
        }
    }

    /// A cache whose reads use pages of `page_rows` and call
    /// `between_pages` between them. Tests and the bench only.
    #[doc(hidden)]
    pub fn with_pages(page_rows: usize, between_pages: Option<BetweenPages>) -> Self {
        InsightsCache {
            page_rows,
            between_pages,
            ..Self::new()
        }
    }

    /// The facts, from the cache while they are fresh, else computed
    /// (once, however many callers ask at the same time).
    pub async fn get(&self, state: &AppState) -> Result<Arc<Facts>, InsightsError> {
        if let Some(f) = self.fresh(state) {
            return Ok(f);
        }
        let one = self.flight.clone().lock_owned().await;
        // Another caller may have computed while this one waited.
        if let Some(f) = self.fresh(state) {
            return Ok(f);
        }
        self.compute(state, one).await
    }

    /// Computes the facts now, whatever the cache holds, unless a refresh
    /// started under [`REFRESH_MIN_GAP`] seconds ago
    /// ([`InsightsError::TooSoon`]).
    pub async fn refresh(&self, state: &AppState) -> Result<Arc<Facts>, InsightsError> {
        let now = now(state)?;
        {
            let mut last = lock(&self.last_refresh);
            if let Some(at) = *last {
                let since = now.saturating_sub(at);
                if since < REFRESH_MIN_GAP {
                    return Err(InsightsError::TooSoon {
                        retry_after: (REFRESH_MIN_GAP - since).max(1),
                    });
                }
            }
            *last = Some(now);
        }
        let one = self.flight.clone().lock_owned().await;
        self.compute(state, one).await
    }

    /// Drops the cached facts at the next [`get`](Self::get): a change
    /// the module set's pointer doesn't show (an assignment, a user).
    /// Safe during a computation: its result is stored as already stale.
    pub fn invalidate(&self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
    }

    /// Computations started so far (a test seam, like `history_reads`).
    #[doc(hidden)]
    pub fn computations(&self) -> u64 {
        self.computations.load(Ordering::SeqCst)
    }

    /// The last successful computation's read stats (the bench).
    #[doc(hidden)]
    pub fn last_stats(&self) -> Option<ReadStats> {
        *lock(&self.last_stats)
    }

    /// The cached facts, if they are still good for `state` now.
    fn fresh(&self, state: &AppState) -> Option<Arc<Facts>> {
        let now = now(state).ok()?;
        let slot = lock(&self.slot);
        let c = slot.as_ref()?;
        let good = now.saturating_sub(c.computed_at) < INSIGHTS_CACHE_TTL
            && Weak::ptr_eq(&c.modules, &Arc::downgrade(&state.modules.snapshot()))
            && c.generation == self.generation.load(Ordering::SeqCst);
        good.then(|| c.facts.clone())
    }

    /// One computation under the flight `one`. The blocking task holds it,
    /// stores the result in the cache itself and only then lets it go, so
    /// a waiting caller finds the result on its re-check, and a computation
    /// whose caller went away (a closed tab) still fills the cache.
    async fn compute(
        &self,
        state: &AppState,
        one: tokio::sync::OwnedMutexGuard<()>,
    ) -> Result<Arc<Facts>, InsightsError> {
        let log = state.server.as_ref().map(|s| s.log.clone());
        let fail = move |why: String| {
            match &log {
                Some(log) => log(format!("insights: {why}")),
                None => eprintln!("trainer: insights: {why}"),
            }
            InsightsError::Failed
        };
        let Ok(now) = now(state) else {
            return Err(fail(
                "there is no server clock (the local app has no Insights)".into(),
            ));
        };
        // Captured before the read (S11); the read uses this same set.
        let generation = self.generation.load(Ordering::SeqCst);
        let modules = state.modules.snapshot();
        self.computations.fetch_add(1, Ordering::SeqCst);
        let st = state.clone();
        let page_rows = self.page_rows;
        let hook = self.between_pages.clone();
        let (slot, last_stats) = (self.slot.clone(), self.last_stats.clone());
        let task_fail = fail.clone();
        let joined = tokio::task::spawn_blocking(move || {
            let mut between = || {
                if let Some(h) = &hook {
                    h()
                }
            };
            let result = match gather_with(&st, modules.clone(), page_rows, &mut between) {
                Ok((input, stats)) => {
                    let facts = Arc::new(facts(&input, now));
                    *lock(&last_stats) = Some(stats);
                    *lock(&slot) = Some(Cached {
                        facts: facts.clone(),
                        computed_at: now,
                        modules: Arc::downgrade(&modules),
                        generation,
                    });
                    Ok(facts)
                }
                Err(e) => Err(task_fail(format!("the computation failed: {e:#}"))),
            };
            drop(one);
            result
        })
        .await;
        match joined {
            Ok(result) => result,
            Err(e) => Err(fail(format!("the computation stopped: {e}"))),
        }
    }
}

/// The server's clock now (Unix seconds); the local role has none.
fn now(state: &AppState) -> Result<i64, InsightsError> {
    state
        .server
        .as_ref()
        .map(|s| unix_seconds(s.clock.now()))
        .ok_or(InsightsError::Failed)
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
