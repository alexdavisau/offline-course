//! Manage → Insights (Plan 2g, Analytics_Design): how courses are used and
//! where learners stall, for admins and facilitators.
//!
//! This module is the pure core. [`facts`] folds one whole-table read of
//! the events (with the lesson opens, the loaded module set, users, live
//! assignments and event tables) into per-person and per-course facts.
//! It does no I/O and reads no clock: `now` is passed in, and every window
//! is a duration back from it (§3.10), never a calendar day.
//!
//! **Privacy at the source** (§3.5, ruling S19): every map in [`Facts`] is
//! keyed by a loaded module id or a lesson key from that module, never by
//! a string an event carried, and no `detail`, device id or event id is
//! kept. The only free text is user names and the course's own titles and
//! goal labels.

pub mod cache;
pub mod csv;
pub mod identity;
pub mod read;
pub mod reasons;
pub mod views;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use serde::Serialize;
use serde_json::Value;

use crate::accounts::{User, UserRole};
use crate::check::CheckSpec;
use crate::courses::assign::{self, Assignment, Status};
use crate::courses::visibility::Visibility;
use crate::module::{Lesson, Module};
use crate::progress::{
    attempt_revision, done_keys, event_revision, is_current_pass, is_team_id, Event, EventKind,
};
use crate::story::{Ending, Story};
use crate::web::ModuleSet;

pub use identity::Anomalies;
pub use reasons::{bucket, GoalLabel, Reason, SqlClass};

/// A failure-reason bucket: a verified goal (or none) and the reason.
pub type ReasonKey = (Option<GoalLabel>, Reason);

/// Started, not Finished, and no activity for this long (§3.3, OD-1).
pub const STOPPED_AFTER: i64 = 14 * 86_400;
/// A started `story` lesson with no current pass and nothing done on it
/// for this many days is Abandoned (Adventure_Design §3.5).
pub const ABANDONED_AFTER_DAYS: i64 = 14;
/// Failed attempts on a lesson, without a current pass, that make a
/// person Stuck (§3.3).
pub const STUCK_FAILED_ATTEMPTS: u32 = 3;
/// A funnel row's Passed dropping by this many percentage points from the
/// previous lesson raises the stall flag (OD-5).
pub const STALL_PASS_DROP: u32 = 15;
/// This share (per cent) of a lesson's attempters Stuck raises the stall
/// flag (OD-5).
pub const STALL_STUCK_SHARE: u32 = 20;
/// Below this many people a percentage shows as a count only (§3.3).
pub const MIN_PEOPLE: usize = 5;
/// Below this many finishers there is no median time to finish.
pub const MIN_FINISHERS_FOR_MEDIAN: usize = 3;
/// Active 7 d and Active 30 d, in seconds.
pub const ACTIVE_WINDOWS: [i64; 2] = [7 * 86_400, 30 * 86_400];
/// At most one lesson open per person per lesson in this many seconds
/// (§3.9, rolling).
pub const OPEN_WINDOW: i64 = 86_400;
/// How long one computation is served (OD-14).
pub const INSIGHTS_CACHE_TTL: i64 = 300;
/// Refresh forces a recompute at most this often, per server.
pub const REFRESH_MIN_GAP: i64 = 30;
/// Rows per page of the whole-table read (§3.6).
// Task 6 bench (M3 Pro, 1M rows): cold get 1980 ms at 2000 vs 1979 ms at 27000, Check wait ~2.7 vs ~20 ms.
pub const INSIGHTS_PAGE_ROWS: usize = 2000;

/// Everything one computation reads.
pub struct Input {
    /// Every readable row, in `seq` order.
    pub events: Vec<Event>,
    /// Rows read, skipped ones included.
    pub rows_read: usize,
    /// Rows that couldn't be read (a `detail` that isn't JSON), plus events
    /// whose settings couldn't be read. Kinds this binary doesn't know are
    /// skipped without counting (ruling S7).
    pub skipped_rows: usize,
    pub opens: Vec<Open>,
    /// `state.modules.snapshot()`.
    pub modules: Arc<ModuleSet>,
    /// Imported courses' visibility rules, by course id; `None` for a rule
    /// this version can't read (ruling S8). A course with no entry (a
    /// bundled one, or one a bundled module shadows) has no rule.
    pub visibility: HashMap<String, Option<Visibility>>,
    /// Course id → when its active version became active.
    pub active_since: HashMap<String, i64>,
    /// `cm_courses` ids whose state is `removed`.
    pub removed: HashSet<String>,
    pub users: Vec<User>,
    /// The live assignments, each with the user ids it reaches.
    pub assignments: Vec<(Assignment, Vec<String>)>,
    pub tables: Vec<TableMeta>,
}

