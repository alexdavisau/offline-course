//! The four Insights views (Analytics_Design §3.2, §3.7): Courses, a
//! course's funnel, one lesson's detail, and People. Each aggregates
//! [`Facts`] under a [`Filter`], dropping people by the filter first and
//! counting after. Each returns a `Serialize` struct whose field names are
//! the JSON the routes send.
//!
//! Pure: no clock (the facts carry their computation time), no I/O, no
//! time zone. Times are Unix seconds.

use std::collections::{BTreeMap, HashSet};

use serde::Serialize;

use super::{
    active, median_f64, median_secs, Anomalies, AssignmentFact, CourseFacts, EventPlay, Facts,
    Filter, LessonMeta, Person, PersonCourse, PersonLesson, Ratio, ReasonKey, RuleTag, StoryMeta,
    TimeFrom, ACTIVE_WINDOWS, MIN_FINISHERS_FOR_MEDIAN, MIN_PEOPLE, STALL_PASS_DROP,
    STALL_STUCK_SHARE,
};
use crate::courses::targets::Target;
use crate::courses::visibility::Mode;
use crate::story::Ending;

/// How many failure reasons a lesson shows.
pub const TOP_REASONS: usize = 5;

/// What every view carries for the freshness and warning lines (rulings
/// S12, S13): when the facts were computed, how many rows were read and
/// skipped, and any identity anomalies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Meta {
    pub computed_at: i64,
    /// `0` means no progress is recorded yet; a filtered-empty table on a
    /// busy server has rows read.
    pub rows_read: usize,
    pub skipped_rows: usize,
    pub anomalies: Anomalies,
}

