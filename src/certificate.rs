//! Completion certificates (Certificates_Design sections 2 and 3): whether
//! a learner's certificate for a course is earned, when, and how it is
//! worded. Like the game layer nothing is stored: it is all worked out
//! from the learner's events and the loaded module. The rule itself is
//! [`crate::game::course_complete`]; the page is `web/views/certificate.js`.

use std::collections::HashSet;

use crate::game::{course_complete, date_string, local_day};
use crate::module::Module;
use crate::progress::{done_keys, Event, EventKind};

/// The verb phrase in "<name> has <phrase> <title>": the module's
/// `[certificate] phrase`, else "solved" for a case and "completed" for
/// anything else.
pub fn phrase(m: &Module) -> &str {
    match m.certificate.phrase.as_deref() {
        Some(p) => p,
        None if m.kind == "case" => "solved",
        None => "completed",
    }
}

/// The keys of `m`'s lessons with a pass in `events`, at any revision.
fn ever_passed<'a>(events: impl IntoIterator<Item = &'a Event>, m: &Module) -> HashSet<String> {
    let prefix = format!("{}/", m.id);
    events
        .into_iter()
        .filter(|e| e.kind == EventKind::Passed)
        .filter_map(|e| e.lesson_id.strip_prefix(&prefix))
        .filter(|k| m.lesson(k).is_some())
        .map(str::to_string)
        .collect()
}

/// When the certificate for `m` was earned: the time of the pass that first
/// made the course complete over `events` (in any order). A pass counts at
/// whatever revision it was made, so a later revision that reopens a lesson
/// doesn't take back a certificate already earned (section 2). `None` when
/// the course has never been complete.
pub fn completed_at(events: &[Event], m: &Module) -> Option<i64> {
    let prefix = format!("{}/", m.id);
    let mut passes: Vec<&Event> = events
        .iter()
        .filter(|e| e.kind == EventKind::Passed && e.lesson_id.starts_with(&prefix))
        .collect();
    passes.sort_by_key(|e| e.at);
    let mut done = HashSet::new();
    for e in passes {
        let key = &e.lesson_id[prefix.len()..];
        if m.lesson(key).is_none() || !done.insert(key.to_string()) {
            continue;
        }
        if course_complete(m, &done) {
            return Some(e.at);
        }
    }
    None
}

/// Where a learner stands with a course's certificate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Progress {
    /// Earned at `completed_at` (unix seconds), with `lessons` of the
    /// course's lessons passed.
    Complete { completed_at: i64, lessons: u32 },
    /// Not yet: `done` of the course's `total` lessons are done now, and
    /// `remaining` are the titles of the lessons the rule still needs, in
    /// course order.
    Incomplete {
        done: u32,
        total: u32,
        remaining: Vec<String>,
    },
}

impl Progress {
    pub fn is_complete(&self) -> bool {
        matches!(self, Progress::Complete { .. })
    }
}

/// The certificate's state for a learner with `events` on `m`.
pub fn status(events: &[Event], m: &Module) -> Progress {
    if let Some(at) = completed_at(events, m) {
        return Progress::Complete {
            completed_at: at,
            lessons: ever_passed(events, m).len() as u32,
        };
    }
    let done = done_keys(events, m);
    let needed = |key: &str| match &m.certificate.complete_when {
        Some(keys) => keys.iter().any(|k| k == key),
        None => true,
    };
    Progress::Incomplete {
        done: done.len() as u32,
        total: m.lessons().count() as u32,
        remaining: m
            .lessons()
            .filter(|l| needed(&l.key) && !done.contains(&l.key))
            .map(|l| l.title.clone())
            .collect(),
    }
}

/// `at` (unix seconds) as `YYYY-MM-DD` for someone `tz_offset_min`
/// minutes east of UTC.
pub fn date(at: i64, tz_offset_min: i32) -> String {
    date_string(local_day(at, tz_offset_min))
}
