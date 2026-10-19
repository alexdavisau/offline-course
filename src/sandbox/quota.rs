//! Per-user run quotas (Plan 2c Q6), keyed on the user id, in memory:
//! - one run in flight per user: a second gets [`STILL_GOING`];
//! - a token bucket of [`BURST`] runs, refilled one every
//!   [`REFILL_EVERY`] (20 a minute). A check counts as one run, however
//!   many goals it has, and so does each Run.
//!
//! Time comes from the caller (the server's injected clock), as in the
//! login rate limiter, so tests can move it.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

/// Runs a user may start back to back.
pub const BURST: u32 = 10;
/// One more run is allowed this often, up to [`BURST`].
pub const REFILL_EVERY: Duration = Duration::from_secs(3);
/// What a user sees while their last run is still going.
pub const STILL_GOING: &str = "Your last run is still going";
/// The `Retry-After` for [`STILL_GOING`]: the plan sets none; a run may
/// end any moment, so the page may try again after a second.
pub const STILL_GOING_RETRY: Duration = Duration::from_secs(1);
/// Users with a full bucket and nothing running are forgotten this often.
const SWEEP_EVERY: Duration = Duration::from_secs(60);

/// Why a user's run was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuotaRefusal {
    /// The user already has a run in flight.
    StillGoing,
    /// The bucket is empty; one more run is allowed after `retry_after`.
    TooMany { retry_after: Duration },
}

impl QuotaRefusal {
    pub fn retry_after(&self) -> Duration {
        match self {
            QuotaRefusal::StillGoing => STILL_GOING_RETRY,
            QuotaRefusal::TooMany { retry_after } => *retry_after,
        }
    }

    /// The learner-readable reason.
    pub fn message(&self) -> String {
        match self {
            QuotaRefusal::StillGoing => STILL_GOING.to_string(),
            QuotaRefusal::TooMany { .. } => format!(
                "That's a lot of runs in a short time — try again in {} seconds",
                whole_secs(self.retry_after())
            ),
        }
    }
}

/// Whole seconds, rounded up, never 0: what `Retry-After` says.
pub fn whole_secs(d: Duration) -> u64 {
    (d.as_secs() + u64::from(d.subsec_nanos() > 0)).max(1)
}

struct Bucket {
    tokens: u32,
    /// When the last token was added (or the bucket was last full).
    refilled_at: SystemTime,
    in_flight: bool,
}

impl Bucket {
    /// Adds the tokens earned since `refilled_at`. A clock that went back
    /// restarts the wait from now rather than locking the user out.
    fn refill(&mut self, now: SystemTime) {
        let Ok(since) = now.duration_since(self.refilled_at) else {
            self.refilled_at = now;
            return;
        };
        if self.tokens >= BURST {
            self.refilled_at = now;
            return;
        }
        let earned = since.as_nanos() / REFILL_EVERY.as_nanos();
        if earned == 0 {
            return;
        }
        let earned = u32::try_from(earned).unwrap_or(u32::MAX);
        self.tokens = self.tokens.saturating_add(earned).min(BURST);
        self.refilled_at = if self.tokens == BURST {
            now
        } else {
            self.refilled_at + REFILL_EVERY * earned
        };
    }

    fn wait(&self, now: SystemTime) -> Duration {
        let since = now.duration_since(self.refilled_at).unwrap_or_default();
        REFILL_EVERY.saturating_sub(since)
    }
}

#[derive(Default)]
struct Inner {
    users: HashMap<String, Bucket>,
    last_sweep: Option<SystemTime>,
}

impl Inner {
    fn sweep(&mut self, now: SystemTime) {
        let due = self.last_sweep.is_none_or(|t| {
            now.duration_since(t)
                .map_or(true, |since| since >= SWEEP_EVERY)
        });
        if !due {
            return;
        }
        self.last_sweep = Some(now);
        self.users.retain(|_, b| {
            b.refill(now);
            b.in_flight || b.tokens < BURST
        });
    }
}

/// Every user's bucket and in-flight mark.
#[derive(Default)]
pub struct Quotas {
    inner: Mutex<Inner>,
}

