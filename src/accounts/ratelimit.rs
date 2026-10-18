//! The login rate limiter (design §3.11): in memory, keyed separately on
//! `user:<lowercased username>` and `ip:<client ip>`.
//!
//! Failures 1–4 are free. From the 5th, the key is locked for
//! `min(2^(n-5) * 2 s, 15 min)` from that failure. A refused attempt is not
//! a failure and does not extend the lock.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, SystemTime};

/// Failures allowed before the first lock.
const FREE_FAILURES: u32 = 4;
const FIRST_LOCK: Duration = Duration::from_secs(2);
const MAX_LOCK: Duration = Duration::from_secs(15 * 60);
/// An entry with no failure for this long is forgotten.
const IDLE: Duration = Duration::from_secs(60 * 60);
/// Idle entries are swept at most this often.
const SWEEP_EVERY: Duration = Duration::from_secs(60);

struct Entry {
    failures: u32,
    last_failure: SystemTime,
    locked_until: Option<SystemTime>,
}

#[derive(Default)]
struct Inner {
    entries: HashMap<String, Entry>,
    last_sweep: Option<SystemTime>,
}

#[derive(Default)]
pub struct RateLimiter {
    inner: Mutex<Inner>,
}

impl RateLimiter {
    pub fn new() -> Self {
        Self::default()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// `Err(wait)` while `key` is locked; `wait` is the time left.
    pub fn check(&self, key: &str, now: SystemTime) -> Result<(), Duration> {
        let mut inner = self.lock();
        inner.sweep(now);
        match inner.entries.get(key).and_then(|e| e.locked_until) {
            Some(until) if until > now => Err(until.duration_since(now).unwrap_or_default()),
            _ => Ok(()),
        }
    }

    /// Counts a failed attempt against `key`, locking it from the 5th.
    pub fn record_failure(&self, key: &str, now: SystemTime) {
        let mut inner = self.lock();
        inner.sweep(now);
        let entry = inner.entries.entry(key.to_string()).or_insert(Entry {
            failures: 0,
            last_failure: now,
            locked_until: None,
        });
        entry.failures = entry.failures.saturating_add(1);
        entry.last_failure = now;
        if entry.failures > FREE_FAILURES {
            entry.locked_until = Some(now + lock_for(entry.failures));
        }
    }

    /// Forgets `key` (a successful sign-in clears its username).
    pub fn clear(&self, key: &str) {
        self.lock().entries.remove(key);
    }

    /// How many keys are tracked (tests).
    pub fn len(&self) -> usize {
        self.lock().entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl Inner {
    fn sweep(&mut self, now: SystemTime) {
        let due = self
            .last_sweep
            .is_none_or(|t| now.duration_since(t).is_ok_and(|d| d >= SWEEP_EVERY));
        if !due {
            return;
        }
        self.last_sweep = Some(now);
        // The longest lock (15 min) ends well inside the idle hour.
        self.entries.retain(|_, e| {
            now.duration_since(e.last_failure)
                .map_or(true, |d| d < IDLE)
        });
    }
}

/// The lock after the `n`th failure (n ≥ 5): 2 s, 4 s, 8 s … up to 15 min.
fn lock_for(n: u32) -> Duration {
    let doublings = n - FREE_FAILURES - 1;
    if doublings >= 10 {
        return MAX_LOCK;
    }
    (FIRST_LOCK * 2u32.pow(doublings)).min(MAX_LOCK)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lock_doubles_to_fifteen_minutes() {
        assert_eq!(lock_for(5), Duration::from_secs(2));
        assert_eq!(lock_for(6), Duration::from_secs(4));
        assert_eq!(lock_for(9), Duration::from_secs(32));
        assert_eq!(lock_for(14), MAX_LOCK);
        assert_eq!(lock_for(u32::MAX), MAX_LOCK);
    }

    #[test]
    fn refused_check_does_not_extend_and_idle_entries_go() {
        let t0 = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
        let rl = RateLimiter::new();
        for _ in 0..5 {
            assert!(rl.check("k", t0).is_ok());
            rl.record_failure("k", t0);
        }
        assert_eq!(rl.check("k", t0), Err(Duration::from_secs(2)));
        let t1 = t0 + Duration::from_secs(1);
        assert_eq!(rl.check("k", t1), Err(Duration::from_secs(1)));
        assert!(rl.check("k", t0 + Duration::from_secs(2)).is_ok());
        assert!(rl.check("other", t0).is_ok());

        rl.record_failure("other", t0 + Duration::from_secs(30 * 60));
        assert!(rl.check("x", t0 + IDLE).is_ok());
        assert_eq!(rl.len(), 1, "k is idle for an hour; other is not");
    }
}
