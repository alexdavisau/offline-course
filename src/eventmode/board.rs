//! The facilitator's live board (Plan 2d Task 7): every table's progress
//! at a glance, polled by the console with a change token.
//!
//! **The change token** is `"<em_events.version>.<max progress seq over
//! the event's team learner ids>"`. The version moves on every write to
//! the event, its tables, roster or log (a transition, a seat, an award);
//! the seq moves on every progress event under a table's id. Nothing else
//! changes a board but the clock (elapsed time) and who is polling
//! ([`super::presence`]), and both are read without scoring.
//!
//! **The cache.** [`build`] keeps one [`Snapshot`] per event: the scored
//! leaderboard, the table rows and the header, read from the database
//! once per token. A poll whose token (and loaded module) matches the
//! cached one reuses it: no read of the event's progress or log, and no
//! scoring. Member status polls and both leaderboards read the same
//! snapshot, so a room of phones costs one scoring per change, not one
//! per poll. A closed event's leaderboard is its frozen final board.
//!
//! Rows show counts and dots only: never an attempt's per-goal failures,
//! and no "stuck" flag. The facilitator reads the dots and wrong answers
//! and walks over.

use std::any::Any;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use serde::Serialize;
use serde_json::{json, Value};

use super::hints::{is_wrong_answer, Window};
use super::score::{Leaderboard, TeamId};
use super::state::{elapsed, scoring_window};
use super::{Event, EventSettings, EventState, LogKind, LogRow, Team};
use crate::module::{learner_sections, Lesson, Module};
use crate::progress::{Event as Progress, EventKind};

/// How many log rows the header's ticker shows.
pub const TICKER_ROWS: usize = 10;

/// The change token of an event at `version` whose tables' latest
/// progress event is `max_seq` (`None`: none yet).
pub fn token(version: i64, max_seq: Option<i64>) -> String {
    format!("{version}.{}", max_seq.unwrap_or(0))
}

/// What the cached snapshot was built against besides the token: the
/// loaded module set, compared by identity, so a module swap rebuilds.
/// Held, so its address can't be reused while the entry lives.
#[derive(Clone)]
pub struct Stamp(Arc<dyn Any + Send + Sync>);

impl Stamp {
    pub fn new(of: Arc<dyn Any + Send + Sync>) -> Self {
        Stamp(of)
    }

    fn same(&self, other: &Stamp) -> bool {
        std::ptr::eq(
            Arc::as_ptr(&self.0) as *const (),
            Arc::as_ptr(&other.0) as *const (),
        )
    }
}

/// A person on the roster.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Person {
    pub user_id: String,
    pub display_name: String,
    /// `None`: not seated.
    pub team_id: Option<String>,
}

/// Everything a board is built from, read by the caller only when the
/// cache misses.
pub struct Source<'a> {
    pub event: &'a Event,
    /// The event's module, or why it can't be used (missing, or another
    /// version is loaded).
    pub module: Result<&'a Module, &'static str>,
    pub teams: Vec<Team>,
    pub roster: Vec<Person>,
    /// Display names of the people the log names, by user id.
    pub names: HashMap<String, String>,
    /// Each table's progress events, read by its exact learner id (P3),
    /// with their `seq`.
    pub events: HashMap<TeamId, Vec<(i64, Progress)>>,
    /// The log rows this binary can read, oldest first.
    pub log: Vec<LogRow>,
    /// A closed event's final board, when one was kept: the leaderboard
    /// then, never re-scored.
    pub final_board: Option<Leaderboard>,
    /// Rows the reads left out (a newer version's), for the log line.
    pub read_skipped: usize,
    pub server_device: &'a str,
    /// Unix seconds.
    pub now: i64,
}

/// A lesson dot's state, in increasing order of progress.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DotState {
    Untouched,
    Attempted,
    HintUnlocked,
    Passed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Dot {
    pub key: String,
    pub state: DotState,
    /// The table's solve place (1, 2, 3, …) on a play lesson it passed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<usize>,
}

/// One table on the board, without who is active (read per poll).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableRow {
    pub team_id: String,
    pub name: String,
    /// `None` for a table the leaderboard doesn't have.
    pub rank: Option<usize>,
    pub total: i64,
    /// The play scope, then the gated lessons, in module order.
    pub lessons: Vec<Dot>,
    /// The lesson of the table's latest counted attempt.
    pub current: Option<String>,
    /// Counted wrong answers on `current`.
    pub wrong_on_current: usize,
    /// The time of the table's latest counted progress event.
    pub last_activity_at: Option<i64>,
    /// Seated members, by display name.
    pub members: Vec<Person>,
}

