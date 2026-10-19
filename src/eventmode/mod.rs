//! Event mode (Plan 2d): a facilitator runs a module as a timed, scored
//! event for tables of learners.
//!
//! This module holds the event's settings and the store: the `em_*`
//! tables in `progress.db`. [`state`] decides transitions and reads the
//! clock back from the log; [`roster`] decides membership and seating.
//! Every write that touches an event, its teams, its roster or its log
//! appends to `em_log` and bumps the event's `version` in the same
//! IMMEDIATE transaction; nothing ever updates or deletes a log row.

pub mod roster;
pub mod state;

use std::collections::HashSet;
use std::fmt;
use std::path::Path;
use std::sync::{Arc, Mutex};

use rusqlite::{params, Connection, OptionalExtension, Transaction, TransactionBehavior};
use serde::{Deserialize, Serialize};

use crate::accounts::{unix_seconds, AccountStore, Clock};
use crate::check::runs_on_server;
use crate::module::{Lesson, Module};

pub use roster::{Member, SeatBy};
pub use state::EventState;

/// Why an event can't include a lesson whose check runs the learner's
/// Python (P4): the check loads the learner's code into its own
/// interpreter, so a table could tamper with its own verdict.
pub const EVENT_PYTHON_REASON: &str =
    "runs your Python inside its check, which events can't score fairly yet";

/// The event-mode rule on top of [`runs_on_server`]: no lesson with an
/// editable `.py` file. Kept in one place so a later plan, with an
/// isolated learner run, can lift it.
pub fn refuse_learner_python(l: &Lesson) -> Result<(), &'static str> {
    if l.editable.iter().any(|f| f.ends_with(".py")) {
        Err(EVENT_PYTHON_REASON)
    } else {
        Ok(())
    }
}

/// Whether a lesson can be played (or gated) in an event on this server.
pub fn runs_in_event(l: &Lesson, sandbox_on: bool) -> Result<(), &'static str> {
    runs_on_server(l, sandbox_on)?;
    refuse_learner_python(l)
}

// ---------------------------------------------------------------- settings

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TeamMode {
    /// The facilitator seats everyone (the default: it needs nothing from the room).
    #[default]
    Assigned,
    /// Members pick their own table until the event starts running.
    SelfSelect,
}

/// The highest value of any [`Points`] number.
pub const MAX_POINTS: u32 = 1000;
/// The highest `hint_unlock_after`.
pub const MAX_HINT_UNLOCK_AFTER: u8 = 10;

/// Scoring numbers (Task 5's rules table). Each is 0–[`MAX_POINTS`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Points {
    pub clue: u32,
    pub clue_bonus: [u32; 3],
    pub accusation: u32,
    pub accusation_bonus: [u32; 3],
    pub optional_goal: u32,
    pub debrief: u32,
}

impl Default for Points {
    fn default() -> Self {
        Points {
            clue: 100,
            clue_bonus: [50, 30, 20],
            accusation: 300,
            accusation_bonus: [300, 200, 100],
            optional_goal: 50,
            debrief: 150,
        }
    }
}

impl Points {
    fn named(&self) -> Vec<(String, u32)> {
        let mut out = vec![
            ("clue".to_string(), self.clue),
            ("accusation".to_string(), self.accusation),
            ("optional_goal".to_string(), self.optional_goal),
            ("debrief".to_string(), self.debrief),
        ];
        for (i, v) in self.clue_bonus.iter().enumerate() {
            out.push((format!("clue_bonus[{i}]"), *v));
        }
        for (i, v) in self.accusation_bonus.iter().enumerate() {
            out.push((format!("accusation_bonus[{i}]"), *v));
        }
        out
    }
}

/// An event's settings. Show answer (off), accusation feedback (count
/// only) and leaderboard visibility (from `revealed`) are fixed event
/// rules, not settings. Unknown keys are rejected.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct EventSettings {
    pub team_mode: TeamMode,
    /// Chapter directories (`02-without-sql`) played for points.
    pub play_chapters: Vec<String>,
    /// Chapter directories hidden until the reveal (the debrief).
    pub gated_chapters: Vec<String>,
    /// The accusation's lesson key; `None` means the play chapters' one
    /// `project` lesson.
    pub accusation: Option<String>,
    pub points: Points,
    /// Wrong answers on a lesson before its hint unlocks (0–10).
    pub hint_unlock_after: u8,
    /// Shown to the room; nothing enforces it.
    pub duration_min: Option<u16>,
}