/// One `lesson_opens` row: the server served `user_id` lesson `lesson_id`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    pub user_id: String,
    pub lesson_id: String,
    pub at: i64,
}

/// One event table: its `team:` learner id, its event, and whether that
/// event is a test.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableMeta {
    pub learner_id: String,
    pub event_id: String,
    pub test: bool,
}

/// One computation's facts. Views aggregate them under filters; this is
/// never sent as it is.
#[derive(Debug, Clone, Serialize)]
pub struct Facts {
    pub computed_at: i64,
    pub rows_read: usize,
    /// Unreadable rows and unreadable events, from [`Input::skipped_rows`].
    pub skipped_rows: usize,
    /// Removed courses that still have events (the "N removed courses"
    /// note, OD-16).
    pub removed_with_events: usize,
    pub anomalies: Anomalies,
    /// Every user, in the order given, disabled and staff included (the
    /// views filter them).
    pub people: Vec<Person>,
    /// Every loaded course, in the module set's order.
    pub courses: Vec<CourseFacts>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Person {
    pub user_id: String,
    pub username: String,
    pub display_name: String,
    pub disabled: bool,
    /// Holds admin or facilitator, whatever else they hold.
    pub staff: bool,
    /// The latest activity on any loaded course.
    pub last_active: Option<i64>,
    /// The loaded courses this person has any activity on, by id.
    pub courses: BTreeMap<String, PersonCourse>,
    /// Per live assignment reaching them, in the order given; empty with
    /// none.
    pub assignments: Vec<AssignmentFact>,
}

/// One person on one course, judged against its active version.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct PersonCourse {
    /// At least one attempt on the course, at any key and version.
    pub started: bool,
    /// Started, and a current pass on every lesson of the lesson set.
    pub finished: bool,
    /// Finished: the latest per-lesson first current pass, minus the
    /// first activity event on the lesson set, clamped at 0.
    pub finish_secs: Option<i64>,
    /// Started, not Finished, and no activity for [`STOPPED_AFTER`].
    pub stopped: bool,
    /// The latest activity (events and opens).
    pub last_at: Option<i64>,
    /// An activity event recorded against a version other than the active
    /// one.
    pub older_version: bool,
    /// The lessons of the lesson set this person has an event or an open
    /// on, by key.
    pub lessons: BTreeMap<String, PersonLesson>,
}

/// One person on one lesson of the lesson set (§3.3).
///
/// A **counted** attempt is one whose [`attempt_revision`] is `None` or
/// equals the lesson's current revision.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct PersonLesson {
    /// At least one attempt on the lesson, at any revision.
    pub attempted: bool,
    /// Counted failed attempts: `passed: false`, not a fault, not blank.
    /// Failures after a pass count too.
    pub failed: u32,
    /// Their first current pass.
    pub current_pass_at: Option<i64>,
    /// A `hinted` at the current revision or later.
    pub hinted_current: bool,
    /// A `revealed` at the current revision or later.
    pub revealed_current: bool,
    /// A `revealed` at any revision.
    pub revealed_any: bool,
    /// A `revealed`, and a current pass at or after it.
    pub needed_answer: bool,
    /// With a current pass: the counted attempts at or before the first
    /// one, the passing attempt included. `None` without a pass, or when
    /// none is counted (ruling S18).
    pub attempts_before_pass: Option<u32>,
    /// A counted attempt had no revision, or (S18) a pass had no counted
    /// attempt: the figure is approximate.
    pub abp_approximate: bool,
    /// With a current pass: seconds from the first open at or before it,
    /// or else from the first attempt, hint or reveal; clamped at 0.
    pub time: Option<(i64, TimeFrom)>,
    /// Stuck (not Stopped in the course, no current pass, and
    /// [`STUCK_FAILED_ATTEMPTS`] counted failures or a reveal): since the
    /// earlier of the third failure and the first reveal.
    pub stuck_since: Option<i64>,
    /// Counted failed attempts by verified goal and reason; one count per
    /// attempt per bucket (ruling S2). Plan 2g Task 3 fills it.
    #[serde(serialize_with = "reasons_as_list")]
    pub reasons: BTreeMap<ReasonKey, u32>,
    /// A `story` lesson's fatal endings reached, at any revision: one per
    /// attempt.
    pub fatal_endings: u32,
    /// A `story` lesson's endings reached (fatal ones, and the good one
    /// each final answer was given at), one per attempt, oldest first.
    /// Only ids of ending scenes the loaded story defines (ruling S19).
    pub endings: Vec<String>,
    /// A `story` lesson's fatal endings as `(decisive, ending)`, one per
    /// attempt, oldest first: the decisive scene the event recorded, when
    /// the loaded story defines that id; otherwise the ending isn't here.
    pub wrong_turns: Vec<(String, String)>,
    /// The latest event or open on the lesson.
    pub last_activity_at: Option<i64>,
    /// A `story` lesson only: started (opened or attempted), no pass at
    /// any revision, and nothing on it for [`ABANDONED_AFTER_DAYS`].
    pub abandoned: bool,
}

