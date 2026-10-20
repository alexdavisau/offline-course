//! Forgotten events close themselves (Plan 2d final review M2). A live
//! event (lobby, running, paused or revealed) that nobody has opened,
//! started or resumed for [`AUTO_CLOSE_SECS`] is closed: an abort before
//! the reveal, an ordinary close after it (its final board is kept on the
//! first read that scores it, as for any close). Its members are then
//! themselves again, free to practise or join another event.
//!
//! Nothing runs in the background: the store checks on its own read and
//! write paths ([`EventStore::close_idle_if_due`]), by its own clock (P9),
//! and only queries when the earliest live event is due or a write may
//! have changed what is live.

use std::sync::atomic::Ordering;

use rusqlite::{params, TransactionBehavior};

use super::{record, EventResult, EventState, EventStore, LogKind, Record};

/// How long a live event stays open after it was last opened, started or
/// resumed (or made, if it never was).
pub const AUTO_CLOSE_SECS: i64 = 24 * 3600;

/// The `actor_user_id` of an automatic close: no person did it.
pub const AUTO_CLOSE_ACTOR: &str = "system:auto-close";

/// When each live event was last opened, started or resumed (the time of
/// its last move to `lobby` or `running`), else when it was made. The
/// columns are the event's id, title, state and that time.
pub(super) const LIVE_SINCE: &str = "SELECT e.id, e.title, e.state, \
     COALESCE((SELECT MAX(l.at) FROM em_log l WHERE l.event_id = e.id \
         AND l.kind = 'transition' \
         AND json_extract(l.data_json, '$.to') IN ('lobby', 'running')), e.created_at) \
     FROM em_events e \
     WHERE e.state IN ('lobby', 'running', 'paused', 'revealed')";

/// One event closed for being left live.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutoClosed {
    pub id: String,
    pub title: String,
    /// The state it was closed from.
    pub from: EventState,
    /// When it was last opened, started or resumed.
    pub live_since: i64,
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

    /// Closes every live event last opened, started or resumed (or made)
    /// [`AUTO_CLOSE_SECS`] or more ago, by the store's clock: each gets a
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
                    stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?;
                rows.collect::<Result<_, _>>()?
            };
            let mut closed = Vec::new();
            let mut next = i64::MAX;
            for (id, title, state, since) in live {
                let due = since.saturating_add(AUTO_CLOSE_SECS);
                let Some(from) = EventState::parse(&state) else {
                    continue;
                };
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
                            "live_since": since,
                        }),
                    },
                )?;
                closed.push(AutoClosed {
                    id,
                    title,
                    from,
                    live_since: since,
                });
            }
            tx.commit()?;
            self.next_auto_close.store(next, Ordering::SeqCst);
            closed
        };
        for c in &closed {
            self.audit(format!(
                "event: action auto_close event {} from {} live since {} (no start or resume for {} h)",
                c.id,
                c.from.as_str(),
                c.live_since,
                AUTO_CLOSE_SECS / 3600
            ));
        }
        Ok(closed)
    }

    /// A write may have opened, started or resumed an event: look again on
    /// the next read.
    pub(super) fn auto_close_unknown(&self) {
        self.next_auto_close.store(0, Ordering::SeqCst);
    }
}
