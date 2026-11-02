//! Derived game layer (design §3.9): XP, levels, streaks, mastery, heatmap,
//! recent activity and "continue". Pure: everything is computed from the
//! learner's event list and the loaded modules; nothing is stored.

use std::borrow::Borrow;
use std::collections::{BTreeMap, BTreeSet, HashSet};

use serde::Serialize;

use crate::module::{Lesson, Module, WorkArea};
use crate::progress::{done_keys, event_revision, is_current_pass, Event, EventKind};

const DAY: i64 = 86_400;
const HEAT_DAYS: usize = 112;
const RECENT_MAX: usize = 10;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Mastery {
    pub mastered: u32,
    pub learning: u32,
    pub again: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct HeatDay {
    pub date: String,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Recent {
    pub module_id: String,
    pub key: String,
    pub title: String,
    pub kind: &'static str,
    /// The strongest aid used before this event at the lesson's current
    /// revision: "reveal", "hint" or none. A `revealed` event is "reveal".
    pub aid: Option<&'static str>,
    pub project: bool,
    pub xp: u32,
    pub at: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ChapterSummary {
    pub title: String,
    pub done: u32,
    pub total: u32,
    /// Title of the chapter's project lesson, if it has one.
    pub project: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ModuleSummary {
    pub id: String,
    pub title: String,
    pub done: u32,
    pub total: u32,
    /// Complete now, by [`course_complete`]: what unlocks Detective Terry.
    pub complete: bool,
    /// Its certificate is earned ([`crate::certificate::completed_at`]):
    /// complete at some point, even if a revision has reopened a lesson since.
    pub certificate: bool,
    pub chapters: Vec<ChapterSummary>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Continue {
    pub module_id: String,
    pub key: String,
    pub title: String,
    pub chapter: String,
    /// 1-based place of the lesson in its module.
    pub position: u32,
    /// Lessons in the module.
    pub of: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Summary {
    pub xp: u32,
    pub level: u32,
    pub level_floor: u32,
    pub next_level_at: u32,
    pub streak: u32,
    pub best_streak: u32,
    pub week: [bool; 7],
    pub mastery: Mastery,
    pub heat: Vec<HeatDay>,
    pub recent: Vec<Recent>,
    pub modules: Vec<ModuleSummary>,
    #[serde(rename = "continue")]
    pub continue_: Option<Continue>,
}

/// Whether `m` is complete for a learner who has done the lessons `done`
/// (keys, at their current revision for "complete now"): every lesson
/// listed in its `[certificate] complete_when`, or without that list every
/// lesson of the module. A module with no lessons is never complete. The
/// one definition (Certificates_Design section 2): certificates, the course
/// page and Detective Terry all ask it.
pub fn course_complete(m: &Module, done: &HashSet<String>) -> bool {
    match &m.certificate.complete_when {
        Some(keys) => !keys.is_empty() && keys.iter().all(|k| done.contains(k)),
        None => m.lessons().next().is_some() && m.lessons().all(|l| done.contains(&l.key)),
    }
}

/// XP at which level `l` (>= 1) is reached.
pub fn level_threshold(l: u32) -> u32 {
    50 * (l - 1) * (l + 2)
}

/// `(level, level_floor, next_level_at)` for a total of `xp`.
pub fn level_for(xp: u32) -> (u32, u32, u32) {
    let mut l = 1;
    while level_threshold(l + 1) <= xp {
        l += 1;
    }
    (l, level_threshold(l), level_threshold(l + 1))
}

fn base_xp(l: &Lesson) -> u32 {
    // A story pass counts as a project (Adventure_Design D11).
    if l.project || l.work_area == WorkArea::Story {
        150
    } else if l.work_area == WorkArea::Answer {
        20
    } else {
        50
    }
}

/// Index of the first pass of the lesson's current revision.
fn first_pass(events: &[Event], lesson_id: &str, l: &Lesson) -> Option<usize> {
    events
        .iter()
        .position(|e| e.lesson_id == lesson_id && is_current_pass(e, l))
}

/// `(hinted, revealed)` among the lesson's current-revision events before `upto`.
fn aids_before(events: &[Event], lesson_id: &str, l: &Lesson, upto: usize) -> (bool, bool) {
    let has = |kind| {
        events[..upto].iter().any(|e| {
            e.lesson_id == lesson_id && e.kind == kind && event_revision(e) >= u64::from(l.revision)
        })
    };
    (has(EventKind::Hinted), has(EventKind::Revealed))
}

fn xp_with_aids(l: &Lesson, hinted: bool, revealed: bool) -> u32 {
    let base = base_xp(l);
    if revealed {
        0
    } else if hinted {
        base / 2
    } else {
        base
    }
}

/// XP a pass recorded *now* would earn: 0 if the lesson's current revision
/// has already been passed, else the base XP less any hint/reveal penalty.
/// `events` is the learner's history before the new pass.
pub fn xp_for_new_pass(events: &[Event], m: &Module, l: &Lesson) -> u32 {
    let id = m.lesson_id(l);
    if first_pass(events, &id, l).is_some() {
        return 0;
    }
    let (hinted, revealed) = aids_before(events, &id, l, events.len());
    xp_with_aids(l, hinted, revealed)
}

/// What a pass of `l` would be worth (shown on the lesson screen): the base
/// XP by kind, halved after a hint and 0 after a reveal at the current revision.
pub fn potential_xp(m: &Module, l: &Lesson, events: &[Event]) -> u32 {
    let (hinted, revealed) = aids_before(events, &m.lesson_id(l), l, events.len());
    xp_with_aids(l, hinted, revealed)
}

/// The lesson's first pass at its current revision in `events` (sorted by
/// time): its index, the XP it earned and whether a hint or the answer
/// came before it. `None` when it hasn't been passed.
fn pass_xp(events: &[Event], m: &Module, l: &Lesson) -> Option<(usize, u32, bool, bool)> {
    let id = m.lesson_id(l);
    let i = first_pass(events, &id, l)?;
    let (hinted, revealed) = aids_before(events, &id, l, i);
    Some((i, xp_with_aids(l, hinted, revealed), hinted, revealed))
}

/// The XP [`summarise`] counts over `modules`, alone: `events` must be
/// sorted by time. The avatar unlocks read it after every pass.
pub fn total_xp<M: Borrow<Module>>(events: &[Event], modules: &[M]) -> u32 {
    modules
        .iter()
        .map(Borrow::borrow)
        .flat_map(|m| m.lessons().map(move |l| (m, l)))
        .filter_map(|(m, l)| pass_xp(events, m, l))
        .map(|(_, earned, _, _)| earned)
        .sum()
}

pub(crate) fn local_day(at: i64, tz_min: i32) -> i64 {
    (at + i64::from(tz_min) * 60).div_euclid(DAY)
}

/// Days since 1970-01-01 to a civil (year, month, day).
pub(crate) fn civil(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d)
}

pub(crate) fn date_string(days: i64) -> String {
    let (y, m, d) = civil(days);
    format!("{y:04}-{m:02}-{d:02}")
}

/// 0 = Monday. 1970-01-01 was a Thursday.
fn weekday(days: i64) -> i64 {
    (days + 3).rem_euclid(7)
}

fn streaks(pass_days: &BTreeSet<i64>, today: i64) -> (u32, u32) {
    let mut best = 0;
    let mut run = 0;
    let mut prev: Option<i64> = None;
    for &d in pass_days {
        run = if prev == Some(d - 1) { run + 1 } else { 1 };
        best = best.max(run);
        prev = Some(d);
    }
    let end = [today, today - 1]
        .into_iter()
        .find(|d| pass_days.contains(d));
    let current = end.map_or(0, |mut d| {
        let mut n = 0;
        while pass_days.contains(&d) {
            n += 1;
            d -= 1;
        }
        n
    });
    (current, best)
}

/// Derive the learner's whole game state. `tz_offset_min` is minutes east of
/// UTC; `now` is unix seconds.
pub fn summarise(events: &[Event], modules: &[Module], tz_offset_min: i32, now: i64) -> Summary {
    let mut events: Vec<Event> = events.to_vec();
    events.sort_by_key(|e| e.at);
    let lookup = |lesson_id: &str| -> Option<(&Module, &Lesson)> {
        let (mid, key) = lesson_id.split_once('/')?;
        let m = modules.iter().find(|m| m.id == mid)?;
        Some((m, m.lesson(key)?))
    };
    // Orphans (module or lesson gone) are dropped up front.
    events.retain(|e| lookup(&e.lesson_id).is_some());

    let mut xp = 0;
    let mut mastery = Mastery {
        mastered: 0,
        learning: 0,
        again: 0,
    };
    let mut first_pass_xp: BTreeMap<usize, u32> = BTreeMap::new();
    for m in modules {
        for l in m.lessons() {
            let Some((i, earned, hinted, revealed)) = pass_xp(&events, m, l) else {
                continue;
            };
            xp += earned;
            first_pass_xp.insert(i, earned);
            if revealed {
                mastery.again += 1;
            } else if hinted {
                mastery.learning += 1;
            } else {
                mastery.mastered += 1;
            }
        }
    }
    let (level, level_floor, next_level_at) = level_for(xp);

    let today = local_day(now, tz_offset_min);
    let pass_days: BTreeSet<i64> = events
        .iter()
        .filter(|e| e.kind == EventKind::Passed)
        .map(|e| local_day(e.at, tz_offset_min))
        .collect();
    let (streak, best_streak) = streaks(&pass_days, today);

    let monday = today - weekday(today);
    let mut week = [false; 7];
    for (i, w) in week.iter_mut().enumerate() {
        *w = pass_days.contains(&(monday + i as i64));
    }

    let heat_start = monday + 7 - HEAT_DAYS as i64;
    let mut counts: BTreeMap<i64, u32> = BTreeMap::new();
    for e in &events {
        if matches!(
            e.kind,
            EventKind::Attempt | EventKind::Passed | EventKind::Revealed
        ) {
            *counts.entry(local_day(e.at, tz_offset_min)).or_default() += 1;
        }
    }
    let heat = (0..HEAT_DAYS as i64)
        .map(|i| {
            let d = heat_start + i;
            HeatDay {
                date: date_string(d),
                count: counts.get(&d).copied().unwrap_or(0),
            }
        })
        .collect();

    let recent = events
        .iter()
        .enumerate()
        .rev()
        .filter(|(_, e)| matches!(e.kind, EventKind::Passed | EventKind::Revealed))
        .take(RECENT_MAX)
        .filter_map(|(i, e)| {
            let (m, l) = lookup(&e.lesson_id)?;
            let (hinted, revealed) = aids_before(&events, &e.lesson_id, l, i);
            let aid = if e.kind == EventKind::Revealed || revealed {
                Some("reveal")
            } else if hinted {
                Some("hint")
            } else {
                None
            };
            Some(Recent {
                module_id: m.id.clone(),
                key: l.key.clone(),
                title: l.title.clone(),
                kind: if e.kind == EventKind::Passed {
                    "passed"
                } else {
                    "revealed"
                },
                aid,
                project: l.project,
                xp: first_pass_xp.get(&i).copied().unwrap_or(0),
                at: e.at,
            })
        })
        .collect();

    let module_summaries = modules
        .iter()
        .map(|m| {
            let done = done_keys(&events, m);
            let count = |ls: &[Lesson]| ls.iter().filter(|l| done.contains(&l.key)).count() as u32;
            ModuleSummary {
                id: m.id.clone(),
                title: m.title.clone(),
                done: done.len() as u32,
                total: m.lessons().count() as u32,
                complete: course_complete(m, &done),
                certificate: crate::certificate::completed_at(&events, m).is_some(),
                chapters: m
                    .chapters
                    .iter()
                    .map(|c| ChapterSummary {
                        title: c.title.clone(),
                        done: count(&c.lessons),
                        total: c.lessons.len() as u32,
                        project: c
                            .lessons
                            .iter()
                            .rfind(|l| l.project)
                            .map(|l| l.title.clone()),
                    })
                    .collect(),
            }
        })
        .collect();

    Summary {
        xp,
        level,
        level_floor,
        next_level_at,
        streak,
        best_streak,
        week,
        mastery,
        heat,
        recent,
        modules: module_summaries,
        continue_: continue_from(&events, modules),
    }
}

/// The lesson of the latest attempt/passed event, or the next not-done lesson
/// after it (module order, wrapping) if that one is done.
fn continue_from(events: &[Event], modules: &[Module]) -> Option<Continue> {
    let last = events
        .iter()
        .rfind(|e| matches!(e.kind, EventKind::Attempt | EventKind::Passed))?;
    let done: Vec<HashSet<String>> = modules.iter().map(|m| done_keys(events, m)).collect();
    let flat: Vec<(usize, &str)> = modules
        .iter()
        .enumerate()
        .flat_map(|(mi, m)| m.lessons().map(move |l| (mi, l.key.as_str())))
        .collect();
    let at = flat
        .iter()
        .position(|&(mi, k)| last.lesson_id == format!("{}/{}", modules[mi].id, k))?;
    let pick = (0..flat.len())
        .map(|i| (at + i) % flat.len())
        .find(|&i| !done[flat[i].0].contains(flat[i].1))?;
    let (mi, key) = flat[pick];
    let m = &modules[mi];
    let c = m
        .chapters
        .iter()
        .find(|c| c.lessons.iter().any(|l| l.key == key))?;
    let l = m.lesson(key)?;
    Some(Continue {
        module_id: m.id.clone(),
        key: key.to_string(),
        title: l.title.clone(),
        chapter: c.title.clone(),
        position: m.lessons().position(|x| x.key == key)? as u32 + 1,
        of: m.lessons().count() as u32,
    })
}
