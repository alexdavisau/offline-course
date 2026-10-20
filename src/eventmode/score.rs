//! Event scoring (Plan 2d Task 5, Alex Q2): points by solve order, read
//! back from progress events and the event's log every time, never
//! stored as totals.
//!
//! | Item | Points (settings) | Rule |
//! |---|---|---|
//! | Clue | `clue` | Each play-scope lesson but the accusation, once per table |
//! | Clue bonus | `clue_bonus[0..3]` | The first three tables to pass that clue (by `bonus_mode`) |
//! | Accusation | `accusation` | Once per table |
//! | Accusation bonus | `accusation_bonus[0..3]` | The first three tables to pass it (by `bonus_mode`) |
//! | Optional goal | `optional_goal` each | `optional_met` in the table's first passing accusation |
//! | Debrief | `debrief` | Each gated lesson passed between the reveal and the close; no bonus |
//! | Award | its own points | An `award` log row not cancelled by a `void` |
//!
//! Wrong answers and hints cost nothing (Alex). A table's solve time on a
//! lesson is its first passing `attempt` there; equal seconds go to the
//! lower progress `seq`, and later passes change nothing.
//!
//! `bonus_mode` (Task 5b, Alex) decides who the "first three" are:
//! `first` places tables by solve time; `fastest` by split, the running
//! seconds since the table's previous counted solve in the play scope (or
//! since the event first ran, or since the table was added if it joined
//! later), paused time left out, equal splits to the
//! lower `seq`. Base points are the same in both.
//!
//! Only `attempt`s the server itself recorded (`device_id`), under the
//! table's learner id, on this module and version, inside the lesson's
//! window ([`Window::for_lesson`]) count. A server fault can't pass, and
//! isn't a wrong answer ([`is_wrong_answer`]). Rows show counts and points
//! only: never an attempt's per-goal failures (Task 4 review M1).
//!
//! Pure: the caller reads each table's events by its exact learner id,
//! with their `seq` ([`crate::progress::ProgressStore::events_after`]),
//! never through an identity set (P3).

use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::hints::{is_wrong_answer, Window};
use super::state::running_between;
use super::{BonusMode, EventSettings, LogKind, LogRow, Team};
use crate::module::{Lesson, Module};
use crate::progress::{Event, EventKind};

/// A table's id (`em_teams.id`), keying its events.
pub type TeamId = String;

/// The `data` of an `award` log row (Task 6): `{points, label}`.
pub fn award_data(points: i64, label: &str) -> Value {
    json!({ "points": points, "label": label })
}