/// What a lesson time is measured from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TimeFrom {
    /// The first `lesson_opens` row at or before the pass.
    Open,
    /// The first attempt, hint or reveal (understates reading time).
    FirstEvent,
}

/// JSON maps need string keys, so the reasons serialise as a list of
/// `{goal, reason, attempts}`.
fn reasons_as_list<S: serde::Serializer>(
    m: &BTreeMap<ReasonKey, u32>,
    s: S,
) -> Result<S::Ok, S::Error> {
    #[derive(Serialize)]
    struct Entry {
        goal: Option<GoalLabel>,
        reason: Reason,
        attempts: u32,
    }
    s.collect_seq(m.iter().map(|(&(goal, reason), &attempts)| Entry {
        goal,
        reason,
        attempts,
    }))
}

/// Who the views count (§3.8, OD-7): disabled people and staff are left
/// out unless included. `course` narrows the People view to one course's
/// starters and assignees.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Filter {
    pub include_disabled: bool,
    pub include_staff: bool,
    pub course: Option<String>,
}

impl Filter {
    /// Whether `p` is counted under this filter.
    pub fn admits(&self, p: &Person) -> bool {
        (self.include_disabled || !p.disabled) && (self.include_staff || !p.staff)
    }
}

/// One person's place in one live assignment, as `assign::progress` and
/// `assign::is_due` would have it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AssignmentFact {
    pub assignment_id: String,
    pub course: String,
    pub status: Status,
    /// `YYYY-MM-DD`, a calendar date the browser shows (no time zone here).
    pub due_on: Option<String>,
    /// Dated and unfinished ([`assign::due_rule`]); "overdue" is the
    /// browser's to decide.
    pub due: bool,
    pub done: usize,
    pub total: usize,
}

/// One loaded course.
#[derive(Debug, Clone, Serialize)]
pub struct CourseFacts {
    pub id: String,
    pub title: String,
    /// The active version.
    pub version: String,
    /// The tag to show: `None` for a course everyone sees.
    pub visibility: Option<RuleTag>,
    pub active_since: Option<i64>,
    /// The lesson set, in course order.
    pub lessons: Vec<LessonMeta>,
    pub event_play: EventPlay,
}

/// A course's visibility rule, for its tag (ruling S8).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleTag {
    Rule(Visibility),
    /// A rule this version can't read: hidden from every learner.
    Unreadable,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LessonMeta {
    pub key: String,
    pub title: String,
    pub chapter_title: String,
    pub revision: u32,
    /// The first event on the lesson recording the current revision
    /// (`passed`, `hinted`, `revealed`, or an attempt carrying one); `None`
    /// at revision 1.
    pub revision_since: Option<i64>,
    /// The check's goal labels (a `criteria` check's names, an `answers`
    /// check's labels), in order: the only goal names a failure reason
    /// may keep (§3.5.2, ruling B3).
    pub goals: Vec<String>,
    /// A `story` lesson's endings; `None` for any other lesson.
    pub story: Option<StoryMeta>,
}

/// A `story` lesson's ending scenes, by id (Adventure_Design §3.5): the
/// only scene ids its Insights may show.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StoryMeta {
    pub endings: Vec<EndingMeta>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EndingMeta {
    pub id: String,
    pub kind: Ending,
    /// On a fatal ending: the scene whose choice sealed it.
    pub decisive: Option<String>,
}

/// Lesson `l`'s story endings, when it is a `story` lesson.
fn story_meta(l: &Lesson) -> Option<StoryMeta> {
    let story = l.story.as_ref()?;
    let endings = story
        .scenes
        .values()
        .filter_map(|s| {
            Some(EndingMeta {
                id: s.id.clone(),
                kind: s.ending?,
                decisive: s.decisive.clone(),
            })
        })
        .collect();
    Some(StoryMeta { endings })
}