impl Default for EventSettings {
    fn default() -> Self {
        EventSettings {
            team_mode: TeamMode::Assigned,
            play_chapters: Vec::new(),
            gated_chapters: Vec::new(),
            accusation: None,
            points: Points::default(),
            hint_unlock_after: 2,
            duration_min: Some(20),
        }
    }
}

impl EventSettings {
    /// The defaults for `m`: the module's first chapter whose scope can all
    /// be played on this server, and its last chapter, gated. Validation
    /// still decides; a module with no playable chapter gets its first.
    pub fn default_for(m: &Module, sandbox_on: bool) -> EventSettings {
        let Some((last, rest)) = m.chapters.split_last() else {
            return EventSettings::default();
        };
        let candidate = |c: &str| EventSettings {
            play_chapters: vec![c.to_string()],
            gated_chapters: vec![last.dir.clone()],
            ..EventSettings::default()
        };
        rest.iter()
            .map(|c| candidate(&c.dir))
            .find(|s| s.validate(m, sandbox_on).is_ok())
            .unwrap_or_else(|| candidate(&m.chapters[0].dir))
    }

    fn in_chapters<'a>(chapters: &'a [String]) -> impl Fn(&Lesson) -> bool + 'a {
        move |l| chapters.contains(&l.chapter_dir)
    }

    /// The lessons an event plays (P5): the play chapters' lessons, then
    /// every lesson they `builds_on` that isn't in a gated chapter, in
    /// module order. The gate, the module view, the scorer and the board
    /// all use this.
    pub fn play_scope<'a>(&self, m: &'a Module) -> Vec<&'a Lesson> {
        let in_play = Self::in_chapters(&self.play_chapters);
        let in_gated = Self::in_chapters(&self.gated_chapters);
        let built_on: HashSet<&str> = m
            .lessons()
            .filter(|l| in_play(l))
            .flat_map(|l| l.builds_on.iter().map(String::as_str))
            .collect();
        m.lessons()
            .filter(|l| in_play(l) || (built_on.contains(l.key.as_str()) && !in_gated(l)))
            .collect()
    }

    /// The gated chapters' lessons, in module order.
    pub fn gated_lessons<'a>(&self, m: &'a Module) -> Vec<&'a Lesson> {
        let in_gated = Self::in_chapters(&self.gated_chapters);
        m.lessons().filter(|l| in_gated(l)).collect()
    }

    /// The accusation: the lesson `accusation` names, or the play
    /// chapters' one `project` lesson. `None` when that isn't exactly one.
    pub fn accusation_lesson<'a>(&self, m: &'a Module) -> Option<&'a Lesson> {
        let in_play = Self::in_chapters(&self.play_chapters);
        let mut play = m.lessons().filter(|l| in_play(l));
        match &self.accusation {
            Some(key) => play.find(|l| l.key == *key),
            None => {
                let projects: Vec<&Lesson> = play.filter(|l| l.project).collect();
                (projects.len() == 1).then(|| projects[0])
            }
        }
    }

    /// Whether these settings can run `m` on this server (P7: the web layer
    /// passes whether the sandbox is on). Every problem is listed.
    pub fn validate(&self, m: &Module, sandbox_on: bool) -> Result<(), Vec<String>> {
        let mut errs = Vec::new();
        let chapters: HashSet<&str> = m.chapters.iter().map(|c| c.dir.as_str()).collect();
        for (list, name) in [
            (&self.play_chapters, "play_chapters"),
            (&self.gated_chapters, "gated_chapters"),
        ] {
            if list.is_empty() {
                errs.push(format!("{name} needs at least one chapter"));
            }
            let mut seen = HashSet::new();
            for c in list {
                if !chapters.contains(c.as_str()) {
                    errs.push(format!("{name}: there is no chapter \"{c}\" in {}", m.id));
                }
                if !seen.insert(c) {
                    errs.push(format!("{name} lists \"{c}\" twice"));
                }
            }
        }
        for c in &self.play_chapters {
            if self.gated_chapters.contains(c) {
                errs.push(format!(
                    "\"{c}\" is in both play_chapters and gated_chapters; a chapter is one or the other"
                ));
            }
        }

        let mut lessons = self.play_scope(m);
        lessons.extend(self.gated_lessons(m));
        for l in lessons {
            if let Err(why) = runs_in_event(l, sandbox_on) {
                errs.push(format!(
                    "lesson \"{}\" ({}) can't be in an event: it {}",
                    l.key,
                    l.chapter_dir,
                    why.strip_prefix("this lesson ").unwrap_or(why)
                ));
            }
        }

        if !self.play_chapters.is_empty() && self.accusation_lesson(m).is_none() {
            errs.push(match &self.accusation {
                Some(k) => format!("accusation: there is no lesson \"{k}\" in the play chapters"),
                None => "the play chapters need exactly one accusation (a project lesson); \
                         with more than one, choose it with accusation"
                    .to_string(),
            });
        }

        if self.hint_unlock_after > MAX_HINT_UNLOCK_AFTER {
            errs.push(format!(
                "hint_unlock_after is 0 to {MAX_HINT_UNLOCK_AFTER} (got {})",
                self.hint_unlock_after
            ));
        }
        for (name, v) in self.points.named() {
            if v > MAX_POINTS {
                errs.push(format!("points.{name} is 0 to {MAX_POINTS} (got {v})"));
            }
        }
        if errs.is_empty() {
            Ok(())
        } else {
            Err(errs)
        }
    }
}