/// How many tables have passed a lesson.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LessonCount {
    pub key: String,
    pub passed: usize,
}

/// The board's tables and its per-lesson counts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tables {
    /// By rank.
    pub rows: Vec<TableRow>,
    pub passed: Vec<LessonCount>,
}

/// One row of the header's ticker.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Tick {
    pub seq: i64,
    pub at: i64,
    pub kind: LogKind,
    /// The table it names, by its current name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub table: Option<String>,
    /// The person it names, by display name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub person: Option<String>,
    /// The kind's own fields: a transition's `from` and `to`, an award's
    /// `points` and `label`, a void's `award`, a rename's `from` and `to`.
    pub detail: Value,
}

/// An event's board as of one token.
pub struct Snapshot {
    pub token: String,
    stamp: Stamp,
    pub state: EventState,
    /// Whether the log has the reveal: members see the leaderboard then.
    pub revealed: bool,
    pub duration_min: Option<u16>,
    elapsed_at_build: i64,
    built_at: i64,
    /// The leaderboard, or why it can't be scored.
    pub leaderboard: Result<Leaderboard, &'static str>,
    /// The leaderboard is the frozen final board.
    pub from_final: bool,
    /// A closed event's leaderboard, scored here, has been kept as its
    /// final board. Until then every read of this snapshot tries to keep
    /// it again (Task 7 review M1), so a failed keep isn't left until the
    /// token next moves.
    kept: AtomicBool,
    /// The tables, or why they can't be drawn (the module).
    pub tables: Result<Tables, &'static str>,
    /// Members not yet at a table, by display name.
    pub unseated: Vec<Person>,
    /// The latest [`TICKER_ROWS`] transitions, roster changes and awards,
    /// newest first.
    pub ticker: Vec<Tick>,
    /// Rows left out by the reads and the scorer.
    pub skipped: usize,
}

impl Snapshot {
    /// Whether this snapshot's leaderboard still has to be kept as the
    /// final board: the event is closed, it was scored here (not read from
    /// a kept board), and no keep has succeeded yet.
    pub fn needs_keeping(&self) -> bool {
        self.state == EventState::Closed
            && !self.from_final
            && self.leaderboard.is_ok()
            && !self.kept.load(Ordering::Acquire)
    }

    /// Records that the leaderboard was kept as the final board.
    pub fn mark_kept(&self) {
        self.kept.store(true, Ordering::Release);
    }

    /// Seconds the event has run by `now`: paused time doesn't count, and
    /// no transition happens without a new token, so the running clock
    /// carries on from the build.
    pub fn elapsed(&self, now: i64) -> i64 {
        if self.state == EventState::Running {
            self.elapsed_at_build + (now - self.built_at).max(0)
        } else {
            self.elapsed_at_build
        }
    }

    /// Seconds left of `duration_min`, never below zero; for display only.
    pub fn remaining(&self, now: i64) -> Option<i64> {
        self.duration_min
            .map(|m| (i64::from(m) * 60 - self.elapsed(now)).max(0))
    }

    /// The live part of the board: what moves without a new token.
    fn live(&self, active: &HashSet<String>, now: i64) -> Value {
        let tables: Vec<Value> = match &self.tables {
            Ok(t) => t
                .rows
                .iter()
                .map(|r| json!({"team_id": r.team_id, "members": members_json(&r.members, active)}))
                .collect(),
            Err(_) => Vec::new(),
        };
        json!({
            "elapsed": self.elapsed(now),
            "remaining": self.remaining(now),
            "tables": tables,
        })
    }