/// Play by event tables (`team:` ids) on a course: never a person's.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct EventPlay {
    /// Distinct non-test tables with an event on the course.
    pub tables: usize,
    /// Their distinct events.
    pub events: usize,
}

/// `n` of `d`, with the whole per cent when `d` is big enough to mean
/// something (§3.3, small numbers).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Ratio {
    pub n: usize,
    pub d: usize,
    /// `None` under [`MIN_PEOPLE`]; otherwise rounded half up.
    pub pct: Option<u32>,
}

impl Ratio {
    pub fn new(n: usize, d: usize) -> Ratio {
        let pct =
            (d >= MIN_PEOPLE).then(|| u32::try_from((n * 100 + d / 2) / d).unwrap_or(u32::MAX));
        Ratio { n, d, pct }
    }
}

/// The median of `v` (sorted in place): the middle value, or for an even
/// count the floor of the mean of the two middle values. `None` when
/// empty.
pub fn median_secs(v: &mut [i64]) -> Option<i64> {
    if v.is_empty() {
        return None;
    }
    v.sort_unstable();
    let mid = v.len() / 2;
    if v.len() % 2 == 1 {
        Some(v[mid])
    } else {
        let sum = i128::from(v[mid - 1]) + i128::from(v[mid]);
        i64::try_from(sum.div_euclid(2)).ok()
    }
}

/// The median of `v` (sorted in place): the middle value, or for an even
/// count the mean of the two middle values. `None` when empty.
pub fn median_f64(v: &mut [u32]) -> Option<f64> {
    if v.is_empty() {
        return None;
    }
    v.sort_unstable();
    let mid = v.len() / 2;
    Some(if v.len() % 2 == 1 {
        f64::from(v[mid])
    } else {
        (f64::from(v[mid - 1]) + f64::from(v[mid])) / 2.0
    })
}

/// Active in the window `window` before `now`: the latest activity is
/// less than `window` seconds ago (a future time counts).
pub fn active(last_at: Option<i64>, now: i64, window: i64) -> bool {
    last_at.is_some_and(|t| now.saturating_sub(t) < window)
}

/// Whether `e` is activity on course `course`: any kind but
/// `learner_linked`, at any lesson key.
fn is_activity(e: &Event, course: &str) -> bool {
    e.module_id == course && e.kind != EventKind::LearnerLinked
}

/// The revision `e` records, when it records one: `passed`, `hinted` and
/// `revealed` carry it; an attempt only when it has an unsigned integer
/// `revision` (Plan 2g Task 5 writes one).
fn recorded_revision(e: &Event) -> Option<u64> {
    match e.kind {
        EventKind::Passed | EventKind::Hinted | EventKind::Revealed => Some(event_revision(e)),
        EventKind::Attempt => attempt_revision(e),
        EventKind::Criteria | EventKind::LearnerLinked => None,
    }
}

/// `detail[key] == true`.
fn flag(e: &Event, key: &str) -> bool {
    e.detail.get(key).and_then(|v| v.as_bool()) == Some(true)
}

/// The `story` block of an attempt's detail, when it has one.
fn story_detail<'a>(e: &'a Event, key: &str) -> Option<&'a str> {
    e.detail.get("story")?.get(key)?.as_str()
}

/// A fatal ending in a `story` lesson (Adventure_Design §3.4):
/// exploration, never a try, everywhere in Insights (§3.5). The loaded
/// `story` decides when the attempt names one of its scenes; otherwise the
/// event's own `story.kind` does.
fn is_fatal_ending(e: &Event, story: Option<&Story>) -> bool {
    if e.kind != EventKind::Attempt {
        return false;
    }
    let scene = story
        .zip(story_detail(e, "ending"))
        .and_then(|(s, id)| s.scenes.get(id));
    match scene {
        Some(scene) => scene.ending == Some(Ending::Fatal),
        None => story_detail(e, "kind") == Some("fatal"),
    }
}

/// A failed attempt: `passed: false`, and neither a fault (the server
/// couldn't run the check), blank (nothing typed) (§3.3, OD-4) nor a
/// story's fatal ending.
fn is_failed(e: &Event, story: Option<&Story>) -> bool {
    e.kind == EventKind::Attempt
        && e.detail.get("passed").and_then(|v| v.as_bool()) == Some(false)
        && !flag(e, "fault")
        && !flag(e, "blank")
        && !is_fatal_ending(e, story)
}