/// The `data` of a `void` log row: the `seq` of the award it cancels. The
/// row's `team_id` must be the award's, or the void changes nothing.
pub fn void_data(award_seq: i64) -> Value {
    json!({ "award": award_seq })
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Leaderboard {
    /// The bonus mode the board was scored under. A board kept before the
    /// setting existed reads as `first`, the only rule there was.
    #[serde(default)]
    pub bonus_mode: BonusMode,
    /// By rank.
    pub rows: Vec<Row>,
    /// Log rows the scorer couldn't read (an award or void whose data
    /// doesn't fit), skipped. For the caller's log line, not the board.
    #[serde(skip)]
    pub skipped: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Row {
    pub team_id: String,
    pub name: String,
    /// 1-based; no two rows share one (the tie-breaks decide).
    pub rank: usize,
    pub total: i64,
    /// Why the total is what it is, lesson by lesson in module order, then
    /// the awards in log order.
    pub breakdown: Vec<Item>,
    /// The lessons the table has passed in the window, in module order.
    pub solves: Vec<Solve>,
    /// When the table first passed the accusation.
    pub accusation_at: Option<i64>,
    /// Counted wrong answers (the hint rule's), over the whole event.
    pub wrong_answers: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemKind {
    Clue,
    ClueBonus,
    Accusation,
    AccusationBonus,
    OptionalGoal,
    Debrief,
    Award,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub item: ItemKind,
    /// The lesson's key, for lesson items.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lesson: Option<String>,
    /// An award's label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// An award's log `seq`, which a void names.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub award: Option<i64>,
    pub points: i64,
}

impl Item {
    fn lesson(item: ItemKind, key: &str, points: u32) -> Item {
        Item {
            item,
            lesson: Some(key.to_string()),
            label: None,
            award: None,
            points: i64::from(points),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Solve {
    pub lesson: String,
    pub at: i64,
    /// The table's place among those that passed it; `None` for a gated
    /// lesson (the race is over).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<usize>,
}

/// What a lesson is worth to the event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Role {
    Clue,
    Accusation,
    Debrief,
}

/// A solve time: the server's second, then the progress `seq`.
type When = (i64, i64);

/// The event's leaderboard. See the module docs for the rules.
pub fn score(
    settings: &EventSettings,
    m: &Module,
    teams: &[Team],
    events: &HashMap<TeamId, Vec<(i64, Event)>>,
    log: &[LogRow],
    server_device: &str,
) -> Leaderboard {
    // The log in `seq` order, whatever order it came in.
    let mut log = log.to_vec();
    log.sort_by_key(|r| r.seq);
    let accusation = settings.accusation_lesson(m).map(|l| l.key.clone());
    let mut lessons: Vec<(&Lesson, Role)> = settings
        .play_scope(m)
        .into_iter()
        .map(|l| {
            let role = if accusation.as_deref() == Some(l.key.as_str()) {
                Role::Accusation
            } else {
                Role::Clue
            };
            (l, role)
        })
        .collect();
    lessons.extend(
        settings
            .gated_lessons(m)
            .into_iter()
            .map(|l| (l, Role::Debrief)),
    );
    let play = Window::for_lesson(&log, false);
    let gated = Window::for_lesson(&log, true);
    let window = |role: Role| if role == Role::Debrief { gated } else { play };

    // Teams by position, so every later step is in a fixed order.
    let mut teams: Vec<&Team> = teams.iter().collect();
    teams.sort_by(|a, b| (a.position, &a.id).cmp(&(b.position, &b.id)));

    // Each table's events that count at all: server-recorded, its own,
    // this module and version.
    let counted: Vec<Vec<(i64, &Event)>> = teams
        .iter()
        .map(|t| {
            events
                .get(&t.id)
                .into_iter()
                .flatten()
                .filter(|(_, e)| {
                    e.device_id == server_device
                        && e.learner_id == t.learner_id
                        && e.module_id == m.id
                        && e.module_version == m.version
                })
                .map(|(seq, e)| (*seq, e))
                .collect()
        })
        .collect();

    // Each table's first pass of each lesson: (time, seq, the attempt).
    let first: Vec<HashMap<&str, (When, &Event)>> = counted
        .iter()
        .map(|evs| {
            let mut out: HashMap<&str, (When, &Event)> = HashMap::new();
            for &(l, role) in &lessons {
                let id = m.lesson_id(l);
                let w = window(role);
                let best = evs
                    .iter()
                    .filter(|(_, e)| is_pass(e, &id) && w.contains(e.at))
                    .map(|(seq, e)| ((e.at, *seq), *e))
                    .min_by_key(|(when, _)| *when);
                if let Some(b) = best {
                    out.insert(l.key.as_str(), b);
                }
            }
            out
        })
        .collect();

    // The place of each table on each lesson, by its bonus mode's key.
    let rank_by: Vec<HashMap<&str, When>> = first
        .iter()
        .zip(&teams)
        .map(|(f, t)| {
            let start = play.from.map(|from| from.max(added_at(t, &log)));
            rank_keys(settings.bonus_mode, f, &lessons, &log, start)
        })
        .collect();
    let mut places: HashMap<(&str, usize), usize> = HashMap::new();
    for &(l, _) in &lessons {
        let mut order: Vec<(When, usize)> = rank_by
            .iter()
            .enumerate()
            .filter_map(|(i, r)| r.get(l.key.as_str()).map(|w| (*w, i)))
            .collect();
        order.sort();
        for (place, (_, i)) in order.into_iter().enumerate() {
            places.insert((l.key.as_str(), i), place + 1);
        }
    }

    let (awards, skipped) = awards(&log);
    let p = &settings.points;
    let bonus = |table: &[u32; 3], place: usize| table.get(place - 1).copied();

    let mut rows: Vec<(Row, Option<When>, Option<When>, i64)> = Vec::new();
    for (i, t) in teams.iter().enumerate() {
        let mut breakdown = Vec::new();
        let mut solves = Vec::new();
        let mut accusation_when = None;
        let mut last_clue: Option<When> = None;
        for &(l, role) in &lessons {
            let key = l.key.as_str();
            let Some((when, attempt)) = first[i].get(key) else {
                continue;
            };
            let place = places[&(key, i)];
            match role {
                Role::Clue => {
                    breakdown.push(Item::lesson(ItemKind::Clue, key, p.clue));
                    if let Some(b) = bonus(&p.clue_bonus, place) {
                        breakdown.push(Item::lesson(ItemKind::ClueBonus, key, b));
                    }
                    last_clue = last_clue.max(Some(*when));
                }
                Role::Accusation => {
                    breakdown.push(Item::lesson(ItemKind::Accusation, key, p.accusation));
                    if let Some(b) = bonus(&p.accusation_bonus, place) {
                        breakdown.push(Item::lesson(ItemKind::AccusationBonus, key, b));
                    }
                    let met = optional_met(attempt);
                    if met > 0 {
                        let mut item = Item::lesson(ItemKind::OptionalGoal, key, 0);
                        item.points = i64::from(p.optional_goal).saturating_mul(met);
                        breakdown.push(item);
                    }
                    accusation_when = Some(*when);
                }
                Role::Debrief => {
                    breakdown.push(Item::lesson(ItemKind::Debrief, key, p.debrief));
                }
            }
            solves.push(Solve {
                lesson: key.to_string(),
                at: when.0,
                place: (role != Role::Debrief).then_some(place),
            });
        }
        for (seq, a) in &awards {
            if a.team == t.id {
                breakdown.push(Item {
                    item: ItemKind::Award,
                    lesson: None,
                    label: Some(a.label.clone()),
                    award: Some(*seq),
                    points: a.points,
                });
            }
        }
        let wrong_answers = lessons
            .iter()
            .map(|&(l, role)| {
                let id = m.lesson_id(l);
                counted[i]
                    .iter()
                    .filter(|(_, e)| is_wrong_answer(e, &id, window(role), server_device))
                    .count()
            })
            .sum();
        let total = breakdown
            .iter()
            .fold(0i64, |sum, item| sum.saturating_add(item.points));
        rows.push((
            Row {
                team_id: t.id.clone(),
                name: t.name.clone(),
                rank: 0,
                total,
                breakdown,
                solves,
                accusation_at: accusation_when.map(|w| w.0),
                wrong_answers,
            },
            accusation_when,
            last_clue,
            t.position,
        ));
    }

    // The higher total; then the earlier accusation, the earlier last
    // clue (none is latest), the table's position.
    let later = |w: Option<When>| (w.is_none(), w);
    rows.sort_by_key(|(r, acc, clue, pos)| {
        (
            Reverse(r.total),
            later(*acc),
            later(*clue),
            *pos,
            r.team_id.clone(),
        )
    });
    let rows = rows
        .into_iter()
        .enumerate()
        .map(|(i, (mut r, ..))| {
            r.rank = i + 1;
            r
        })
        .collect();
    Leaderboard {
        bonus_mode: settings.bonus_mode,
        rows,
        skipped,
    }
}

/// When `t` was added to the event: its `team_added` log row, or its
/// `created_at` when that row doesn't read. A table there before the
/// window opened starts its first split at the window; one added while
/// the event runs starts it when it was added (Task 5b review).
fn added_at(t: &Team, log: &[LogRow]) -> i64 {
    log.iter()
        .find(|r| r.kind == LogKind::TeamAdded && r.team_id.as_deref() == Some(t.id.as_str()))
        .map_or(t.created_at, |r| r.at)
}

/// What one table's solves are placed by: `(seconds, seq)`, lowest
/// first. Under [`BonusMode::First`], the solve time. Under
/// [`BonusMode::Fastest`], a clue's or the accusation's split: the running
/// seconds (paused time left out) since the table's previous solve of a
/// play lesson, or since `play_from` for its first: the window's start,
/// or when the table was added if that was later ([`added_at`]). Only `first`'s solves
/// count, so a pass that doesn't count, or a second pass, is never a
/// previous solve. Debrief lessons, which carry no bonus, keep their time.
fn rank_keys<'a>(
    mode: BonusMode,
    first: &HashMap<&'a str, (When, &Event)>,
    lessons: &[(&Lesson, Role)],
    log: &[LogRow],
    play_from: Option<i64>,
) -> HashMap<&'a str, When> {
    let mut keys: HashMap<&'a str, When> = first.iter().map(|(k, (w, _))| (*k, *w)).collect();
    if mode == BonusMode::Fastest {
        let mut race: Vec<(When, &'a str)> = lessons
            .iter()
            .filter(|(_, role)| *role != Role::Debrief)
            .filter_map(|(l, _)| first.get_key_value(l.key.as_str()))
            .map(|(k, (w, _))| (*w, *k))
            .collect();
        race.sort();
        // A play solve is inside the window, so the window has a start.
        let mut prev = play_from.unwrap_or(i64::MIN);
        for ((at, seq), key) in race {
            keys.insert(key, (running_between(log, prev, at), seq));
            prev = at;
        }
    }
    keys
}

/// Whether `e` is a passing attempt on `lesson_id`.
fn is_pass(e: &Event, lesson_id: &str) -> bool {
    e.kind == EventKind::Attempt
        && e.lesson_id == lesson_id
        && e.detail.get("passed").and_then(Value::as_bool) == Some(true)
        && e.detail.get("fault").and_then(Value::as_bool) != Some(true)
}

/// The optional goals a passing accusation met (0 when it doesn't say).
fn optional_met(e: &Event) -> i64 {
    e.detail
        .get("optional_met")
        .and_then(Value::as_u64)
        .map_or(0, |n| i64::try_from(n).unwrap_or(i64::MAX))
}

struct Award {
    team: String,
    points: i64,
    label: String,
}

/// The awards still standing, by log `seq`, and how many award and void
/// rows didn't read.
fn awards(log: &[LogRow]) -> (BTreeMap<i64, Award>, usize) {
    let mut out = BTreeMap::new();
    let mut skipped = 0;
    for r in log.iter().filter(|r| r.kind == LogKind::Award) {
        let read = || {
            Some(Award {
                team: r.team_id.clone()?,
                points: r.data.get("points")?.as_i64()?,
                label: r.data.get("label")?.as_str()?.to_string(),
            })
        };
        match read() {
            Some(a) => {
                out.insert(r.seq, a);
            }
            None => skipped += 1,
        }
    }
    // A void cancels the award it names, and only one of its own team's.
    for r in log.iter().filter(|r| r.kind == LogKind::Void) {
        match r.data.get("award").and_then(Value::as_i64) {
            Some(seq) => {
                if out
                    .get(&seq)
                    .is_some_and(|a| Some(&a.team) == r.team_id.as_ref())
                {
                    out.remove(&seq);
                }
            }
            None => skipped += 1,
        }
    }
    (out, skipped)
}