// ------------------------------------------------------------------- types

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Event {
    pub id: String,
    pub title: String,
    pub module_id: String,
    pub module_version: String,
    pub settings: EventSettings,
    pub state: EventState,
    pub created_by: String,
    /// Unix seconds.
    pub created_at: i64,
    /// Goes up on every write to the event, its teams, roster or log.
    pub version: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Team {
    /// A UUID v4 (P2).
    pub id: String,
    pub event_id: String,
    pub name: String,
    /// 1-based, in the order teams were added.
    pub position: i64,
    /// `team:<id>`: the identity a table's progress is recorded under.
    pub learner_id: String,
    pub created_at: i64,
}

impl Team {
    pub fn learner_id_for(team_id: &str) -> String {
        format!("team:{team_id}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogKind {
    Transition,
    Award,
    Void,
    TeamAdded,
    TeamRenamed,
    MemberAdded,
    MemberRemoved,
    MemberSeated,
    SettingsChanged,
}

impl LogKind {
    const ALL: [LogKind; 9] = [
        LogKind::Transition,
        LogKind::Award,
        LogKind::Void,
        LogKind::TeamAdded,
        LogKind::TeamRenamed,
        LogKind::MemberAdded,
        LogKind::MemberRemoved,
        LogKind::MemberSeated,
        LogKind::SettingsChanged,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            LogKind::Transition => "transition",
            LogKind::Award => "award",
            LogKind::Void => "void",
            LogKind::TeamAdded => "team_added",
            LogKind::TeamRenamed => "team_renamed",
            LogKind::MemberAdded => "member_added",
            LogKind::MemberRemoved => "member_removed",
            LogKind::MemberSeated => "member_seated",
            LogKind::SettingsChanged => "settings_changed",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.as_str() == s)
    }
}

/// One row of `em_log`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LogRow {
    pub seq: i64,
    pub event_id: String,
    /// Unix seconds from `ServerState.clock` (P9).
    pub at: i64,
    pub actor_user_id: String,
    pub kind: LogKind,
    pub team_id: Option<String>,
    pub user_id: Option<String>,
    pub data: serde_json::Value,
}

#[derive(Debug)]
pub enum EventError {
    /// No such event, team or member (404).
    NotFound(String),
    /// The request is malformed or names something it can't use (400).
    Invalid(Vec<String>),
    /// Not this person's to do (403).
    Forbidden(String),
    /// Not in the event's current state, or clashes with another event (409).
    Conflict(String),
    Db(anyhow::Error),
}

impl EventError {
    /// The HTTP status the web layer answers with.
    pub fn status(&self) -> u16 {
        match self {
            EventError::NotFound(_) => 404,
            EventError::Invalid(_) => 400,
            EventError::Forbidden(_) => 403,
            EventError::Conflict(_) => 409,
            EventError::Db(_) => 500,
        }
    }
}

impl fmt::Display for EventError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EventError::NotFound(m) | EventError::Forbidden(m) | EventError::Conflict(m) => {
                write!(f, "{m}")
            }
            EventError::Invalid(errs) => write!(f, "{}", errs.join("; ")),
            EventError::Db(e) => write!(f, "events database: {e}"),
        }
    }
}