impl Quotas {
    pub fn new() -> Self {
        Self::default()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Starts a run for `user`: refused while they have one in flight or
    /// their bucket is empty; otherwise takes a token and marks them in
    /// flight until the returned [`Admitted`] is dropped.
    pub fn admit(self: &Arc<Self>, user: &str, now: SystemTime) -> Result<Admitted, QuotaRefusal> {
        let mut inner = self.lock();
        inner.sweep(now);
        let b = inner.users.entry(user.to_string()).or_insert(Bucket {
            tokens: BURST,
            refilled_at: now,
            in_flight: false,
        });
        if b.in_flight {
            return Err(QuotaRefusal::StillGoing);
        }
        b.refill(now);
        if b.tokens == 0 {
            return Err(QuotaRefusal::TooMany {
                retry_after: b.wait(now),
            });
        }
        if b.tokens == BURST {
            // The refill clock starts with the first token spent.
            b.refilled_at = now;
        }
        b.tokens -= 1;
        b.in_flight = true;
        Ok(Admitted {
            quotas: self.clone(),
            user: user.to_string(),
        })
    }
}

impl Quotas {
    /// Whether [`Quotas::admit`] would refuse `user` now, without taking a
    /// token or marking them in flight: so a request that would be refused
    /// is refused before anything is read for it. `admit` still decides.
    pub fn would_refuse(&self, user: &str, now: SystemTime) -> Option<QuotaRefusal> {
        let mut inner = self.lock();
        let b = inner.users.get_mut(user)?;
        if b.in_flight {
            return Some(QuotaRefusal::StillGoing);
        }
        b.refill(now);
        (b.tokens == 0).then(|| QuotaRefusal::TooMany {
            retry_after: b.wait(now),
        })
    }
}

/// A user's run in flight; dropping it ends the run for the quota.
pub struct Admitted {
    quotas: Arc<Quotas>,
    user: String,
}

impl Admitted {
    /// Gives the token back: the run never started, through no fault of
    /// the user's (every slot was busy).
    pub fn refund(&self) {
        if let Some(b) = self.quotas.lock().users.get_mut(&self.user) {
            b.tokens = (b.tokens + 1).min(BURST);
        }
    }
}

impl Drop for Admitted {
    fn drop(&mut self) {
        if let Some(b) = self.quotas.lock().users.get_mut(&self.user) {
            b.in_flight = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(secs: u64) -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000 + secs)
    }

    #[test]
    fn burst_then_one_every_three_seconds() {
        let q = Arc::new(Quotas::new());
        for _ in 0..BURST {
            drop(q.admit("u", at(0)).unwrap());
        }
        assert_eq!(
            q.admit("u", at(0)).err(),
            Some(QuotaRefusal::TooMany {
                retry_after: REFILL_EVERY
            })
        );
        assert_eq!(
            q.admit("u", at(2)).err().map(|r| r.retry_after()),
            Some(Duration::from_secs(1))
        );
        drop(q.admit("u", at(3)).unwrap());
        assert!(q.admit("u", at(3)).is_err());
        // 30 s later the whole burst is back, and no more.
        for _ in 0..BURST {
            drop(q.admit("u", at(33)).unwrap());
        }
        assert!(q.admit("u", at(33)).is_err());
        // Another user has their own bucket.
        drop(q.admit("v", at(33)).unwrap());
    }

    #[test]
    fn would_refuse_agrees_with_admit_and_takes_nothing() {
        let q = Arc::new(Quotas::new());
        assert_eq!(q.would_refuse("u", at(0)), None);
        let a = q.admit("u", at(0)).unwrap();
        assert_eq!(q.would_refuse("u", at(0)), Some(QuotaRefusal::StillGoing));
        drop(a);
        for _ in 1..BURST {
            assert_eq!(q.would_refuse("u", at(0)), None);
            drop(q.admit("u", at(0)).unwrap());
        }
        let Some(QuotaRefusal::TooMany { retry_after }) = q.would_refuse("u", at(0)) else {
            panic!("an empty bucket is refused");
        };
        assert_eq!(retry_after, REFILL_EVERY);
        assert!(matches!(
            q.admit("u", at(0)),
            Err(QuotaRefusal::TooMany { .. })
        ));
        // Asking took no token: one refill later, exactly one run is allowed.
        assert_eq!(q.would_refuse("u", at(3)), None);
        drop(q.admit("u", at(3)).unwrap());
        assert!(q.would_refuse("u", at(3)).is_some());
    }

    #[test]
    fn one_in_flight_and_refunds() {
        let q = Arc::new(Quotas::new());
        let a = q.admit("u", at(0)).unwrap();
        assert_eq!(q.admit("u", at(0)).err(), Some(QuotaRefusal::StillGoing));
        assert_eq!(QuotaRefusal::StillGoing.message(), STILL_GOING);
        a.refund();
        drop(a);
        // The refunded token is back: a full burst still runs.
        for _ in 0..BURST {
            drop(q.admit("u", at(0)).unwrap());
        }
        assert!(q.admit("u", at(0)).is_err());
    }

    #[test]
    fn a_clock_that_goes_back_does_not_lock_out() {
        let q = Arc::new(Quotas::new());
        for _ in 0..BURST {
            drop(q.admit("u", at(100)).unwrap());
        }
        assert!(q.admit("u", at(50)).is_err());
        drop(q.admit("u", at(53)).unwrap());
    }

    #[test]
    fn idle_full_buckets_are_swept() {
        let q = Arc::new(Quotas::new());
        drop(q.admit("u", at(0)).unwrap());
        let held = q.admit("v", at(0)).unwrap();
        drop(q.admit("w", at(0)).unwrap());
        q.lock().sweep(at(120));
        let users: Vec<String> = q.lock().users.keys().cloned().collect();
        assert_eq!(users, ["v"], "only the run in flight is kept");
        drop(held);
    }

    #[test]
    fn retry_after_is_whole_seconds() {
        assert_eq!(whole_secs(Duration::from_millis(1)), 1);
        assert_eq!(whole_secs(Duration::from_millis(2001)), 3);
        assert_eq!(whole_secs(Duration::ZERO), 1);
        let r = QuotaRefusal::TooMany {
            retry_after: Duration::from_millis(2500),
        };
        assert!(r.message().contains("3 seconds"), "{}", r.message());
    }
}