    /// The whole board, as the facilitator's route returns it, with who is
    /// active at `now`. `Err` when the tables can't be drawn.
    pub fn board_json(&self, active: &HashSet<String>, now: i64) -> Result<Value, &'static str> {
        let tables = self.tables.as_ref().map_err(|why| *why)?;
        let bonus_mode = self.leaderboard.as_ref().map(|b| b.bonus_mode).ok();
        let rows: Vec<Value> = tables
            .rows
            .iter()
            .map(|r| {
                json!({
                    "team_id": r.team_id,
                    "name": r.name,
                    "rank": r.rank,
                    "total": r.total,
                    "lessons": r.lessons,
                    "current": r.current,
                    "wrong_on_current": r.wrong_on_current,
                    "last_activity_at": r.last_activity_at,
                    "members": members_json(&r.members, active),
                })
            })
            .collect();
        let unseated: Vec<Value> = self
            .unseated
            .iter()
            .map(|p| json!({"user_id": p.user_id, "display_name": p.display_name}))
            .collect();
        Ok(json!({
            "token": self.token,
            "bonus_mode": bonus_mode,
            "header": {
                "state": self.state,
                "elapsed": self.elapsed(now),
                "duration_min": self.duration_min,
                "remaining": self.remaining(now),
                "passed": tables.passed,
                "unseated": {"count": unseated.len(), "members": unseated},
                "ticker": self.ticker,
            },
            "tables": rows,
        }))
    }

    /// What an unchanged poll returns: the token, and only what moves
    /// without one (the clock, who is active), read without scoring.
    pub fn unchanged_json(&self, active: &HashSet<String>, now: i64) -> Value {
        let mut v = json!({"unchanged": true, "token": self.token});
        v["live"] = self.live(active, now);
        v
    }
}

fn members_json(members: &[Person], active: &HashSet<String>) -> Vec<Value> {
    members
        .iter()
        .map(|p| {
            json!({
                "user_id": p.user_id,
                "display_name": p.display_name,
                "active": active.contains(&p.user_id),
            })
        })
        .collect()
}

/// What a poll got.
pub enum Poll {
    /// `since` is the current token: the caller's board stands.
    Unchanged(Arc<Snapshot>),
    /// The cached snapshot for the current token.
    Cached(Arc<Snapshot>),
    /// Built now (the token moved, or nothing was cached).
    Built(Arc<Snapshot>),
}

impl Poll {
    pub fn snapshot(&self) -> &Arc<Snapshot> {
        match self {
            Poll::Unchanged(s) | Poll::Cached(s) | Poll::Built(s) => s,
        }
    }
}

type Slot = Arc<Mutex<Option<Arc<Snapshot>>>>;

/// One snapshot per event, and a count of builds (each one scoring).
#[derive(Default)]
pub struct BoardCache {
    slots: Mutex<HashMap<String, Slot>>,
    builds: AtomicU64,
}

impl BoardCache {
    pub fn new() -> Self {
        Self::default()
    }

    /// How many snapshots have been built: the times the database was
    /// read for a board and the scorer could run.
    pub fn builds(&self) -> u64 {
        self.builds.load(Ordering::Relaxed)
    }

    /// Drops `event_id`'s snapshot: the event was deleted (Plan 2d.1).
    pub fn forget(&self, event_id: &str) {
        self.slots
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(event_id);
    }

    fn slot(&self, event_id: &str) -> Slot {
        self.slots
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .entry(event_id.to_string())
            .or_default()
            .clone()
    }
}

/// The scorer's signature ([`super::score::score`]); a test passes a
/// counting one.
pub trait Scorer:
    FnOnce(
    &EventSettings,
    &Module,
    &[Team],
    &HashMap<TeamId, Vec<(i64, Progress)>>,
    &[LogRow],
    &str,
) -> Leaderboard
{
}

impl<F> Scorer for F where
    F: FnOnce(
        &EventSettings,
        &Module,
        &[Team],
        &HashMap<TeamId, Vec<(i64, Progress)>>,
        &[LogRow],
        &str,
    ) -> Leaderboard
{
}

/// A poll of `event_id`'s board at `token` (against `stamp`). With
/// `since` equal to the token and a snapshot cached for it, the poll is
/// [`Poll::Unchanged`]; with a snapshot cached for it, [`Poll::Cached`].
/// Neither calls `load` or `scorer`. Otherwise `load` reads the source and
/// the board is built, `scorer` running unless the leaderboard is a final
/// board or the module can't be used. One build at a time per event, so
/// polls that miss together score once.
pub fn build<'a, E>(
    cache: &BoardCache,
    event_id: &str,
    token: &str,
    stamp: &Stamp,
    since: Option<&str>,
    load: impl FnOnce() -> Result<Source<'a>, E>,
    scorer: impl Scorer,
) -> Result<Poll, E> {
    let slot = cache.slot(event_id);
    let mut cached = slot.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(snap) = cached
        .as_ref()
        .filter(|s| s.token == token && s.stamp.same(stamp))
    {
        let snap = snap.clone();
        return Ok(if since == Some(token) {
            Poll::Unchanged(snap)
        } else {
            Poll::Cached(snap)
        });
    }
    let src = load()?;
    cache.builds.fetch_add(1, Ordering::Relaxed);
    let snap = Arc::new(snapshot(&src, token, stamp.clone(), scorer));
    *cached = Some(snap.clone());
    Ok(Poll::Built(snap))
}