/// One person on lesson `l` (id `id`), from their events and opens, at
/// time `now`. `stuck_since` ignores Stopped here; [`person_course`]
/// clears it.
fn person_lesson(
    l: &Lesson,
    id: &str,
    events: &[Event],
    opens: &[&Open],
    now: i64,
) -> PersonLesson {
    let current = u64::from(l.revision);
    let story = l.story.as_deref();
    let on: Vec<&Event> = events.iter().filter(|e| e.lesson_id == id).collect();
    let of = |kind: EventKind| on.iter().copied().filter(move |e| e.kind == kind);
    let counted = |e: &Event| attempt_revision(e).is_none_or(|r| r == current);
    let at_current = |kind: EventKind| of(kind).any(|e| event_revision(e) >= current);

    let passes = || on.iter().filter(|e| is_current_pass(e, l)).map(|e| e.at);
    let current_pass_at = passes().min();
    let failed: Vec<&Event> = of(EventKind::Attempt)
        .filter(|e| is_failed(e, story) && counted(e))
        .collect();
    let mut failed_at: Vec<i64> = failed.iter().map(|e| e.at).collect();
    failed_at.sort_unstable();
    let first_reveal = of(EventKind::Revealed).map(|e| e.at).min();

    let (attempts_before_pass, abp_approximate) = match current_pass_at {
        Some(p) => {
            // Only real tries count (controller ruling, fix round 1): a
            // fault is the server's failure, not the learner's (§3.3), and
            // a blank attempt is activity, not a try (OD-4), as the event
            // board, score and hint rules already treat them. A story's
            // fatal ending is exploration (Adventure_Design §3.5).
            let before: Vec<&Event> = of(EventKind::Attempt)
                .filter(|e| {
                    e.at <= p
                        && counted(e)
                        && !flag(e, "fault")
                        && !flag(e, "blank")
                        && !is_fatal_ending(e, story)
                })
                .collect();
            let n = u32::try_from(before.len()).unwrap_or(u32::MAX);
            let approximate = before.iter().any(|e| attempt_revision(e).is_none());
            if n == 0 {
                (None, true)
            } else {
                (Some(n), approximate)
            }
        }
        None => (None, false),
    };
    let time = current_pass_at.and_then(|p| {
        let opened = opens
            .iter()
            .filter(|o| o.lesson_id == id && o.at <= p)
            .map(|o| o.at)
            .min();
        let (from, how) = match opened {
            Some(o) => (o, TimeFrom::Open),
            None => (
                on.iter()
                    .filter(|e| {
                        matches!(
                            e.kind,
                            EventKind::Attempt | EventKind::Hinted | EventKind::Revealed
                        )
                    })
                    .map(|e| e.at)
                    .min()?,
                TimeFrom::FirstEvent,
            ),
        };
        Some((p.saturating_sub(from).max(0), how))
    });
    // Stuck only counts what came after the person's latest pass at an
    // older revision: a struggle that ended in a pass is not re-opened by a
    // revision bump (Plan 5 Task 1). Reasons and `failed` still count all.
    let old_pass = on
        .iter()
        .filter(|e| e.kind == EventKind::Passed && !is_current_pass(e, l))
        .map(|e| e.at)
        .max();
    let after_old_pass = |at: i64| old_pass.is_none_or(|p| at > p);
    let stuck_failures: Vec<i64> = failed_at
        .iter()
        .copied()
        .filter(|&at| after_old_pass(at))
        .collect();
    let third_failure = stuck_failures
        .get(STUCK_FAILED_ATTEMPTS.saturating_sub(1) as usize)
        .copied();
    let stuck_reveal = of(EventKind::Revealed)
        .map(|e| e.at)
        .filter(|&at| after_old_pass(at))
        .min();
    let stuck_since = match current_pass_at {
        Some(_) => None,
        None => [third_failure, stuck_reveal].into_iter().flatten().min(),
    };
    // A story's endings, one per attempt (a row read twice, by event id,
    // counts once), oldest first. Only an id the loaded story names as an
    // ending is kept, with the story's own kind: never a string the event
    // carried (ruling S19). A fatal one keeps the event's own decisive
    // scene (the story may have moved it since), when the story defines
    // that scene id.
    let mut reached: Vec<(i64, String, Ending, Option<String>)> = Vec::new();
    if let Some(story) = story {
        let mut seen: HashSet<&str> = HashSet::new();
        for e in of(EventKind::Attempt) {
            let Some(scene) = story_detail(e, "ending").and_then(|s| story.scenes.get(s)) else {
                continue;
            };
            let Some(kind) = scene.ending else {
                continue;
            };
            if seen.insert(e.event_id.as_str()) {
                let decisive = (kind == Ending::Fatal)
                    .then(|| story_detail(e, "decisive"))
                    .flatten()
                    .and_then(|d| story.scenes.get(d))
                    .map(|d| d.id.clone());
                reached.push((e.at, scene.id.clone(), kind, decisive));
            }
        }
        reached.sort_by_key(|r| r.0);
    }
    let fatal_endings = reached.iter().filter(|r| r.2 == Ending::Fatal).count();
    let opened: Vec<i64> = opens
        .iter()
        .filter(|o| o.lesson_id == id)
        .map(|o| o.at)
        .collect();
    let attempted = of(EventKind::Attempt).next().is_some();
    let last_activity_at = on.iter().map(|e| e.at).chain(opened.iter().copied()).max();
    // Any pass, at any revision: a revision bump doesn't turn a past
    // finisher into an abandoner (Adventure_Design §3.5, "have no pass").
    let abandoned = l.story.is_some()
        && (attempted || !opened.is_empty())
        && of(EventKind::Passed).next().is_none()
        && last_activity_at.is_some_and(|t| t.saturating_add(ABANDONED_AFTER_DAYS * 86_400) < now);
    PersonLesson {
        attempted,
        failed: u32::try_from(failed_at.len()).unwrap_or(u32::MAX),
        current_pass_at,
        hinted_current: at_current(EventKind::Hinted),
        revealed_current: at_current(EventKind::Revealed),
        revealed_any: first_reveal.is_some(),
        needed_answer: first_reveal
            .zip(passes().max())
            .is_some_and(|(r, p)| p >= r),
        attempts_before_pass,
        abp_approximate,
        time,
        stuck_since,
        reasons: reasons_of(&failed, &goals(l)),
        fatal_endings: u32::try_from(fatal_endings).unwrap_or(u32::MAX),
        wrong_turns: reached
            .iter()
            .filter_map(|(_, id, _, d)| Some((d.clone()?, id.clone())))
            .collect(),
        endings: reached.into_iter().map(|(_, id, _, _)| id).collect(),
        last_activity_at,
        abandoned,
    }
}

