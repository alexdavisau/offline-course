//! Completion certificates (Certificates_Design sections 2 and 3): whether
//! a learner's certificate for a course is earned, when, and how it is
//! worded. Like the game layer nothing is stored: it is all worked out
//! from the learner's events and the loaded module. The rule itself is
//! [`crate::game::course_complete`]; the page is `web/views/certificate.js`.

use std::collections::{HashMap, HashSet};

use crate::game::{course_complete, date_string, local_day};
use crate::module::Module;
use crate::progress::{attempt_revision, done_keys, event_revision, Event, EventKind};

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

/// The keys of `m`'s lessons with a pass in `events` at or before `until`,
/// at any revision.
fn passed_by<'a>(
    events: impl IntoIterator<Item = &'a Event>,
    m: &Module,
    until: i64,
) -> HashSet<String> {
    let prefix = format!("{}/", m.id);
    events
        .into_iter()
        .filter(|e| e.kind == EventKind::Passed && e.at <= until)
        .filter_map(|e| e.lesson_id.strip_prefix(&prefix))
        .filter(|k| m.lesson(k).is_some())
        .map(str::to_string)
        .collect()
}

/// When the certificate for `m` was earned: the first moment, walking
/// `events` (in any order) by time, at which the course was complete at
/// the lessons' revisions of that moment (section 2). Once earned it stays,
/// so a later revision that reopens a lesson doesn't take it back; but a
/// pass made before a lesson was revised never combines with passes made
/// after it.
///
/// A lesson counts as done at a moment when it has a pass at or above the
/// revision the learner's history knew for it then: the highest revision
/// recorded on any of its events so far, and its current revision once any
/// event of this course was recorded at the module's current version (the
/// lesson then already had that revision). A lesson revised between two
/// older versions, with nothing on it recorded since, can't be told apart:
/// its old pass still counts. A lesson revised without a new module
/// version makes even passes from before the revision stale, which can
/// withhold a certificate earned then; that is the safe way round. `None`
/// when the course has never been complete.
pub fn completed_at(events: &[Event], m: &Module) -> Option<i64> {
    let prefix = format!("{}/", m.id);
    let mut mine: Vec<(&Event, &str)> = events
        .iter()
        .filter_map(|e| Some((e, e.lesson_id.strip_prefix(&prefix)?)))
        .filter(|(_, key)| m.lesson(key).is_some())
        .collect();
    mine.sort_by_key(|(e, _)| e.at);
    // Per lesson key: the highest revision known so far, and the highest
    // revision passed so far.
    let mut known: HashMap<&str, u64> = HashMap::new();
    let mut passed: HashMap<&str, u64> = HashMap::new();
    let mut at_current = false;
    // Events at the same second are taken together: a pass and the attempt
    // recorded with it are one moment.
    for moment in mine.chunk_by(|a, b| a.0.at == b.0.at) {
        let mut any_pass = false;
        for &(e, key) in moment {
            at_current |= e.module_version == m.version;
            if let Some(rev) = attempt_revision(e) {
                let k = known.entry(key).or_default();
                *k = (*k).max(rev);
            }
            if e.kind == EventKind::Passed {
                any_pass = true;
                let p = passed.entry(key).or_default();
                *p = (*p).max(event_revision(e));
            }
        }
        if !any_pass {
            continue;
        }
        let done: HashSet<String> = m
            .lessons()
            .filter(|l| {
                let Some(&rev) = passed.get(l.key.as_str()) else {
                    return false;
                };
                // A revision above the lesson's current one (a failed attempt
                // on a newer copy, or a module put back to an older version)
                // never raises the bar past what passes today.
                let current = u64::from(l.revision);
                let mut need = known.get(l.key.as_str()).copied().unwrap_or(0).min(current);
                if at_current {
                    need = need.max(current);
                }
                rev >= need
            })
            .map(|l| l.key.clone())
            .collect();
        if course_complete(m, &done) {
            return Some(moment[0].0.at);
        }
    }
    None
}

/// Where a learner stands with a course's certificate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Progress {
    /// Earned at `completed_at` (unix seconds), with `lessons` of the
    /// course's lessons passed by then.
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
            lessons: passed_by(events, m, at).len() as u32,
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