/// Builds the snapshot of `src` (pure).
fn snapshot(src: &Source<'_>, token: &str, stamp: Stamp, scorer: impl Scorer) -> Snapshot {
    let ev = src.event;
    let mut skipped = src.read_skipped;
    let from_final = src.final_board.is_some();
    let leaderboard = match (&src.final_board, src.module) {
        (Some(b), _) => Ok(b.clone()),
        (None, Ok(m)) => {
            let b = scorer(
                &ev.settings,
                m,
                &src.teams,
                &src.events,
                &src.log,
                src.server_device,
            );
            skipped += b.skipped;
            Ok(b)
        }
        (None, Err(why)) => Err(why),
    };
    let tables = match (&leaderboard, src.module) {
        (Ok(b), Ok(m)) => Ok(tables(src, m, b)),
        (Err(why), _) => Err(*why),
        (_, Err(why)) => Err(why),
    };
    let teams: HashMap<&str, &str> = src
        .teams
        .iter()
        .map(|t| (t.id.as_str(), t.name.as_str()))
        .collect();
    Snapshot {
        token: token.to_string(),
        stamp,
        state: ev.state,
        revealed: scoring_window(&src.log).1.is_some(),
        duration_min: ev.settings.duration_min,
        elapsed_at_build: elapsed(&src.log, src.now),
        built_at: src.now,
        leaderboard,
        from_final,
        kept: AtomicBool::new(false),
        tables,
        unseated: src
            .roster
            .iter()
            .filter(|p| p.team_id.is_none())
            .cloned()
            .collect(),
        ticker: ticker(&src.log, &teams, &src.names),
        skipped,
    }
}

/// The table rows, by the leaderboard's rank, then any table it doesn't
/// have by position, and how many passed each lesson.
fn tables(src: &Source<'_>, m: &Module, board: &Leaderboard) -> Tables {
    let settings = &src.event.settings;
    let mut lessons: Vec<(&Lesson, bool)> = settings
        .play_scope(m)
        .into_iter()
        .map(|l| (l, false))
        .collect();
    lessons.extend(settings.gated_lessons(m).into_iter().map(|l| (l, true)));
    let play = Window::for_lesson(&src.log, false);
    let gated = Window::for_lesson(&src.log, true);
    let window = |is_gated: bool| if is_gated { gated } else { play };
    let has_hint: HashMap<&str, bool> = lessons
        .iter()
        .map(|(l, _)| (l.key.as_str(), learner_sections(&l.body_md).1.is_some()))
        .collect();
    let ids: HashMap<String, (&str, bool)> = lessons
        .iter()
        .map(|(l, g)| (m.lesson_id(l), (l.key.as_str(), *g)))
        .collect();

    let mut teams: Vec<&Team> = src.teams.iter().collect();
    teams.sort_by_key(|t| (t.position, t.id.clone()));
    let rank_of: HashMap<&str, usize> = board
        .rows
        .iter()
        .map(|r| (r.team_id.as_str(), r.rank))
        .collect();
    teams.sort_by_key(|t| rank_of.get(t.id.as_str()).copied().unwrap_or(usize::MAX));

    let mut passed: HashMap<&str, usize> = HashMap::new();
    let mut rows = Vec::with_capacity(teams.len());
    for t in teams {
        let row = board.rows.iter().find(|r| r.team_id == t.id);
        let solves: HashMap<&str, Option<usize>> = row
            .map(|r| {
                r.solves
                    .iter()
                    .map(|s| (s.lesson.as_str(), s.place))
                    .collect()
            })
            .unwrap_or_default();
        // The table's events that count at all (the scorer's rule).
        let counted: Vec<&Progress> = src
            .events
            .get(&t.id)
            .into_iter()
            .flatten()
            .map(|(_, e)| e)
            .filter(|e| {
                e.device_id == src.server_device
                    && e.learner_id == t.learner_id
                    && e.module_id == m.id
                    && e.module_version == m.version
            })
            .collect();
        // Attempts in scope, inside their lesson's window, not the server's
        // fault: (lesson key, gated, at).
        let attempts: Vec<(&str, bool, &Progress)> = counted
            .iter()
            .filter(|e| e.kind == EventKind::Attempt)
            .filter(|e| e.detail.get("fault").and_then(Value::as_bool) != Some(true))
            .filter_map(|e| {
                let (key, g) = ids.get(&e.lesson_id)?;
                window(*g).contains(e.at).then_some((*key, *g, *e))
            })
            .collect();
        let wrong = |key: &str, g: bool| {
            let id = m.lesson_id(m.lesson(key).expect("a scope lesson"));
            counted
                .iter()
                .filter(|e| is_wrong_answer(e, &id, window(g), src.server_device))
                .count()
        };
        let dots = lessons
            .iter()
            .map(|(l, g)| {
                let key = l.key.as_str();
                if let Some(place) = solves.get(key) {
                    *passed.entry(key).or_default() += 1;
                    return Dot {
                        key: key.to_string(),
                        state: DotState::Passed,
                        place: *place,
                    };
                }
                let tried = attempts.iter().any(|(k, ..)| *k == key);
                let unlocked = tried
                    && has_hint[key]
                    && wrong(key, *g) >= usize::from(settings.hint_unlock_after);
                Dot {
                    key: key.to_string(),
                    state: match (tried, unlocked) {
                        (_, true) => DotState::HintUnlocked,
                        (true, false) => DotState::Attempted,
                        (false, false) => DotState::Untouched,
                    },
                    place: None,
                }
            })
            .collect();
        // The latest attempt: the latest time, then the latest seq (the
        // events are in seq order).
        let latest = attempts
            .iter()
            .enumerate()
            .max_by_key(|(i, (_, _, e))| (e.at, *i))
            .map(|(_, (k, g, _))| (*k, *g));
        let mut members: Vec<Person> = src
            .roster
            .iter()
            .filter(|p| p.team_id.as_deref() == Some(t.id.as_str()))
            .cloned()
            .collect();
        members.sort_by(|a, b| (&a.display_name, &a.user_id).cmp(&(&b.display_name, &b.user_id)));
        rows.push(TableRow {
            team_id: t.id.clone(),
            name: t.name.clone(),
            rank: row.map(|r| r.rank),
            total: row.map_or(0, |r| r.total),
            lessons: dots,
            current: latest.map(|(k, _)| k.to_string()),
            wrong_on_current: latest.map_or(0, |(k, g)| wrong(k, g)),
            last_activity_at: counted.iter().map(|e| e.at).max(),
            members,
        });
    }
    let passed = lessons
        .iter()
        .map(|(l, _)| LessonCount {
            key: l.key.clone(),
            passed: passed.get(l.key.as_str()).copied().unwrap_or(0),
        })
        .collect();
    Tables { rows, passed }
}