/// The failure reasons of `failed` (counted failed attempts, any time,
/// before or after a pass) under the lesson's `goals`: one count per
/// attempt per bucket (ruling S2), however many of its strings land there.
/// A failure that isn't a string is [`Reason::Other`]; an attempt with no
/// `failures` has no reason to count.
fn reasons_of(failed: &[&Event], goals: &[String]) -> BTreeMap<ReasonKey, u32> {
    let labels: Vec<&str> = goals.iter().map(String::as_str).collect();
    let mut out: BTreeMap<ReasonKey, u32> = BTreeMap::new();
    for e in failed {
        let Some(list) = e.detail.get("failures").and_then(Value::as_array) else {
            continue;
        };
        let keys: BTreeSet<ReasonKey> = list
            .iter()
            .map(|f| match f.as_str() {
                Some(s) => bucket(s, &labels),
                None => (None, Reason::Other),
            })
            .collect();
        for k in keys {
            *out.entry(k).or_insert(0) += 1;
        }
    }
    out
}

/// A lesson's goal labels, from its check.
fn goals(l: &Lesson) -> Vec<String> {
    match &l.check {
        CheckSpec::Criteria { items } => items.iter().map(|i| i.name.clone()).collect(),
        // `answers` boxes and `choice` questions, by label.
        check => check
            .answer_labels()
            .map(|labels| labels.into_iter().map(|(l, _)| l.to_string()).collect())
            .unwrap_or_default(),
    }
}

