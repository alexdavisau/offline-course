//! Who is at their screen (Plan 2d Task 7): a member counts as active
//! while their status poll came in the last [`ACTIVE_SECS`] seconds. Held
//! in memory only, `event → user → last poll`, behind a mutex, and never
//! written to the database, so a poll costs no write. Entries older than
//! the active window are swept at most once every [`SWEEP_SECS`], on the
//! next poll after that, so the map holds only the people polling now.
//!
//! Every method takes `now` (Unix seconds) from the caller's clock, so a
//! test can drive it with an injected one.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

/// A member is active while their last status poll is at most this many
/// seconds old.
pub const ACTIVE_SECS: i64 = 30;
/// How often stale entries are swept, at most.
pub const SWEEP_SECS: i64 = 60;

#[derive(Default)]
pub struct Presence {
    inner: Mutex<Inner>,
}

#[derive(Default)]
struct Inner {
    /// Event id → user id → the Unix second of their last poll.
    seen: HashMap<String, HashMap<String, i64>>,
    swept_at: Option<i64>,
}

impl Presence {
    pub fn new() -> Self {
        Self::default()
    }

    fn inner(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// `user` polled `event`'s status at `now`. Sweeps stale entries when
    /// the last sweep is [`SWEEP_SECS`] old.
    pub fn seen(&self, event: &str, user: &str, now: i64) {
        let mut inner = self.inner();
        let last = inner
            .seen
            .entry(event.to_string())
            .or_default()
            .entry(user.to_string())
            .or_insert(now);
        *last = (*last).max(now);
        if inner.swept_at.is_none_or(|at| now - at >= SWEEP_SECS) {
            sweep(&mut inner, now);
        }
    }

    /// The users of `event` active at `now`.
    pub fn active(&self, event: &str, now: i64) -> HashSet<String> {
        self.inner()
            .seen
            .get(event)
            .map(|users| {
                users
                    .iter()
                    .filter(|(_, at)| is_recent(**at, now))
                    .map(|(u, _)| u.clone())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Drops every entry no longer active at `now`.
    pub fn sweep(&self, now: i64) {
        sweep(&mut self.inner(), now);
    }

    /// How many entries the map holds, for tests of the sweep.
    pub fn len(&self) -> usize {
        self.inner().seen.values().map(HashMap::len).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

fn is_recent(at: i64, now: i64) -> bool {
    now - at <= ACTIVE_SECS
}

fn sweep(inner: &mut Inner, now: i64) {
    for users in inner.seen.values_mut() {
        users.retain(|_, at| is_recent(*at, now));
    }
    inner.seen.retain(|_, users| !users.is_empty());
    inner.swept_at = Some(now);
}