impl std::error::Error for EventError {}

impl From<rusqlite::Error> for EventError {
    fn from(e: rusqlite::Error) -> Self {
        EventError::Db(e.into())
    }
}

impl From<serde_json::Error> for EventError {
    fn from(e: serde_json::Error) -> Self {
        EventError::Db(e.into())
    }
}

impl From<crate::accounts::AccountError> for EventError {
    fn from(e: crate::accounts::AccountError) -> Self {
        EventError::Db(e.into())
    }
}

pub type EventResult<T> = Result<T, EventError>;

// ------------------------------------------------------------------- store

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS em_events (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    module_id TEXT NOT NULL,
    module_version TEXT NOT NULL,
    settings_json TEXT NOT NULL,
    state TEXT NOT NULL
        CHECK (state IN ('draft', 'lobby', 'running', 'paused', 'revealed', 'closed')),
    created_by TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    version INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS em_teams (
    id TEXT PRIMARY KEY,
    event_id TEXT NOT NULL REFERENCES em_events (id),
    name TEXT NOT NULL,
    position INTEGER NOT NULL,
    learner_id TEXT NOT NULL UNIQUE,
    created_at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS em_members (
    event_id TEXT NOT NULL REFERENCES em_events (id),
    user_id TEXT NOT NULL,
    team_id TEXT REFERENCES em_teams (id),
    added_by TEXT NOT NULL,
    added_at INTEGER NOT NULL,
    seated_at INTEGER,
    PRIMARY KEY (event_id, user_id)
);
CREATE INDEX IF NOT EXISTS em_members_user ON em_members (user_id);
CREATE TABLE IF NOT EXISTS em_log (
    seq INTEGER PRIMARY KEY AUTOINCREMENT,
    event_id TEXT NOT NULL REFERENCES em_events (id),
    at INTEGER NOT NULL,
    actor_user_id TEXT NOT NULL,
    kind TEXT NOT NULL CHECK (kind IN ('transition', 'award', 'void', 'team_added',
        'team_renamed', 'member_added', 'member_removed', 'member_seated', 'settings_changed')),
    team_id TEXT,
    user_id TEXT,
    data_json TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS em_log_event ON em_log (event_id, seq);
CREATE TRIGGER IF NOT EXISTS em_log_no_update BEFORE UPDATE ON em_log
BEGIN SELECT RAISE(ABORT, 'em_log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS em_log_no_delete BEFORE DELETE ON em_log
BEGIN SELECT RAISE(ABORT, 'em_log is append-only'); END;
";

const SELECT_EVENT: &str = "SELECT id, title, module_id, module_version, settings_json, state, \
     created_by, created_at, version FROM em_events";
const SELECT_TEAM: &str =
    "SELECT id, event_id, name, position, learner_id, created_at FROM em_teams";

pub struct EventStore {
    conn: Mutex<Connection>,
    accounts: Arc<AccountStore>,
    clock: Arc<dyn Clock>,
}

impl EventStore {
    /// Opens `progress.db` through `db::open` and creates the `em_*` tables.
    /// `clock` is `ServerState.clock`, so log times agree with progress
    /// events under an injected clock (P9).
    pub fn open(
        path: &Path,
        accounts: Arc<AccountStore>,
        clock: Arc<dyn Clock>,
    ) -> anyhow::Result<Self> {
        let mut conn = crate::db::open(path)?;
        crate::db::create_schema(&mut conn, SCHEMA)?;
        Ok(EventStore {
            conn: Mutex::new(conn),
            accounts,
            clock,
        })
    }

    fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn now(&self) -> i64 {
        unix_seconds(self.clock.now())
    }

    /// Runs `f` in one IMMEDIATE transaction, committed only on `Ok`.
    fn write<T>(&self, f: impl FnOnce(&Transaction<'_>, i64) -> EventResult<T>) -> EventResult<T> {
        let now = self.now();
        let mut conn = self.conn();
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let out = f(&tx, now)?;
        tx.commit()?;
        Ok(out)
    }

    /// Creates a draft event for `m`. The settings must validate.
    pub fn create(
        &self,
        title: &str,
        m: &Module,
        settings: EventSettings,
        sandbox_on: bool,
        by: &str,
    ) -> EventResult<Event> {
        let title = title.trim();
        if title.is_empty() {
            return Err(EventError::Invalid(vec!["an event needs a title".into()]));
        }
        settings
            .validate(m, sandbox_on)
            .map_err(EventError::Invalid)?;
        let event = Event {
            id: uuid::Uuid::new_v4().to_string(),
            title: title.to_string(),
            module_id: m.id.clone(),
            module_version: m.version.clone(),
            settings,
            state: EventState::Draft,
            created_by: by.to_string(),
            created_at: self.now(),
            version: 1,
        };
        self.write(|tx, _| {
            tx.execute(
                "INSERT INTO em_events (id, title, module_id, module_version, settings_json, \
                 state, created_by, created_at, version) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    event.id,
                    event.title,
                    event.module_id,
                    event.module_version,
                    serde_json::to_string(&event.settings)?,
                    event.state.as_str(),
                    event.created_by,
                    event.created_at,
                    event.version,
                ],
            )?;
            Ok(())
        })?;
        Ok(event)
    }

    pub fn get(&self, id: &str) -> EventResult<Event> {
        get_event(&self.conn(), id)
    }

    /// Every event, newest first.
    pub fn list(&self) -> EventResult<Vec<Event>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(&format!("{SELECT_EVENT} ORDER BY created_at DESC, id"))?;
        let rows = stmt.query_map([], event_from_row)?;
        rows.map(|r| r?).collect()
    }

    /// Replaces the settings, in `draft` or `lobby` only. `m` must be the
    /// event's module.
    pub fn set_settings(
        &self,
        id: &str,
        m: &Module,
        settings: EventSettings,
        sandbox_on: bool,
        by: &str,
    ) -> EventResult<Event> {
        self.write(|tx, now| {
            let ev = get_event(tx, id)?;
            if !matches!(ev.state, EventState::Draft | EventState::Lobby) {
                return Err(EventError::Conflict(format!(
                    "settings can only change before the event starts (it is {})",
                    ev.state.as_str()
                )));
            }
            if m.id != ev.module_id {
                return Err(EventError::Invalid(vec![format!(
                    "this event plays {}, not {}",
                    ev.module_id, m.id
                )]));
            }
            settings
                .validate(m, sandbox_on)
                .map_err(EventError::Invalid)?;
            let json = serde_json::to_string(&settings)?;
            tx.execute(
                "UPDATE em_events SET settings_json = ?2 WHERE id = ?1",
                params![id, json],
            )?;
            record(
                tx,
                &Record {
                    event_id: id,
                    at: now,
                    actor: by,
                    kind: LogKind::SettingsChanged,
                    team_id: None,
                    user_id: None,
                    data: serde_json::to_value(&settings)?,
                },
            )?;
            get_event(tx, id)
        })
    }

    /// Moves the event to `to`, if [`state::transition`] allows it. Opening
    /// the lobby also checks that no member is in another live event.
    pub fn transition(&self, id: &str, to: EventState, by: &str) -> EventResult<Event> {
        self.write(|tx, now| {
            let ev = get_event(tx, id)?;
            state::transition(ev.state, to).map_err(|e| EventError::Conflict(e.to_string()))?;
            if to == EventState::Lobby {
                roster::check_no_other_live_event(tx, &self.accounts, id)?;
            }
            tx.execute(
                "UPDATE em_events SET state = ?2 WHERE id = ?1",
                params![id, to.as_str()],
            )?;
            record(
                tx,
                &Record {
                    event_id: id,
                    at: now,
                    actor: by,
                    kind: LogKind::Transition,
                    team_id: None,
                    user_id: None,
                    data: serde_json::json!({ "from": ev.state.as_str(), "to": to.as_str() }),
                },
            )?;
            get_event(tx, id)
        })
    }

    /// Closes the event (from any state but `closed`). Its members then act
    /// as themselves again; the roster, teams, log and results stay.
    pub fn close(&self, id: &str, by: &str) -> EventResult<Event> {
        self.transition(id, EventState::Closed, by)
    }

    /// Adds a table. `name` defaults to "Table <position>". Not after the
    /// reveal.
    pub fn add_team(&self, id: &str, name: Option<&str>, by: &str) -> EventResult<Team> {
        self.write(|tx, now| {
            let ev = get_event(tx, id)?;
            if !ev.state.before_reveal() {
                return Err(EventError::Conflict(format!(
                    "tables can't be added once the event is {}",
                    ev.state.as_str()
                )));
            }
            let position: i64 = tx.query_row(
                "SELECT COALESCE(MAX(position), 0) + 1 FROM em_teams WHERE event_id = ?1",
                [id],
                |r| r.get(0),
            )?;
            let name = match name.map(str::trim) {
                Some("") => return Err(EventError::Invalid(vec!["a table needs a name".into()])),
                Some(n) => n.to_string(),
                None => format!("Table {position}"),
            };
            let team_id = uuid::Uuid::new_v4().to_string();
            let team = Team {
                learner_id: Team::learner_id_for(&team_id),
                id: team_id,
                event_id: id.to_string(),
                name,
                position,
                created_at: now,
            };
            tx.execute(
                "INSERT INTO em_teams (id, event_id, name, position, learner_id, created_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    team.id,
                    team.event_id,
                    team.name,
                    team.position,
                    team.learner_id,
                    team.created_at
                ],
            )?;
            record(
                tx,
                &Record {
                    event_id: id,
                    at: now,
                    actor: by,
                    kind: LogKind::TeamAdded,
                    team_id: Some(&team.id),
                    user_id: None,
                    data: serde_json::json!({ "name": team.name, "position": team.position }),
                },
            )?;
            Ok(team)
        })
    }

    /// Renames a table, at any point before the event closes.
    pub fn rename_team(&self, id: &str, team_id: &str, name: &str, by: &str) -> EventResult<Team> {
        let name = name.trim();
        if name.is_empty() {
            return Err(EventError::Invalid(vec!["a table needs a name".into()]));
        }
        self.write(|tx, now| {
            let ev = get_event(tx, id)?;
            if ev.state == EventState::Closed {
                return Err(EventError::Conflict("the event is closed".into()));
            }
            let old = get_team(tx, id, team_id)?;
            tx.execute(
                "UPDATE em_teams SET name = ?2 WHERE id = ?1",
                params![team_id, name],
            )?;
            record(
                tx,
                &Record {
                    event_id: id,
                    at: now,
                    actor: by,
                    kind: LogKind::TeamRenamed,
                    team_id: Some(team_id),
                    user_id: None,
                    data: serde_json::json!({ "from": old.name, "to": name }),
                },
            )?;
            get_team(tx, id, team_id)
        })
    }

    /// The event's tables, by position.
    pub fn teams(&self, id: &str) -> EventResult<Vec<Team>> {
        let conn = self.conn();
        get_event(&conn, id)?;
        let mut stmt = conn.prepare(&format!(
            "{SELECT_TEAM} WHERE event_id = ?1 ORDER BY position"
        ))?;
        let rows = stmt.query_map([id], team_from_row)?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// The event's log, oldest first.
    pub fn log(&self, id: &str) -> EventResult<Vec<LogRow>> {
        let conn = self.conn();
        get_event(&conn, id)?;
        let mut stmt = conn.prepare(
            "SELECT seq, event_id, at, actor_user_id, kind, team_id, user_id, data_json \
             FROM em_log WHERE event_id = ?1 ORDER BY seq",
        )?;
        let rows = stmt.query_map([id], |r| {
            Ok((
                LogRow {
                    seq: r.get(0)?,
                    event_id: r.get(1)?,
                    at: r.get(2)?,
                    actor_user_id: r.get(3)?,
                    kind: LogKind::Transition,
                    team_id: r.get(5)?,
                    user_id: r.get(6)?,
                    data: serde_json::Value::Null,
                },
                r.get::<_, String>(4)?,
                r.get::<_, String>(7)?,
            ))
        })?;
        rows.map(|row| {
            let (mut row, kind, data) = row?;
            row.kind = LogKind::parse(&kind)
                .ok_or_else(|| EventError::Db(anyhow::anyhow!("unknown log kind {kind:?}")))?;
            row.data = serde_json::from_str(&data)?;
            Ok(row)
        })
        .collect()
    }
}

// ------------------------------------------------------- shared row access

/// One log row to append, with the event's version bump.
pub(crate) struct Record<'a> {
    pub event_id: &'a str,
    pub at: i64,
    pub actor: &'a str,
    pub kind: LogKind,
    pub team_id: Option<&'a str>,
    pub user_id: Option<&'a str>,
    pub data: serde_json::Value,
}

/// Appends `r` to `em_log` and bumps the event's version: every write
/// goes through here, inside its transaction.
pub(crate) fn record(tx: &Transaction<'_>, r: &Record<'_>) -> EventResult<()> {
    tx.execute(
        "INSERT INTO em_log (event_id, at, actor_user_id, kind, team_id, user_id, data_json) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            r.event_id,
            r.at,
            r.actor,
            r.kind.as_str(),
            r.team_id,
            r.user_id,
            serde_json::to_string(&r.data)?
        ],
    )?;
    tx.execute(
        "UPDATE em_events SET version = version + 1 WHERE id = ?1",
        [r.event_id],
    )?;
    Ok(())
}

pub(crate) fn get_event(conn: &Connection, id: &str) -> EventResult<Event> {
    conn.query_row(
        &format!("{SELECT_EVENT} WHERE id = ?1"),
        [id],
        event_from_row,
    )
    .optional()?
    .ok_or_else(|| EventError::NotFound("no such event".into()))?
}

pub(crate) fn get_team(conn: &Connection, event_id: &str, team_id: &str) -> EventResult<Team> {
    conn.query_row(
        &format!("{SELECT_TEAM} WHERE id = ?1 AND event_id = ?2"),
        [team_id, event_id],
        team_from_row,
    )
    .optional()?
    .ok_or_else(|| EventError::NotFound("no such table in this event".into()))
}

/// Reads an event row; the inner result carries a bad stored value.
fn event_from_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<EventResult<Event>> {
    let settings: String = r.get(4)?;
    let state: String = r.get(5)?;
    let base = (
        r.get::<_, String>(0)?,
        r.get::<_, String>(1)?,
        r.get::<_, String>(2)?,
        r.get::<_, String>(3)?,
        r.get::<_, String>(6)?,
        r.get::<_, i64>(7)?,
        r.get::<_, i64>(8)?,
    );
    Ok((|| {
        let (id, title, module_id, module_version, created_by, created_at, version) = base;
        Ok(Event {
            settings: serde_json::from_str(&settings)?,
            state: EventState::parse(&state)
                .ok_or_else(|| EventError::Db(anyhow::anyhow!("unknown event state {state:?}")))?,
            id,
            title,
            module_id,
            module_version,
            created_by,
            created_at,
            version,
        })
    })())
}

pub(crate) fn team_from_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Team> {
    Ok(Team {
        id: r.get(0)?,
        event_id: r.get(1)?,
        name: r.get(2)?,
        position: r.get(3)?,
        learner_id: r.get(4)?,
        created_at: r.get(5)?,
    })
}