impl Meta {
    fn of(f: &Facts) -> Meta {
        Meta {
            computed_at: f.computed_at,
            rows_read: f.rows_read,
            skipped_rows: f.skipped_rows,
            anomalies: f.anomalies,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CoursesView {
    pub meta: Meta,
    /// Removed courses that still have events ("N removed courses (not
    /// shown)").
    pub removed_courses: usize,
    /// Every loaded course, in the module set's order.
    pub courses: Vec<CourseRow>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CourseRow {
    pub id: String,
    pub title: String,
    /// The visibility tag (e.g. "only 1 group"); `None` for everyone.
    pub visibility: Option<String>,
    pub started: usize,
    pub finished: usize,
    pub completion: Ratio,
    /// `None` under [`MIN_FINISHERS_FOR_MEDIAN`] finishers.
    pub median_finish_secs: Option<i64>,
    pub active_7d: usize,
    pub active_30d: usize,
    pub stopped: usize,
    pub event_play: EventPlay,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FunnelView {
    pub meta: Meta,
    pub course: FunnelCourse,
    pub starters: usize,
    /// Starters with an event at a version other than the active one.
    pub older_version_people: usize,
    /// The lesson set, in course order.
    pub rows: Vec<FunnelRow>,
    /// The flagged rows' lesson keys, in course order.
    pub stall_points: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FunnelCourse {
    pub id: String,
    pub title: String,
    pub version: String,
    pub active_since: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FunnelRow {
    pub key: String,
    pub title: String,
    pub chapter_title: String,
    /// Starters with a current pass, of the starters.
    pub passed: Ratio,
    /// People Stuck on the lesson.
    pub stuck: usize,
    pub stall: bool,
    /// A `story` lesson only: people who have Abandoned it
    /// (Adventure_Design §3.5). Other lessons don't carry the key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub abandoned: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LessonView {
    pub meta: Meta,
    pub course_id: String,
    pub key: String,
    pub title: String,
    pub revision: u32,
    pub revision_since: Option<i64>,
    /// Attempters with a current pass, of the attempters.
    pub pass_rate: Ratio,
    /// The median attempts before pass, over passers with a counted
    /// attempt.
    pub attempts_median: Option<f64>,
    /// Of those passers, the ones whose attempts before pass is 1.
    pub first_time: Ratio,
    /// Any counted passer's figure is approximate.
    pub abp_approximate: bool,
    /// Attempters with a hint at the current revision, of the attempters.
    pub hint_rate: Ratio,
    /// Attempters with Show answer at the current revision, of the
    /// attempters.
    pub reveal_rate: Ratio,
    /// People who used Show answer and then passed, of the people with a
    /// current pass.
    pub needed_answer: Ratio,
    /// The top [`TOP_REASONS`] by attempts, then label.
    pub reasons: Vec<ReasonRow>,
    /// `None` under [`MIN_FINISHERS_FOR_MEDIAN`] people timed.
    pub median_time_secs: Option<i64>,
    pub timed_from_open: usize,
    pub timed_from_first_event: usize,
    /// The people Stuck here, by name.
    pub stuck: Vec<StuckRow>,
    /// A `story` lesson only (Adventure_Design §3.5); other lessons don't
    /// carry the key. Scene ids, the two kinds and counts: no learner text
    /// (ruling S19).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub story: Option<StoryBlock>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StoryBlock {
    /// Every ending the story defines, most people first, then most
    /// times, then story order.
    pub endings: Vec<EndingRow>,
    /// The decisive choices behind fatal endings that were reached, most
    /// frequent first.
    pub wrong_turns: Vec<WrongTurnRow>,
    pub abandoned: AbandonedBlock,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EndingRow {
    pub id: String,
    pub kind: Ending,
    /// Distinct people who reached it.
    pub people: usize,
    /// Attempts that reached it.
    pub times: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WrongTurnRow {
    /// The scene whose choice sealed the ending.
    pub decisive: String,
    pub ending: String,
    pub times: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AbandonedBlock {
    pub people: usize,
    /// Fatal endings reached → abandoners who reached that many.
    pub fatal_before: BTreeMap<u32, usize>,
    /// Over the abandoners; 0 with none.
    pub median_fatal_before: f64,
    /// The last ending each abandoner reached, most common first; an
    /// abandoner who reached none isn't counted here.
    pub last_ending: Vec<LastEndingRow>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LastEndingRow {
    pub id: String,
    pub people: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReasonRow {
    pub label: String,
    /// Failed attempts in this bucket (each attempt once, ruling S2).
    pub attempts: u32,
    /// Distinct people with one.
    pub people: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StuckRow {
    pub user_id: String,
    pub display_name: String,
    pub username: String,
    pub since: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PeopleView {
    pub meta: Meta,
    /// By display name, then username.
    pub people: Vec<PersonRow>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PersonRow {
    pub user_id: String,
    pub display_name: String,
    pub username: String,
    pub started: usize,
    pub finished: usize,
    /// The ids of the courses this person has Stopped.
    pub stopped: Vec<String>,
    pub last_active: Option<i64>,
    pub stuck_on: Vec<StuckOn>,
    pub assignments: Vec<AssignmentFact>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StuckOn {
    pub course: String,
    pub key: String,
    pub title: String,
}

/// The people the filter admits.
fn admitted<'a>(f: &'a Facts, filter: &'a Filter) -> impl Iterator<Item = &'a Person> + 'a {
    f.people.iter().filter(move |p| filter.admits(p))
}

fn count<T>(it: impl Iterator<Item = T>, pick: impl Fn(&T) -> bool) -> usize {
    it.filter(|x| pick(x)).count()
}

/// `n` as a plural phrase: "1 group", "2 groups".
fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// A visibility rule as its tag: the mode and how many targets it names.
/// `None` (no tag) for a rule everyone passes, as the course editor says:
/// `all`, and `except` naming nobody ("Everyone can see this course").
fn tag(t: &RuleTag) -> Option<String> {
    let RuleTag::Rule(v) = t else {
        return Some("hidden (unreadable rule)".to_string());
    };
    let (mode, targets) = match &v.mode {
        Mode::All => return None,
        Mode::Except(t) if t.is_empty() => return None,
        // Only nobody: no learner sees it (visibility.rs; the editor says
        // "Nobody but admins and facilitators can see this course").
        Mode::Only(t) if t.is_empty() => return Some("hidden from everyone".to_string()),
        Mode::Only(t) => ("only", t),
        Mode::Except(t) => ("except", t),
    };
    let groups = count(targets.iter(), |t| matches!(t, Target::Group(_)));
    let people = targets.len() - groups;
    let mut parts = Vec::new();
    if groups > 0 {
        parts.push(plural(groups, "group", "groups"));
    }
    if people > 0 {
        parts.push(plural(people, "person", "people"));
    }
    Some(format!("{mode} {}", parts.join(" and ")))
}

/// The Courses table.
pub fn courses_view(f: &Facts, filter: &Filter) -> CoursesView {
    let courses = f
        .courses
        .iter()
        .map(|c| {
            let on: Vec<&PersonCourse> = admitted(f, filter)
                .filter_map(|p| p.courses.get(&c.id))
                .collect();
            let started = count(on.iter(), |pc| pc.started);
            let finished = count(on.iter(), |pc| pc.finished);
            let mut finish: Vec<i64> = on
                .iter()
                .filter(|pc| pc.finished)
                .filter_map(|pc| pc.finish_secs)
                .collect();
            let median_finish_secs = if finished < MIN_FINISHERS_FOR_MEDIAN {
                None
            } else {
                median_secs(&mut finish)
            };
            let in_window = |w: i64| count(on.iter(), |pc| active(pc.last_at, f.computed_at, w));
            CourseRow {
                id: c.id.clone(),
                title: c.title.clone(),
                visibility: c.visibility.as_ref().and_then(tag),
                started,
                finished,
                completion: Ratio::new(finished, started),
                median_finish_secs,
                active_7d: in_window(ACTIVE_WINDOWS[0]),
                active_30d: in_window(ACTIVE_WINDOWS[1]),
                stopped: count(on.iter(), |pc| pc.stopped),
                event_play: c.event_play,
            }
        })
        .collect();
    CoursesView {
        meta: Meta::of(f),
        removed_courses: f.removed_with_events,
        courses,
    }
}

fn course<'a>(f: &'a Facts, id: &str) -> Option<&'a CourseFacts> {
    f.courses.iter().find(|c| c.id == id)
}

/// `p` on lesson `key` of course `course`, with any event or open there.
fn on_lesson<'a>(p: &'a Person, course: &str, key: &str) -> Option<&'a PersonLesson> {
    p.courses.get(course)?.lessons.get(key)
}

/// Whether a funnel row is a possible stall point (§3.3, OD-5).
/// `stuck_attempters` is the attempters who are Stuck: the share is of
/// attempters, so a reveal-only Stuck person isn't in it.
fn stall(
    starters: usize,
    previous: Option<u32>,
    row: &FunnelRow,
    attempters: usize,
    stuck_attempters: usize,
) -> bool {
    if starters < MIN_PEOPLE {
        return false;
    }
    let dropped = previous
        .zip(row.passed.pct)
        .is_some_and(|(before, now)| before.saturating_sub(now) >= STALL_PASS_DROP);
    let stuck_share = attempters >= MIN_PEOPLE
        && stuck_attempters * 100 >= STALL_STUCK_SHARE as usize * attempters;
    dropped || stuck_share
}

/// Course `id`'s funnel; `None` when it isn't loaded.
pub fn funnel_view(f: &Facts, id: &str, filter: &Filter) -> Option<FunnelView> {
    let c = course(f, id)?;
    let starters: Vec<&Person> = admitted(f, filter)
        .filter(|p| p.courses.get(id).is_some_and(|pc| pc.started))
        .collect();
    let older_version_people = count(starters.iter(), |p| p.courses[id].older_version);
    let mut rows = Vec::with_capacity(c.lessons.len());
    let mut previous = Some(100);
    for l in &c.lessons {
        let passed = count(starters.iter(), |p| {
            on_lesson(p, id, &l.key).is_some_and(|pl| pl.current_pass_at.is_some())
        });
        let lesson: Vec<&PersonLesson> = admitted(f, filter)
            .filter_map(|p| on_lesson(p, id, &l.key))
            .collect();
        let mut row = FunnelRow {
            key: l.key.clone(),
            title: l.title.clone(),
            chapter_title: l.chapter_title.clone(),
            passed: Ratio::new(passed, starters.len()),
            stuck: count(lesson.iter(), |pl| pl.stuck_since.is_some()),
            stall: false,
            abandoned: l
                .story
                .is_some()
                .then(|| count(lesson.iter(), |pl| pl.abandoned)),
        };
        let attempters = count(lesson.iter(), |pl| pl.attempted);
        let stuck_attempters = count(lesson.iter(), |pl| pl.attempted && pl.stuck_since.is_some());
        row.stall = stall(starters.len(), previous, &row, attempters, stuck_attempters);
        previous = row.passed.pct;
        rows.push(row);
    }
    let stall_points = rows
        .iter()
        .filter(|r| r.stall)
        .map(|r| r.key.clone())
        .collect();
    Some(FunnelView {
        meta: Meta::of(f),
        course: FunnelCourse {
            id: c.id.clone(),
            title: c.title.clone(),
            version: c.version.clone(),
            active_since: c.active_since,
        },
        starters: starters.len(),
        older_version_people,
        rows,
        stall_points,
    })
}

/// The top failure reasons over `on` (person, lesson) pairs, labelled
/// with lesson `l`'s goals.
fn reason_rows(on: &[(&Person, &PersonLesson)], l: &LessonMeta) -> Vec<ReasonRow> {
    let mut buckets: BTreeMap<ReasonKey, (u32, HashSet<&str>)> = BTreeMap::new();
    for (p, pl) in on {
        for (&bucket, &n) in &pl.reasons {
            if n == 0 {
                continue;
            }
            let b = buckets.entry(bucket).or_default();
            b.0 = b.0.saturating_add(n);
            b.1.insert(p.user_id.as_str());
        }
    }
    let mut rows: Vec<ReasonRow> = buckets
        .into_iter()
        .map(|((goal, reason), (attempts, people))| ReasonRow {
            label: reason.label_under(goal, &l.goals),
            attempts,
            people: people.len(),
        })
        .collect();
    rows.sort_by(|a, b| {
        b.attempts
            .cmp(&a.attempts)
            .then_with(|| a.label.cmp(&b.label))
    });
    rows.truncate(TOP_REASONS);
    rows
}

/// Sorts by display name, then username.
fn by_name<T>(v: &mut [T], key: impl Fn(&T) -> (&str, &str)) {
    v.sort_by(|a, b| key(a).cmp(&key(b)));
}

/// Lesson `key` of course `id`; `None` when either isn't loaded.
pub fn lesson_view(f: &Facts, id: &str, key: &str, filter: &Filter) -> Option<LessonView> {
    let c = course(f, id)?;
    let l = c.lessons.iter().find(|l| l.key == key)?;
    let on: Vec<(&Person, &PersonLesson)> = admitted(f, filter)
        .filter_map(|p| on_lesson(p, id, key).map(|pl| (p, pl)))
        .collect();
    let lessons = || on.iter().map(|(_, pl)| *pl);
    let attempters: Vec<&PersonLesson> = lessons().filter(|pl| pl.attempted).collect();
    let rate = |pick: fn(&PersonLesson) -> bool| {
        Ratio::new(count(attempters.iter(), |pl| pick(pl)), attempters.len())
    };
    let passers: Vec<&PersonLesson> = lessons()
        .filter(|pl| pl.current_pass_at.is_some())
        .collect();
    let mut abp: Vec<u32> = passers
        .iter()
        .filter_map(|pl| pl.attempts_before_pass)
        .collect();
    let first_time = Ratio::new(count(abp.iter(), |n| **n == 1), abp.len());
    let attempts_median = median_f64(&mut abp);
    let mut times: Vec<i64> = passers
        .iter()
        .filter_map(|pl| pl.time.map(|(s, _)| s))
        .collect();
    let timed_from =
        |how: TimeFrom| count(passers.iter(), |pl| pl.time.is_some_and(|t| t.1 == how));
    let median_time_secs = if times.len() < MIN_FINISHERS_FOR_MEDIAN {
        None
    } else {
        median_secs(&mut times)
    };
    let mut stuck: Vec<StuckRow> = on
        .iter()
        .filter_map(|(p, pl)| {
            pl.stuck_since.map(|since| StuckRow {
                user_id: p.user_id.clone(),
                display_name: p.display_name.clone(),
                username: p.username.clone(),
                since,
            })
        })
        .collect();
    by_name(&mut stuck, |s| (&s.display_name, &s.username));
    Some(LessonView {
        meta: Meta::of(f),
        course_id: c.id.clone(),
        key: l.key.clone(),
        title: l.title.clone(),
        revision: l.revision,
        revision_since: l.revision_since,
        pass_rate: rate(|pl| pl.current_pass_at.is_some()),
        attempts_median,
        first_time,
        abp_approximate: passers.iter().any(|pl| pl.abp_approximate),
        hint_rate: rate(|pl| pl.hinted_current),
        reveal_rate: rate(|pl| pl.revealed_current),
        needed_answer: Ratio::new(count(passers.iter(), |pl| pl.needed_answer), passers.len()),
        reasons: reason_rows(&on, l),
        median_time_secs,
        timed_from_open: timed_from(TimeFrom::Open),
        timed_from_first_event: timed_from(TimeFrom::FirstEvent),
        stuck,
        story: l.story.as_ref().map(|m| story_block(m, &on)),
    })
}

/// A `story` lesson's Endings, Common wrong turns and Abandoned over `on`
/// (Adventure_Design §3.5). Every id shown is one of `m`'s endings.
fn story_block(m: &StoryMeta, on: &[(&Person, &PersonLesson)]) -> StoryBlock {
    let mut endings: Vec<EndingRow> = m
        .endings
        .iter()
        .map(|e| {
            let reached = |pl: &PersonLesson| pl.endings.iter().filter(|id| **id == e.id).count();
            EndingRow {
                id: e.id.clone(),
                kind: e.kind,
                people: count(on.iter(), |(_, pl)| reached(pl) > 0),
                times: u32::try_from(on.iter().map(|(_, pl)| reached(pl)).sum::<usize>())
                    .unwrap_or(u32::MAX),
            }
        })
        .collect();
    // Stable: ties keep the story's order.
    endings.sort_by(|a, b| b.people.cmp(&a.people).then(b.times.cmp(&a.times)));

    // From each event's own decisive scene (validated in the fold).
    let mut turns: BTreeMap<(&str, &str), u32> = BTreeMap::new();
    for (_, pl) in on {
        for (decisive, ending) in &pl.wrong_turns {
            let n = turns
                .entry((decisive.as_str(), ending.as_str()))
                .or_insert(0);
            *n = n.saturating_add(1);
        }
    }
    let mut wrong_turns: Vec<WrongTurnRow> = turns
        .into_iter()
        .map(|((decisive, ending), times)| WrongTurnRow {
            decisive: decisive.to_string(),
            ending: ending.to_string(),
            times,
        })
        .collect();
    wrong_turns.sort_by(|a, b| {
        b.times
            .cmp(&a.times)
            .then_with(|| a.decisive.cmp(&b.decisive))
            .then_with(|| a.ending.cmp(&b.ending))
    });

    let abandoners: Vec<&PersonLesson> = on
        .iter()
        .map(|(_, pl)| *pl)
        .filter(|pl| pl.abandoned)
        .collect();
    let mut fatal_before: BTreeMap<u32, usize> = BTreeMap::new();
    for pl in &abandoners {
        *fatal_before.entry(pl.fatal_endings).or_insert(0) += 1;
    }
    let mut fatal: Vec<u32> = abandoners.iter().map(|pl| pl.fatal_endings).collect();
    let mut last: BTreeMap<&str, usize> = BTreeMap::new();
    for pl in &abandoners {
        if let Some(id) = pl.endings.last() {
            *last.entry(id.as_str()).or_insert(0) += 1;
        }
    }
    let mut last_ending: Vec<LastEndingRow> = last
        .into_iter()
        .map(|(id, people)| LastEndingRow {
            id: id.to_string(),
            people,
        })
        .collect();
    last_ending.sort_by(|a, b| b.people.cmp(&a.people).then_with(|| a.id.cmp(&b.id)));
    StoryBlock {
        endings,
        wrong_turns,
        abandoned: AbandonedBlock {
            people: abandoners.len(),
            fatal_before,
            median_fatal_before: median_f64(&mut fatal).unwrap_or(0.0),
            last_ending,
        },
    }
}

/// The People table. With `filter.course`, only the people who started
/// that course or have a live assignment of it; each row still shows the
/// person's whole record.
pub fn people_view(f: &Facts, filter: &Filter) -> PeopleView {
    let in_course = |p: &Person| match &filter.course {
        None => true,
        Some(id) => {
            p.courses.get(id).is_some_and(|pc| pc.started)
                || p.assignments.iter().any(|a| &a.course == id)
        }
    };
    let mut people: Vec<PersonRow> = admitted(f, filter)
        .filter(|p| in_course(p))
        .map(|p| {
            let stuck_on = f
                .courses
                .iter()
                .filter_map(|c| p.courses.get(&c.id).map(|pc| (c, pc)))
                .flat_map(|(c, pc)| {
                    c.lessons
                        .iter()
                        .filter(|l| {
                            pc.lessons
                                .get(&l.key)
                                .is_some_and(|pl| pl.stuck_since.is_some())
                        })
                        .map(|l| StuckOn {
                            course: c.id.clone(),
                            key: l.key.clone(),
                            title: l.title.clone(),
                        })
                })
                .collect();
            PersonRow {
                user_id: p.user_id.clone(),
                display_name: p.display_name.clone(),
                username: p.username.clone(),
                started: count(p.courses.values(), |pc| pc.started),
                finished: count(p.courses.values(), |pc| pc.finished),
                stopped: p
                    .courses
                    .iter()
                    .filter(|(_, pc)| pc.stopped)
                    .map(|(id, _)| id.clone())
                    .collect(),
                last_active: p.last_active,
                stuck_on,
                assignments: p.assignments.clone(),
            }
        })
        .collect();
    by_name(&mut people, |r| (&r.display_name, &r.username));
    PeopleView {
        meta: Meta::of(f),
        people,
    }
}