/// One person on course `m`, from their identity set's events (in `seq`
/// order) and opens. `None` without any activity on it.
fn person_course(m: &Module, events: &[Event], opens: &[&Open], now: i64) -> Option<PersonCourse> {
    let prefix = format!("{}/", m.id);
    let activity: Vec<&Event> = events.iter().filter(|e| is_activity(e, &m.id)).collect();
    let opened: Vec<&Open> = opens
        .iter()
        .copied()
        .filter(|o| o.lesson_id.starts_with(&prefix))
        .collect();
    if activity.is_empty() && opened.is_empty() {
        return None;
    }
    let last_at = activity
        .iter()
        .map(|e| e.at)
        .chain(opened.iter().map(|o| o.at))
        .max();
    let started = activity.iter().any(|e| e.kind == EventKind::Attempt);
    let done = done_keys(events, m);
    let finished = started && done.len() == m.lessons().count();
    let ids: HashSet<String> = m.lessons().map(|l| m.lesson_id(l)).collect();
    let mut lessons = BTreeMap::new();
    for l in m.lessons() {
        let id = m.lesson_id(l);
        let touched =
            events.iter().any(|e| e.lesson_id == id) || opened.iter().any(|o| o.lesson_id == id);
        if !touched {
            continue;
        }
        lessons.insert(l.key.clone(), person_lesson(l, &id, events, &opened, now));
    }
    // Finished means every lesson has a current pass, so each has an
    // entry in `lessons`.
    let finish_secs = finished
        .then(|| {
            let last_first_pass = lessons.values().filter_map(|l| l.current_pass_at).max()?;
            let first = activity
                .iter()
                .filter(|e| ids.contains(&e.lesson_id))
                .map(|e| e.at)
                .min()?;
            Some(last_first_pass.saturating_sub(first).max(0))
        })
        .flatten();
    let stopped =
        started && !finished && last_at.is_some_and(|t| now.saturating_sub(t) >= STOPPED_AFTER);
    if stopped {
        // Stopped counts once, as Stopped, never also Stuck (§3.8).
        for l in lessons.values_mut() {
            l.stuck_since = None;
        }
    }
    let older_version = activity.iter().any(|e| e.module_version != m.version);
    Some(PersonCourse {
        started,
        finished,
        finish_secs,
        stopped,
        last_at,
        older_version,
        lessons,
    })
}

/// One person's place in assignment `a` of loaded course `m`.
fn assignment_fact(m: &Module, a: &Assignment, events: &[Event]) -> AssignmentFact {
    let chapters = a.chapters.as_deref();
    let (done, total, last) = assign::count(m, chapters, events);
    let missing = assign::missing_chapters(m, chapters);
    let status = assign::status(done, total, last, &missing);
    AssignmentFact {
        assignment_id: a.id.clone(),
        course: a.course.clone(),
        status,
        due_on: a.due_on.clone(),
        due: assign::due_rule(a.due_on.as_deref(), done, total, status),
        done,
        total,
    }
}

