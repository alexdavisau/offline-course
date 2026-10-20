//! Wrong answers and hint unlocking (Plan 2d, Alex Q4): a lesson's hint
//! opens for a table once it has made `hint_unlock_after` wrong answers on
//! that lesson. A wrong answer is a failed, non-blank `attempt` the server
//! itself recorded under the table's id, on that lesson, inside the
//! lesson's scoring window. The scorer (Task 5) counts with the same rule.
//!
//! Pure: the caller reads the table's events by its exact learner id
//! (never through an identity set, P3) and the event's log.

use serde::Serialize;

use super::state::scoring_window;
use super::LogRow;
use crate::progress::{Event, EventKind};

/// The part of an event in which a lesson's attempts count, `[from, to)`
/// in Unix seconds: a play lesson's from the first `running` to the
/// reveal (or the close, for an event aborted before its reveal), a gated
/// lesson's from the reveal to the close. No `from`: nothing counts yet.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Window {
    pub from: Option<i64>,
    pub to: Option<i64>,
}

impl Window {
    /// The window for a play lesson (`gated` false) or a gated one, from
    /// the log rows this binary can read.
    pub fn for_lesson(log: &[LogRow], gated: bool) -> Window {
        let (running, revealed, closed) = scoring_window(log);
        if gated {
            Window {
                from: revealed,
                to: closed,
            }
        } else {
            Window {
                from: running,
                to: revealed.or(closed),
            }
        }
    }

    pub fn contains(&self, at: i64) -> bool {
        self.from.is_some_and(|f| at >= f) && self.to.is_none_or(|t| at < t)
    }
}

/// Whether `e` is a wrong answer on `lesson_id` that counts: a failed,
/// non-blank attempt recorded by `server_device`, inside `w`, that wasn't
/// the server's fault (a run that couldn't be set up, M7). An attempt
/// with no `blank` field (written before it existed) counts.
pub fn is_wrong_answer(e: &Event, lesson_id: &str, w: Window, server_device: &str) -> bool {
    e.kind == EventKind::Attempt
        && e.lesson_id == lesson_id
        && e.device_id == server_device
        && w.contains(e.at)
        && e.detail.get("passed").and_then(|v| v.as_bool()) == Some(false)
        && e.detail.get("blank").and_then(|v| v.as_bool()) != Some(true)
        && e.detail.get("fault").and_then(|v| v.as_bool()) != Some(true)
}

/// How many of `events` are wrong answers on `lesson_id` that count.
pub fn wrong_answers(events: &[Event], lesson_id: &str, w: Window, server_device: &str) -> usize {
    events
        .iter()
        .filter(|e| is_wrong_answer(e, lesson_id, w, server_device))
        .count()
}

/// Whether the table has opened the lesson's hint before (server-recorded).
pub fn hint_opened(events: &[Event], lesson_id: &str, server_device: &str) -> bool {
    events.iter().any(|e| {
        e.kind == EventKind::Hinted && e.lesson_id == lesson_id && e.device_id == server_device
    })
}

/// What a member's lesson JSON says about its hint, in place of the hint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct HintStatus {
    /// The lesson has a `## Hint`.
    pub exists: bool,
    /// `wrong` has reached `unlocks_after`.
    pub unlocked: bool,
    /// The table's wrong answers on the lesson so far.
    pub wrong: usize,
    pub unlocks_after: u8,
}

impl HintStatus {
    pub fn new(exists: bool, wrong: usize, unlocks_after: u8) -> Self {
        HintStatus {
            exists,
            unlocked: wrong >= usize::from(unlocks_after),
            wrong,
            unlocks_after,
        }
    }
}

/// The 423 a member gets for a hint that hasn't opened yet.
pub fn hint_locked(unlocks_after: u8, wrong: usize) -> String {
    let answers = if unlocks_after == 1 {
        "answer"
    } else {
        "answers"
    };
    format!("The hint opens after {unlocks_after} wrong {answers} ({wrong} so far)")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn attempt(at: i64, detail: serde_json::Value) -> Event {
        Event {
            event_id: format!("e{at}"),
            learner_id: "team:t".into(),
            device_id: "server".into(),
            module_id: "m".into(),
            module_version: "1".into(),
            lesson_id: "m/a".into(),
            kind: EventKind::Attempt,
            detail,
            at,
        }
    }

    #[test]
    fn only_counted_wrong_answers() {
        let w = Window {
            from: Some(10),
            to: Some(20),
        };
        let wrong = json!({"passed": false, "blank": false});
        let mut other_device = attempt(12, wrong.clone());
        other_device.device_id = "laptop".into();
        let mut other_lesson = attempt(12, wrong.clone());
        other_lesson.lesson_id = "m/b".into();
        let events = [
            attempt(10, wrong.clone()),
            attempt(19, json!({"passed": false})),
            attempt(9, wrong.clone()),
            attempt(20, wrong.clone()),
            attempt(12, json!({"passed": false, "blank": true})),
            attempt(12, json!({"passed": false, "blank": false, "fault": true})),
            attempt(12, json!({"passed": true, "blank": false})),
            other_device,
            other_lesson,
        ];
        assert_eq!(wrong_answers(&events, "m/a", w, "server"), 2);
        assert_eq!(
            wrong_answers(&events, "m/a", Window::default(), "server"),
            0
        );
    }

    #[test]
    fn hint_status_and_message() {
        assert!(HintStatus::new(true, 0, 0).unlocked);
        assert!(!HintStatus::new(true, 1, 2).unlocked);
        assert!(HintStatus::new(true, 2, 2).unlocked);
        assert_eq!(
            hint_locked(2, 1),
            "The hint opens after 2 wrong answers (1 so far)"
        );
        assert_eq!(
            hint_locked(1, 0),
            "The hint opens after 1 wrong answer (0 so far)"
        );
    }
}
