//! The event lifecycle (Plan 2d, Alex Q3): the only place a transition
//! is decided, and the clock read back from the log.
//!
//! `draft → lobby → running ⇄ paused`, `running | paused → revealed`,
//! `revealed → closed`, and an abort to `closed` from anything before the
//! reveal. Nothing leaves `closed`, and nothing goes back from `revealed`.

use serde::{Deserialize, Serialize};

use super::{LogKind, LogRow};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EventState {
    Draft,
    Lobby,
    Running,
    Paused,
    Revealed,
    Closed,
}

impl EventState {
    pub const ALL: [EventState; 6] = [
        EventState::Draft,
        EventState::Lobby,
        EventState::Running,
        EventState::Paused,
        EventState::Revealed,
        EventState::Closed,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            EventState::Draft => "draft",
            EventState::Lobby => "lobby",
            EventState::Running => "running",
            EventState::Paused => "paused",
            EventState::Revealed => "revealed",
            EventState::Closed => "closed",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|st| st.as_str() == s)
    }

    /// Lobby, running, paused or revealed: the states in which a member
    /// acts for their table, and in which a person may be in only one event.
    pub fn is_live(self) -> bool {
        matches!(
            self,
            EventState::Lobby | EventState::Running | EventState::Paused | EventState::Revealed
        )
    }

    /// Before the reveal: the facilitator may still change the roster.
    pub fn before_reveal(self) -> bool {
        matches!(
            self,
            EventState::Draft | EventState::Lobby | EventState::Running | EventState::Paused
        )
    }
}

/// Whether an event may move from `from` to `to`; the error is why not.
pub fn transition(from: EventState, to: EventState) -> Result<(), &'static str> {
    use EventState::*;
    match (from, to) {
        (Closed, _) => Err("Nothing leaves a closed event"),
        (Revealed, Closed) => Ok(()),
        (Revealed, _) => Err("A revealed event can only be closed"),
        (a, b) if a == b => Err("The event is already in that state"),
        (Draft, Lobby)
        | (Lobby, Running)
        | (Running, Paused)
        | (Paused, Running)
        | (Running | Paused, Revealed)
        | (Draft | Lobby | Running | Paused, Closed) => Ok(()),
        (_, Revealed) => Err("An event can only be revealed once it has run"),
        (_, Draft) => Err("An event can't go back to draft"),
        _ => Err("The event can't move to that state from here"),
    }
}

/// The `(at, from, to)` of each transition in `log`, in log order.
pub(super) fn transitions(
    log: &[LogRow],
) -> impl Iterator<Item = (i64, EventState, EventState)> + '_ {
    log.iter()
        .filter(|r| r.kind == LogKind::Transition)
        .filter_map(|r| {
            let state = |k: &str| {
                r.data
                    .get(k)
                    .and_then(|v| v.as_str())
                    .and_then(EventState::parse)
            };
            Some((r.at, state("from")?, state("to")?))
        })
}

/// Seconds the event has spent `running` up to `now`: the sum of its
/// running intervals, so paused time doesn't count.
pub fn elapsed(log: &[LogRow], now: i64) -> i64 {
    running_until(transitions(log), now)
}

/// Seconds the event spent `running` from `from` to `to` (the transitions
/// in `log` order): paused time in between doesn't count. Zero when `to`
/// isn't after `from`.
pub fn running_between(log: &[LogRow], from: i64, to: i64) -> i64 {
    let until = |t: i64| running_until(transitions(log).filter(|(at, ..)| *at <= t), t);
    (until(to) - until(from)).max(0)
}

/// The running seconds of `transitions` up to `now`.
fn running_until(
    transitions: impl Iterator<Item = (i64, EventState, EventState)>,
    now: i64,
) -> i64 {
    let mut total = 0;
    let mut since = None;
    for (at, _, to) in transitions {
        match (to, since) {
            (EventState::Running, None) => since = Some(at),
            (EventState::Running, Some(_)) => {}
            (_, Some(start)) => {
                total += (at - start).max(0);
                since = None;
            }
            (_, None) => {}
        }
    }
    if let Some(start) = since {
        total += (now - start).max(0);
    }
    total
}

/// When the event first started running, was revealed and was closed.
pub fn scoring_window(log: &[LogRow]) -> (Option<i64>, Option<i64>, Option<i64>) {
    let first = |want: EventState| {
        transitions(log)
            .find(|(_, _, to)| *to == want)
            .map(|(at, _, _)| at)
    };
    (
        first(EventState::Running),
        first(EventState::Revealed),
        first(EventState::Closed),
    )
}