/// The latest [`TICKER_ROWS`] transitions, roster changes and awards,
/// newest first. Labels and names are as stored: the console sets them as
/// text, never as markup.
fn ticker(
    log: &[LogRow],
    teams: &HashMap<&str, &str>,
    names: &HashMap<String, String>,
) -> Vec<Tick> {
    let shown = |k: LogKind| {
        matches!(
            k,
            LogKind::Transition
                | LogKind::Award
                | LogKind::Void
                | LogKind::TeamAdded
                | LogKind::TeamRenamed
                | LogKind::MemberAdded
                | LogKind::MemberRemoved
                | LogKind::MemberSeated
        )
    };
    let mut rows: Vec<&LogRow> = log.iter().filter(|r| shown(r.kind)).collect();
    rows.sort_by_key(|r| std::cmp::Reverse(r.seq));
    rows.into_iter()
        .take(TICKER_ROWS)
        .map(|r| {
            let pick = |keys: &[&str]| {
                let mut out = serde_json::Map::new();
                for k in keys {
                    if let Some(v) = r.data.get(*k) {
                        out.insert((*k).to_string(), v.clone());
                    }
                }
                Value::Object(out)
            };
            let detail = match r.kind {
                // `auto`: an automatic close (expiry).
                LogKind::Transition => pick(&["from", "to", "auto"]),
                LogKind::TeamRenamed => pick(&["from", "to"]),
                LogKind::Award => pick(&["points", "label"]),
                LogKind::Void => pick(&["award"]),
                _ => json!({}),
            };
            Tick {
                seq: r.seq,
                at: r.at,
                kind: r.kind,
                table: r
                    .team_id
                    .as_deref()
                    .and_then(|t| teams.get(t))
                    .map(|n| n.to_string()),
                person: r.user_id.as_ref().and_then(|u| names.get(u)).cloned(),
                detail,
            }
        })
        .collect()
}
