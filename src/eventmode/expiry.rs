//! Forgotten events close themselves (Plan 2d final review M2, re-review
//! ruling). The clock is the event's last change: its last transition of
//! any kind (open, Start, Pause, Resume, Reveal), else when it was made. A
//! live event in lobby, running or revealed closes [`AUTO_CLOSE_SECS`]
//! after that; a paused one only after [`PAUSED_AUTO_CLOSE_SECS`], so an
//! event paused overnight is still there to resume in the morning. A close
//! is an abort before the reveal and an ordinary close after it (its final
//! board is kept on the first read that scores it, as for any close). Its
//! members are then themselves again, free to practise or join another
//! event.
//!
//! Nothing runs in the background: the store checks on its own read and
//! write paths ([`EventStore::close_idle_if_due`]), by its own clock (P9),
//! and only queries when the earliest live event is due or a write may
//! have changed what is live.

use std::sync::atomic::Ordering;

use rusqlite::{params, TransactionBehavior};

use super::{record, EventResult, EventState, EventStore, LogKind, Record};

/// How long a live event that isn't paused stays open after its last
/// change (or after it was made, if it never changed).
pub const AUTO_CLOSE_SECS: i64 = 24 * 3600;

/// How long a paused event stays open after its last change: a week.
pub const PAUSED_AUTO_CLOSE_SECS: i64 = 7 * 24 * 3600;

/// How long an event in `state` waits after its last change before it
/// closes itself.
pub fn auto_close_after(state: EventState) -> i64 {
    match state {
        EventState::Paused => PAUSED_AUTO_CLOSE_SECS,
        _ => AUTO_CLOSE_SECS,
    }
}

/// When an event in `state`, last changed at `changed_at`, closes itself.
pub fn auto_close_at(state: EventState, changed_at: i64) -> i64 {
    changed_at.saturating_add(auto_close_after(state))
}

/// The `actor_user_id` of an automatic close: no person did it.
pub const AUTO_CLOSE_ACTOR: &str = "system:auto-close";

/// Every live event: its id, title and state; when it was last opened,
/// started or resumed (its last move to `lobby` or `running`, else when it
/// was made), which the list shows as "Live since"; and its last change
/// (its last transition of any kind, else when it was made), which the
/// auto-close counts from.
pub(super) const LIVE_SINCE: &str = "SELECT e.id, e.title, e.state, \
     COALESCE((SELECT MAX(l.at) FROM em_log l WHERE l.event_id = e.id \
         AND l.kind = 'transition' \
         AND json_extract(l.data_json, '$.to') IN ('lobby', 'running')), e.created_at), \
     COALESCE((SELECT MAX(l.at) FROM em_log l WHERE l.event_id = e.id \
         AND l.kind = 'transition'), e.created_at) \
     FROM em_events e \
     WHERE e.state IN ('lobby', 'running', 'paused', 'revealed')";

/// One event closed for being left live.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutoClosed {
    pub id: String,
    pub title: String,
    /// The state it was closed from.
    pub from: EventState,
    /// Its last change, which the auto-close counted from.
    pub changed_at: i64,
}

impl EventStore {
    /// [`close_idle`](Self::close_idle) when it could find something: the
    /// earliest live event is due, or a write since the last look may have
    /// changed what is live. Every read and write path calls this first.
    pub(super) fn close_idle_if_due(&self) -> EventResult<()> {
        if self.now() < self.next_auto_close.load(Ordering::SeqCst) {
            return Ok(());
        }
        self.close_idle().map(|_| ())
    }

    /// Closes every live event whose last change (or creation) is
    /// [`auto_close_after`] its state or more ago, by the store's clock
    /// ([`AUTO_CLOSE_SECS`], or [`PAUSED_AUTO_CLOSE_SECS`] while paused):
    /// each gets a
    /// `transition` log row to `closed` with `auto: true` and an audit
    /// line. Returns what it closed.
    pub fn close_idle(&self) -> EventResult<Vec<AutoClosed>> {
        let closed = {
            let mut conn = self.conn();
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let now = self.now();
            let live: Vec<(String, String, String, i64)> = {
                let mut stmt = tx.prepare(LIVE_SINCE)?;
                let rows =
                    stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(4)?)))?;
                rows.collect::<Result<_, _>>()?
            };
            let mut closed = Vec::new();
            let mut next = i64::MAX;
            for (id, title, state, changed_at) in live {
                let Some(from) = EventState::parse(&state) else {
                    continue;
                };
                let due = auto_close_at(from, changed_at);
                if now < due {
                    next = next.min(due);
                    continue;
                }
                tx.execute(
                    "UPDATE em_events SET state = ?2 WHERE id = ?1",
                    params![id, EventState::Closed.as_str()],
                )?;
                record(
                    &tx,
                    &Record {
                        event_id: &id,
                        at: now,
                        actor: AUTO_CLOSE_ACTOR,
                        kind: LogKind::Transition,
                        team_id: None,
                        user_id: None,
                        data: serde_json::json!({
                            "from": from.as_str(),
                            "to": EventState::Closed.as_str(),
                            "auto": true,
                            "changed_at": changed_at,
                        }),
                    },
                )?;
                closed.push(AutoClosed {
                    id,
                    title,
                    from,
                    changed_at,
                });
            }
            tx.commit()?;
            self.next_auto_close.store(next, Ordering::SeqCst);
            closed
        };
        for c in &closed {
            self.audit(format!(
                "event: action auto_close event {} from {} last changed {} (no change for {} h)",
                c.id,
                c.from.as_str(),
                c.changed_at,
                auto_close_after(c.from) / 3600
            ));
        }
        Ok(closed)
    }

    /// A write may have changed an event's state: look again on the next
    /// read.
    pub(super) fn auto_close_unknown(&self) {
        self.next_auto_close.store(0, Ordering::SeqCst);
    }
}