/// Folds `input` into facts at time `now` (§3.3, §3.4, §3.8). One pass
/// over the events buckets them by owner; nothing reads a store.
pub fn facts(input: &Input, now: i64) -> Facts {
    let modules = &input.modules.modules;
    let loaded: HashMap<&str, &Module> = modules.iter().map(|m| (m.id.as_str(), m)).collect();
    let (sets, anomalies) = identity::identity_sets(&input.events, &input.users);

    // Which users each learner id belongs to (a shared set gives several).
    let mut owners: HashMap<&str, Vec<usize>> = HashMap::new();
    for (u, user) in input.users.iter().enumerate() {
        for id in &sets[&user.id] {
            owners.entry(id.as_str()).or_default().push(u);
        }
    }
    let tables: HashMap<&str, &TableMeta> = input
        .tables
        .iter()
        .map(|t| (t.learner_id.as_str(), t))
        .collect();
    let test_table = |id: &str| tables.get(id).is_some_and(|t| t.test);

    // Lesson id → (course index, lesson index, revision), for the loaded
    // courses.
    let mut lesson_at: HashMap<String, (usize, usize, u32)> = HashMap::new();
    for (c, m) in modules.iter().enumerate() {
        for (i, l) in m.lessons().enumerate() {
            lesson_at.insert(m.lesson_id(l), (c, i, l.revision));
        }
    }
    let mut revision_since: Vec<Vec<Option<i64>>> = modules
        .iter()
        .map(|m| vec![None; m.lessons().count()])
        .collect();
    let mut play: Vec<(HashSet<&str>, HashSet<&str>)> =
        modules.iter().map(|_| Default::default()).collect();
    let course_index: HashMap<&str, usize> = modules
        .iter()
        .enumerate()
        .map(|(i, m)| (m.id.as_str(), i))
        .collect();
    let mut removed_seen: HashSet<&str> = HashSet::new();
    let mut by_user: Vec<Vec<usize>> = vec![Vec::new(); input.users.len()];

    for (n, e) in input.events.iter().enumerate() {
        if is_team_id(&e.learner_id) {
            if let Some(t) = tables.get(e.learner_id.as_str()).filter(|t| !t.test) {
                if let Some(&c) = course_index.get(e.module_id.as_str()) {
                    if is_activity(e, &e.module_id) {
                        play[c].0.insert(t.learner_id.as_str());
                        play[c].1.insert(t.event_id.as_str());
                    }
                }
            }
        } else if let Some(us) = owners.get(e.learner_id.as_str()) {
            for &u in us {
                by_user[u].push(n);
            }
        }
        // A test table's events count nowhere, the removed note included.
        if test_table(&e.learner_id) {
            continue;
        }
        if !loaded.contains_key(e.module_id.as_str()) && input.removed.contains(&e.module_id) {
            removed_seen.insert(e.module_id.as_str());
        }
        if let (Some(&(c, i, current)), Some(rev)) =
            (lesson_at.get(&e.lesson_id), recorded_revision(e))
        {
            if current > 1 && rev == u64::from(current) {
                let slot = &mut revision_since[c][i];
                *slot = Some(slot.map_or(e.at, |t: i64| t.min(e.at)));
            }
        }
    }

    let mut opens_by_user: Vec<Vec<&Open>> = vec![Vec::new(); input.users.len()];
    for o in &input.opens {
        if let Some(us) = owners.get(o.user_id.as_str()) {
            for &u in us {
                opens_by_user[u].push(o);
            }
        }
    }
    let mut assigned: Vec<Vec<(&Module, &Assignment)>> = vec![Vec::new(); input.users.len()];
    let user_index: HashMap<&str, usize> = input
        .users
        .iter()
        .enumerate()
        .map(|(i, u)| (u.id.as_str(), i))
        .collect();
    for (a, reached) in &input.assignments {
        let Some(m) = loaded.get(a.course.as_str()) else {
            continue; // a removed course: nothing can be counted
        };
        for uid in reached {
            if let Some(&u) = user_index.get(uid.as_str()) {
                assigned[u].push((m, a));
            }
        }
    }

    let mut people = Vec::with_capacity(input.users.len());
    for (u, user) in input.users.iter().enumerate() {
        // One person's events at a time, so the copy never holds them all.
        let events: Vec<Event> = by_user[u]
            .iter()
            .map(|&n| input.events[n].clone())
            .collect();
        let courses: BTreeMap<String, PersonCourse> = modules
            .iter()
            .filter_map(|m| {
                person_course(m, &events, &opens_by_user[u], now).map(|c| (m.id.clone(), c))
            })
            .collect();
        let last_active = courses.values().filter_map(|c| c.last_at).max();
        let assignments = assigned[u]
            .iter()
            .map(|(m, a)| assignment_fact(m, a, &events))
            .collect();
        people.push(Person {
            user_id: user.id.clone(),
            username: user.username.clone(),
            display_name: user.display_name.clone(),
            disabled: user.disabled,
            staff: user.has_role(UserRole::Admin) || user.has_role(UserRole::Facilitator),
            last_active,
            courses,
            assignments,
        });
    }

    let courses = modules
        .iter()
        .enumerate()
        .map(|(c, m)| CourseFacts {
            id: m.id.clone(),
            title: m.title.clone(),
            version: m.version.clone(),
            visibility: match input.visibility.get(&m.id) {
                None => None,
                Some(None) => Some(RuleTag::Unreadable),
                Some(Some(v)) if *v == Visibility::ALL => None,
                Some(Some(v)) => Some(RuleTag::Rule(v.clone())),
            },
            active_since: input.active_since.get(&m.id).copied(),
            lessons: m
                .chapters
                .iter()
                .flat_map(|ch| ch.lessons.iter().map(move |l| (ch, l)))
                .enumerate()
                .map(|(i, (ch, l))| LessonMeta {
                    key: l.key.clone(),
                    title: l.title.clone(),
                    chapter_title: ch.title.clone(),
                    revision: l.revision,
                    revision_since: revision_since[c][i],
                    goals: goals(l),
                    story: story_meta(l),
                })
                .collect(),
            event_play: EventPlay {
                tables: play[c].0.len(),
                events: play[c].1.len(),
            },
        })
        .collect();

    Facts {
        computed_at: now,
        rows_read: input.rows_read,
        skipped_rows: input.skipped_rows,
        removed_with_events: removed_seen.len(),
        anomalies,
        people,
        courses,
    }
}
