//! Event mode (Plan 2d): a facilitator runs a module as a timed, scored
//! event for tables of learners.
//!
//! This module holds the store: the `em_*` tables in `progress.db`.
//! [`settings`] holds the event's settings and their validation;
//! [`state`] decides transitions and reads the clock back from the log;
//! [`roster`] decides membership and seating; [`identity`] says who a
//! person acts as on a module, [`gate`] applies the event's rules to
//! each lesson request, [`score`] reads the leaderboard back from
//! progress events and the log, [`final_board`] keeps a closed event's
//! board as it stood at the close, [`board`] builds and caches the
//! facilitator's live board by change token, and [`presence`] keeps who
//! is polling, in memory. [`expiry`] closes an event left live for a
//! day. [`deletion`] deletes a test event (Plan 2d.1).
//! Every write that touches an event, its teams, its roster or its log
//! appends to `em_log` and bumps the event's `version` in the same
//! IMMEDIATE transaction; nothing ever updates or deletes a log row. The
//! one exception is deleting a test event, which marks it in
//! `em_deleted_events` instead (its log rows, and so its row, stay).

pub mod awards;
pub mod board;
pub mod deletion;
pub mod expiry;
pub mod final_board;
pub mod gate;
pub mod hints;
pub mod identity;
pub mod presence;
pub mod roster;
pub mod score;
pub mod settings;
pub mod state;

use std::fmt;
use std::path::Path;
use std::sync::atomic::AtomicI64;
use std::sync::{Arc, Mutex};

use rusqlite::{params, Connection, OptionalExtension, Transaction, TransactionBehavior};
use serde::{Deserialize, Serialize};

use crate::accounts::{unix_seconds, AccountStore, Clock};
use crate::check::runs_on_server;
use crate::module::{Lesson, Module};

pub use roster::{Member, ModuleEvent, SeatBy};
pub use settings::{BonusMode, EventSettings, Points, TeamMode, MAX_HINT_UNLOCK_AFTER, MAX_POINTS};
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

/// The most tables an event has.
pub const MAX_TABLES: usize = 30;
/// The longest table name, in characters.
pub const MAX_TEAM_NAME_CHARS: usize = 40;
/// The longest event title, in characters.
pub const MAX_TITLE_CHARS: usize = 80;

/// `raw` trimmed, if it is 1 to `max` characters with no control
/// characters; otherwise why not, naming `what`.
fn checked_name(raw: &str, max: usize, what: &str) -> EventResult<String> {
    let name = raw.trim();
    let n = name.chars().count();
    if !(1..=max).contains(&n) || name.chars().any(char::is_control) {
        return Err(EventError::Invalid(vec![format!(
            "{what} is 1 to {max} characters"
        )]));
    }
    Ok(name.to_string())
}

fn team_name(raw: &str) -> EventResult<String> {
    checked_name(raw, MAX_TEAM_NAME_CHARS, "A table's name")
}

fn event_title(raw: &str) -> EventResult<String> {
    checked_name(raw, MAX_TITLE_CHARS, "An event's title")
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

/// An event in a listing whose stored row this binary can't read: its id,
/// its title if that much reads, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnreadableEvent {
    pub id: String,
    pub title: Option<String>,
    pub reason: String,
}

/// An event with the size of its room, for the facilitator's list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventSummary {
    pub event: Event,
    pub tables: i64,
    pub members: i64,
    /// For a live event: when it was last opened, started or resumed.
    pub live_since: Option<i64>,
    /// For a live event: when it closes itself if nothing changes
    /// ([`expiry::auto_close_at`]).
    pub auto_close_at: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogKind {
    /// The event was made (its title, module and settings).
    EventCreated,
    TitleChanged,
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
    const ALL: [LogKind; 11] = [
        LogKind::EventCreated,
        LogKind::TitleChanged,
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
            LogKind::EventCreated => "event_created",
            LogKind::TitleChanged => "title_changed",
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
    /// Not open to this person yet, such as a member not seated (423).
    Locked(String),
    /// Not in the event's current state, or clashes with another event (409).
    Conflict(String),
    /// The event's stored row has a value this binary can't read, most
    /// likely written by a newer version (409). Only that event is
    /// affected: listings show it as unreadable.
    Unreadable(String),
    Db(anyhow::Error),
}

impl EventError {
    /// The HTTP status the web layer answers with.
    pub fn status(&self) -> u16 {
        match self {
            EventError::NotFound(_) => 404,
            EventError::Invalid(_) => 400,
            EventError::Forbidden(_) => 403,
            EventError::Locked(_) => 423,
            EventError::Conflict(_) | EventError::Unreadable(_) => 409,
            EventError::Db(_) => 500,
        }
    }
}

impl fmt::Display for EventError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EventError::NotFound(m)
            | EventError::Forbidden(m)
            | EventError::Locked(m)
            | EventError::Conflict(m)
            | EventError::Unreadable(m) => write!(f, "{m}"),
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
    kind TEXT NOT NULL CHECK (kind IN ('event_created', 'title_changed', 'transition',
        'award', 'void', 'team_added', 'team_renamed', 'member_added', 'member_removed',
        'member_seated', 'settings_changed')),
    team_id TEXT,
    user_id TEXT,
    data_json TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS em_log_event ON em_log (event_id, seq);
CREATE TRIGGER IF NOT EXISTS em_log_no_update BEFORE UPDATE ON em_log
BEGIN SELECT RAISE(ABORT, 'em_log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS em_log_no_delete BEFORE DELETE ON em_log
BEGIN SELECT RAISE(ABORT, 'em_log is append-only'); END;
CREATE TABLE IF NOT EXISTS em_final_boards (
    event_id TEXT PRIMARY KEY REFERENCES em_events (id),
    at INTEGER NOT NULL,
    board_json TEXT NOT NULL
);
CREATE TRIGGER IF NOT EXISTS em_final_boards_no_update BEFORE UPDATE ON em_final_boards
BEGIN SELECT RAISE(ABORT, 'a final board never changes'); END;
CREATE TABLE IF NOT EXISTS em_deleted_events (
    event_id TEXT PRIMARY KEY REFERENCES em_events (id),
    at INTEGER NOT NULL,
    actor_user_id TEXT NOT NULL,
    data_json TEXT NOT NULL
);
CREATE TRIGGER IF NOT EXISTS em_deleted_events_no_update BEFORE UPDATE ON em_deleted_events
BEGIN SELECT RAISE(ABORT, 'a deleted event stays deleted'); END;
CREATE TRIGGER IF NOT EXISTS em_deleted_events_no_delete BEFORE DELETE ON em_deleted_events
BEGIN SELECT RAISE(ABORT, 'a deleted event stays deleted'); END;
";

const SELECT_EVENT: &str = "SELECT id, title, module_id, module_version, settings_json, state, \
     created_by, created_at, version FROM em_events";
/// Leaves out the events marked deleted ([`deletion`]): their rows stay,
/// because their log rows can't go, but nothing reads them as events.
const NOT_DELETED: &str = "id NOT IN (SELECT event_id FROM em_deleted_events)";
const SELECT_TEAM: &str =
    "SELECT id, event_id, name, position, learner_id, created_at FROM em_teams";

/// Where the store writes audit lines that no request makes (an
/// automatic close): the server's log.
pub type AuditSink = Arc<dyn Fn(String) + Send + Sync>;

pub struct EventStore {
    conn: Mutex<Connection>,
    accounts: Arc<AccountStore>,
    clock: Arc<dyn Clock>,
    audit: Option<AuditSink>,
    /// When [`expiry`] next needs to look (Unix seconds): the earliest
    /// live event's auto-close, or 0 after a write.
    next_auto_close: AtomicI64,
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
            audit: None,
            next_auto_close: AtomicI64::new(0),
        })
    }

    /// This store, writing its own audit lines (an automatic close) to
    /// `sink`.
    pub fn with_audit(mut self, sink: AuditSink) -> Self {
        self.audit = Some(sink);
        self
    }

    fn audit(&self, line: String) {
        if let Some(sink) = &self.audit {
            sink(line);
        }
    }

    fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn now(&self) -> i64 {
        unix_seconds(self.clock.now())
    }

    /// Runs `f` in one IMMEDIATE transaction, committed only on `Ok`. The
    /// clock is read once the transaction holds the write lock, so log
    /// times never run backwards against `seq`. Events left idle (a day,
    /// or a week while paused) are closed first ([`expiry`]).
    fn write<T>(&self, f: impl FnOnce(&Transaction<'_>, i64) -> EventResult<T>) -> EventResult<T> {
        self.close_idle_if_due()?;
        let mut conn = self.conn();
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let now = self.now();
        let out = f(&tx, now)?;
        tx.commit()?;
        self.auto_close_unknown();
        Ok(out)
    }

    /// Creates a draft event for `m`, with no tables. The settings must
    /// validate.
    pub fn create(
        &self,
        title: &str,
        m: &Module,
        settings: EventSettings,
        sandbox_on: bool,
        by: &str,
    ) -> EventResult<Event> {
        self.create_with_tables(title, m, settings, sandbox_on, &[], by)
            .map(|(event, _)| event)
    }

    /// Creates a draft event for `m` with a table for each of `tables`
    /// (names), all in one transaction. The settings must validate. Returns
    /// the event and its tables as the transaction wrote them.
    pub fn create_with_tables(
        &self,
        title: &str,
        m: &Module,
        settings: EventSettings,
        sandbox_on: bool,
        tables: &[String],
        by: &str,
    ) -> EventResult<(Event, Vec<Team>)> {
        let title = event_title(title)?;
        settings
            .validate(m, sandbox_on)
            .map_err(EventError::Invalid)?;
        if tables.len() > MAX_TABLES {
            return Err(EventError::Invalid(vec![format!(
                "An event has at most {MAX_TABLES} tables"
            )]));
        }
        let names = tables
            .iter()
            .map(|n| team_name(n))
            .collect::<EventResult<Vec<_>>>()?;
        self.write(|tx, now| {
            let id = uuid::Uuid::new_v4().to_string();
            tx.execute(
                "INSERT INTO em_events (id, title, module_id, module_version, settings_json, \
                 state, created_by, created_at, version) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 1)",
                params![
                    id,
                    title,
                    m.id,
                    m.version,
                    serde_json::to_string(&settings)?,
                    EventState::Draft.as_str(),
                    by,
                    now,
                ],
            )?;
            record(
                tx,
                &Record {
                    event_id: &id,
                    at: now,
                    actor: by,
                    kind: LogKind::EventCreated,
                    team_id: None,
                    user_id: None,
                    data: serde_json::json!({
                        "title": title,
                        "module_id": m.id,
                        "module_version": m.version,
                        "settings": settings,
                    }),
                },
            )?;
            let teams = names
                .iter()
                .map(|name| insert_team(tx, &id, Some(name), now, by))
                .collect::<EventResult<Vec<_>>>()?;
            Ok((get_event(tx, &id)?, teams))
        })
    }

    pub fn get(&self, id: &str) -> EventResult<Event> {
        self.close_idle_if_due()?;
        get_event(&self.conn(), id)
    }

    /// Every event, newest first.
    pub fn list(&self) -> EventResult<Vec<Event>> {
        self.close_idle_if_due()?;
        let conn = self.conn();
        let mut stmt = conn.prepare(&format!(
            "{SELECT_EVENT} WHERE {NOT_DELETED} ORDER BY created_at DESC, rowid DESC"
        ))?;
        let rows = stmt.query_map([], event_from_row)?;
        rows.map(|r| r?).collect()
    }

    /// Every event, newest first, with its number of tables and members.
    /// An event whose row this binary can't read is listed as an
    /// [`UnreadableEvent`] instead of failing the whole list.
    pub fn summaries(&self) -> EventResult<Vec<Result<EventSummary, UnreadableEvent>>> {
        self.close_idle_if_due()?;
        // Each live event's "live since" and last change.
        let live_since: std::collections::HashMap<String, (i64, i64)> = {
            let conn = self.conn();
            let mut stmt = conn.prepare(expiry::LIVE_SINCE)?;
            let rows = stmt.query_map([], |r| Ok((r.get(0)?, (r.get(3)?, r.get(4)?))))?;
            rows.collect::<Result<_, _>>()?
        };
        let conn = self.conn();
        // The columns of SELECT_EVENT, then the two counts.
        let mut stmt = conn.prepare(&format!(
            "SELECT id, title, module_id, module_version, settings_json, state, created_by, \
             created_at, version, \
             (SELECT COUNT(*) FROM em_teams t WHERE t.event_id = em_events.id), \
             (SELECT COUNT(*) FROM em_members m WHERE m.event_id = em_events.id) \
             FROM em_events WHERE {NOT_DELETED} ORDER BY created_at DESC, rowid DESC"
        ))?;
        let rows = stmt.query_map([], |r| {
            Ok((
                event_from_row(r)?,
                r.get::<_, i64>(9)?,
                r.get::<_, i64>(10)?,
                // Read on their own, for a row that doesn't read whole.
                r.get::<_, String>(0)?,
                r.get::<_, String>(1).ok(),
            ))
        })?;
        rows.map(|row| {
            let (event, tables, members, id, title) = row?;
            Ok(match event {
                Ok(event) => Ok(EventSummary {
                    live_since: live_since.get(&event.id).map(|l| l.0),
                    auto_close_at: live_since
                        .get(&event.id)
                        .map(|l| expiry::auto_close_at(event.state, l.1)),
                    event,
                    tables,
                    members,
                }),
                Err(e) => Err(UnreadableEvent {
                    id,
                    title,
                    reason: e.to_string(),
                }),
            })
        })
        .collect()
    }

    /// The event, its tables and its roster, read together.
    pub fn detail(&self, id: &str) -> EventResult<(Event, Vec<Team>, Vec<roster::Member>)> {
        self.close_idle_if_due()?;
        let conn = self.conn();
        let event = get_event(&conn, id)?;
        let teams = teams_of(&conn, id)?;
        let members = roster::members_of(&conn, id)?;
        Ok((event, teams, members))
    }

    /// Changes the title (until the event closes) and lays `patch` over
    /// the settings ([`EventSettings::patched`]; in `draft` or `lobby`
    /// only, validated again against `m`, the event's module), in one
    /// transaction: a refused part changes nothing. A part that changes
    /// nothing writes nothing (no log row, no version bump); the flag says
    /// whether anything changed. Stored setting keys this binary doesn't
    /// know (from a newer one) are kept.
    pub fn update(
        &self,
        id: &str,
        m: Option<&Module>,
        title: Option<&str>,
        patch: Option<&serde_json::Value>,
        sandbox_on: bool,
        by: &str,
    ) -> EventResult<(Event, bool)> {
        let title = title.map(event_title).transpose()?;
        self.write(|tx, now| {
            let ev = get_event(tx, id)?;
            if ev.state == EventState::Closed {
                return Err(EventError::Conflict("The event is closed".into()));
            }
            let settings = match patch {
                None => None,
                Some(patch) => {
                    if !matches!(ev.state, EventState::Draft | EventState::Lobby) {
                        return Err(EventError::Conflict(format!(
                            "Settings and points can only change before the event starts (it is {})",
                            ev.state.as_str()
                        )));
                    }
                    let m = m.filter(|m| m.id == ev.module_id).ok_or_else(|| {
                        EventError::Invalid(vec![format!(
                            "This event's settings are checked against {}",
                            ev.module_id
                        )])
                    })?;
                    let settings = ev.settings.patched(patch).map_err(EventError::Invalid)?;
                    settings
                        .validate(m, sandbox_on)
                        .map_err(EventError::Invalid)?;
                    Some(settings).filter(|s| *s != ev.settings)
                }
            };
            if let Some(s) = &settings {
                self.check_real_roster(tx, &ev, s)?;
            }
            // Before the start, the event follows the course as loaded now,
            // when its settings (the new ones, if any) still fit it.
            let followed = match m.filter(|m| m.id == ev.module_id) {
                Some(m) if matches!(ev.state, EventState::Draft | EventState::Lobby) => {
                    let effective = settings.as_ref().unwrap_or(&ev.settings);
                    matches!(
                        follow_course(tx, now, &ev, effective, m, sandbox_on, by)?,
                        Follow::Moved
                    )
                }
                _ => false,
            };
            let title = title.as_ref().filter(|t| **t != ev.title);
            if let Some(title) = title {
                tx.execute(
                    "UPDATE em_events SET title = ?2 WHERE id = ?1",
                    params![id, title],
                )?;
                record(
                    tx,
                    &Record {
                        event_id: id,
                        at: now,
                        actor: by,
                        kind: LogKind::TitleChanged,
                        team_id: None,
                        user_id: None,
                        data: serde_json::json!({ "from": ev.title, "to": title }),
                    },
                )?;
            }
            if let Some(settings) = &settings {
                let stored: String = tx.query_row(
                    "SELECT settings_json FROM em_events WHERE id = ?1",
                    [id],
                    |r| r.get(0),
                )?;
                let stored: serde_json::Value = serde_json::from_str(&stored)?;
                let json = settings::merged(&stored, &serde_json::to_value(settings)?);
                tx.execute(
                    "UPDATE em_events SET settings_json = ?2 WHERE id = ?1",
                    params![id, json.to_string()],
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
                        data: serde_json::to_value(settings)?,
                    },
                )?;
            }
            let changed = title.is_some() || settings.is_some() || followed;
            Ok((get_event(tx, id)?, changed))
        })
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
                    "Settings can only change before the event starts (it is {})",
                    ev.state.as_str()
                )));
            }
            if m.id != ev.module_id {
                return Err(EventError::Invalid(vec![format!(
                    "This event plays {}, not {}",
                    ev.module_id, m.id
                )]));
            }
            settings
                .validate(m, sandbox_on)
                .map_err(EventError::Invalid)?;
            self.check_real_roster(tx, &ev, &settings)?;
            // Checked against the course as loaded now, so it follows it.
            follow_course(tx, now, &ev, &settings, m, sandbox_on, by)?;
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

    /// A test event becomes a real one (`settings` turns `test` off) only
    /// when everyone on its roster could play a real one: 409 naming the
    /// accounts whose roles were all removed after they were seated.
    fn check_real_roster(
        &self,
        tx: &Transaction<'_>,
        ev: &Event,
        settings: &EventSettings,
    ) -> EventResult<()> {
        if !ev.settings.test || settings.test {
            return Ok(());
        }
        let names = roster::non_learners(tx, &self.accounts, &ev.id)?;
        if names.is_empty() {
            return Ok(());
        }
        let has = if names.len() == 1 { "has" } else { "have" };
        Err(EventError::Conflict(format!(
            "{} no longer {has} a role; remove them first",
            names.join(", ")
        )))
    }

    /// Moves the event to `to`, if [`state::transition`] allows it. Opening
    /// the lobby also checks that no member is in another live event.
    ///
    /// Opening the lobby and Start also bring the event to the course as
    /// loaded now (`loaded`, the module set's copy of it, if any): when its
    /// version moved since the event was set up, the settings are checked
    /// against it again; they fit, and the event follows it (a log row
    /// says so), or they don't, and the move is 409 naming what no longer
    /// fits. Neither opens without the module loaded. From `running` on the
    /// event keeps the version it started with.
    pub fn transition(
        &self,
        id: &str,
        to: EventState,
        loaded: Option<&Module>,
        sandbox_on: bool,
        by: &str,
    ) -> EventResult<Event> {
        self.write(|tx, now| {
            let ev = get_event(tx, id)?;
            state::transition(ev.state, to).map_err(|e| EventError::Conflict(e.to_string()))?;
            if matches!(to, EventState::Lobby | EventState::Running)
                && matches!(ev.state, EventState::Draft | EventState::Lobby)
            {
                let m = loaded.filter(|m| m.id == ev.module_id).ok_or_else(|| {
                    EventError::Conflict(format!(
                        "The module {} isn't loaded on this server, so the event can't open",
                        ev.module_id
                    ))
                })?;
                if let Follow::NoLongerFits(errs) =
                    follow_course(tx, now, &ev, &ev.settings, m, sandbox_on, by)?
                {
                    return Err(EventError::Conflict(course_changed(&ev, m, &errs)));
                }
            }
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
        self.transition(id, EventState::Closed, None, false, by)
    }

    /// Before the start (`draft` or `lobby`), brings the event to `loaded`,
    /// the course as loaded now, as [`transition`](Self::transition) does
    /// on opening, for the facilitator's reads. Returns the event and, when
    /// its settings no longer fit the course, what doesn't fit (nothing is
    /// written then: Start says so). Any other state, another module or
    /// none loaded leaves the event as it is.
    pub fn follow_loaded(
        &self,
        id: &str,
        loaded: Option<&Module>,
        sandbox_on: bool,
        by: &str,
    ) -> EventResult<(Event, Option<String>)> {
        let ev = self.get(id)?;
        let m = match loaded {
            Some(m)
                if m.id == ev.module_id
                    && m.version != ev.module_version
                    && matches!(ev.state, EventState::Draft | EventState::Lobby) =>
            {
                m
            }
            _ => return Ok((ev, None)),
        };
        self.write(|tx, now| {
            let ev = get_event(tx, id)?;
            if !matches!(ev.state, EventState::Draft | EventState::Lobby) {
                return Ok((ev, None));
            }
            let why = match follow_course(tx, now, &ev, &ev.settings, m, sandbox_on, by)? {
                Follow::NoLongerFits(errs) => Some(course_changed(&ev, m, &errs)),
                Follow::Same | Follow::Moved => None,
            };
            Ok((get_event(tx, id)?, why))
        })
    }

    /// Adds a table. `name` defaults to "Table <position>". Not after the
    /// reveal, and no more than [`MAX_TABLES`].
    pub fn add_team(&self, id: &str, name: Option<&str>, by: &str) -> EventResult<Team> {
        let name = name.map(team_name).transpose()?;
        self.write(|tx, now| {
            let ev = get_event(tx, id)?;
            if !ev.state.before_reveal() {
                return Err(EventError::Conflict(format!(
                    "Tables can't be added once the event is {}",
                    ev.state.as_str()
                )));
            }
            let count: i64 = tx.query_row(
                "SELECT COUNT(*) FROM em_teams WHERE event_id = ?1",
                [id],
                |r| r.get(0),
            )?;
            if count >= MAX_TABLES as i64 {
                return Err(EventError::Conflict(format!(
                    "An event has at most {MAX_TABLES} tables"
                )));
            }
            insert_team(tx, id, name.as_deref(), now, by)
        })
    }

    /// Renames a table, at any point before the event closes.
    pub fn rename_team(&self, id: &str, team_id: &str, name: &str, by: &str) -> EventResult<Team> {
        let name = team_name(name)?;
        self.write(|tx, now| {
            let ev = get_event(tx, id)?;
            if ev.state == EventState::Closed {
                return Err(EventError::Conflict("The event is closed".into()));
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
        teams_of(&conn, id)
    }

    /// Every table of every event that isn't deleted: its `team:` learner
    /// id, its event, and whether that event is a test (Plan 2g, Insights).
    ///
    /// Read only: unlike [`list`](Self::list) and [`get`](Self::get) it
    /// closes no idle event, so a screen that only reports never changes
    /// an event's state. An event whose settings this binary can't read
    /// is skipped and counted, not fatal (§3.8): its tables come back
    /// marked `test`, so they count nowhere, and the count is of such
    /// events, not tables. An SQL error still fails the read.
    pub fn table_meta(&self) -> EventResult<(Vec<crate::insights::TableMeta>, usize)> {
        let conn = self.conn();
        let mut stmt = conn.prepare(
            "SELECT t.learner_id, t.event_id, e.settings_json FROM em_teams t \
             JOIN em_events e ON e.id = t.event_id \
             WHERE e.id NOT IN (SELECT event_id FROM em_deleted_events) \
             ORDER BY e.created_at, e.rowid, t.position",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        })?;
        let mut out = Vec::new();
        let mut unreadable = std::collections::HashSet::new();
        for row in rows {
            let (learner_id, event_id, settings) = row?;
            let test = match EventSettings::from_stored(&settings) {
                Ok(settings) => settings.test,
                Err(_) => {
                    unreadable.insert(event_id.clone());
                    true
                }
            };
            out.push(crate::insights::TableMeta {
                learner_id,
                event_id,
                test,
            });
        }
        Ok((out, unreadable.len()))
    }

    /// The event's log, oldest first, leaving out any row this binary
    /// can't read (a kind or data from a newer version), so one such row
    /// never breaks a reader that only needs the rows it knows.
    pub fn readable_log(&self, id: &str) -> EventResult<Vec<LogRow>> {
        Ok(self.readable_log_counted(id)?.0)
    }

    /// [`EventStore::readable_log`], and how many rows it left out.
    pub fn readable_log_counted(&self, id: &str) -> EventResult<(Vec<LogRow>, usize)> {
        let conn = self.conn();
        get_event(&conn, id)?;
        let mut stmt = conn.prepare(
            "SELECT seq, event_id, at, actor_user_id, kind, team_id, user_id, data_json \
             FROM em_log WHERE event_id = ?1 ORDER BY seq",
        )?;
        let rows = stmt.query_map([id], |r| {
            let read = || -> Option<LogRow> {
                Some(LogRow {
                    seq: r.get(0).ok()?,
                    event_id: r.get(1).ok()?,
                    at: r.get(2).ok()?,
                    actor_user_id: r.get(3).ok()?,
                    kind: LogKind::parse(&r.get::<_, String>(4).ok()?)?,
                    team_id: r.get(5).ok()?,
                    user_id: r.get(6).ok()?,
                    data: serde_json::from_str(&r.get::<_, String>(7).ok()?).ok()?,
                })
            };
            Ok(read())
        })?;
        let mut out = Vec::new();
        let mut skipped = 0;
        for row in rows {
            match row? {
                Some(r) => out.push(r),
                None => skipped += 1,
            }
        }
        Ok((out, skipped))
    }

    /// Seconds the event has spent running, by the store's clock (paused
    /// time doesn't count), from the log rows this binary can read.
    pub fn elapsed(&self, id: &str) -> EventResult<i64> {
        let log = self.readable_log(id)?;
        Ok(state::elapsed(&log, self.now()))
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

/// What [`follow_course`] did.
enum Follow {
    /// The event already plays this version.
    Same,
    /// It now plays this version, and a log row says so.
    Moved,
    /// Its settings don't fit this version: why not. Nothing was written.
    NoLongerFits(Vec<String>),
}

/// Brings `ev` (before the start) to `m`, the same module as loaded now,
/// when `m` is another version: `settings` (what the event will play) are
/// validated against it, and only if they fit is the stored version
/// changed, with a `settings_changed` row `{module_version: {from, to}}`.
fn follow_course(
    tx: &Transaction<'_>,
    now: i64,
    ev: &Event,
    settings: &EventSettings,
    m: &Module,
    sandbox_on: bool,
    by: &str,
) -> EventResult<Follow> {
    if m.version == ev.module_version {
        return Ok(Follow::Same);
    }
    if let Err(errs) = settings.validate(m, sandbox_on) {
        return Ok(Follow::NoLongerFits(errs));
    }
    tx.execute(
        "UPDATE em_events SET module_version = ?2 WHERE id = ?1",
        params![ev.id, m.version],
    )?;
    record(
        tx,
        &Record {
            event_id: &ev.id,
            at: now,
            actor: by,
            kind: LogKind::SettingsChanged,
            team_id: None,
            user_id: None,
            data: serde_json::json!({
                "module_version": {"from": ev.module_version, "to": m.version},
            }),
        },
    )?;
    Ok(Follow::Moved)
}

/// The 409 for an event whose settings no longer fit the course as loaded
/// now, naming each thing that doesn't.
fn course_changed(ev: &Event, m: &Module, errs: &[String]) -> String {
    format!(
        "The course changed on the server (version {} to {}) and this event's settings \
         no longer fit it: {}. Edit the event's settings.",
        ev.module_version,
        m.version,
        errs.join("; ")
    )
}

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

/// Inserts a table at the next position (named "Table <position>" without
/// `name`) and logs it.
fn insert_team(
    tx: &Transaction<'_>,
    event_id: &str,
    name: Option<&str>,
    now: i64,
    by: &str,
) -> EventResult<Team> {
    let position: i64 = tx.query_row(
        "SELECT COALESCE(MAX(position), 0) + 1 FROM em_teams WHERE event_id = ?1",
        [event_id],
        |r| r.get(0),
    )?;
    let team_id = uuid::Uuid::new_v4().to_string();
    let team = Team {
        learner_id: Team::learner_id_for(&team_id),
        id: team_id,
        event_id: event_id.to_string(),
        name: name.map_or_else(|| format!("Table {position}"), str::to_string),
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
            event_id,
            at: now,
            actor: by,
            kind: LogKind::TeamAdded,
            team_id: Some(&team.id),
            user_id: None,
            data: serde_json::json!({ "name": team.name, "position": team.position }),
        },
    )?;
    Ok(team)
}

/// An event's tables, by position.
fn teams_of(conn: &Connection, event_id: &str) -> EventResult<Vec<Team>> {
    let mut stmt = conn.prepare(&format!(
        "{SELECT_TEAM} WHERE event_id = ?1 ORDER BY position"
    ))?;
    let rows = stmt.query_map([event_id], team_from_row)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub(crate) fn get_event(conn: &Connection, id: &str) -> EventResult<Event> {
    conn.query_row(
        &format!("{SELECT_EVENT} WHERE id = ?1 AND {NOT_DELETED}"),
        [id],
        event_from_row,
    )
    .optional()?
    .ok_or_else(|| EventError::NotFound("No such event".into()))?
}

pub(crate) fn get_team(conn: &Connection, event_id: &str, team_id: &str) -> EventResult<Team> {
    conn.query_row(
        &format!("{SELECT_TEAM} WHERE id = ?1 AND event_id = ?2"),
        [team_id, event_id],
        team_from_row,
    )
    .optional()?
    .ok_or_else(|| EventError::NotFound("No such table in this event".into()))
}

/// Why a stored event can't be read, for the person looking at it.
pub const UNREADABLE_REASON: &str =
    "This event was saved by a newer version of the trainer, so this version can't read it";

/// Reads an event row. The outer result is the database's; the inner one
/// is [`EventError::Unreadable`] when a stored value doesn't fit this
/// binary (an unknown state or team mode, a number too wide), so one such
/// row never breaks a listing.
fn event_from_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<EventResult<Event>> {
    let read = || -> Result<Event, String> {
        let text = |i: usize| r.get::<_, String>(i).map_err(|e| e.to_string());
        let int = |i: usize| r.get::<_, i64>(i).map_err(|e| e.to_string());
        let settings = text(4)?;
        let state = text(5)?;
        Ok(Event {
            id: text(0)?,
            title: text(1)?,
            module_id: text(2)?,
            module_version: text(3)?,
            settings: EventSettings::from_stored(&settings)
                .map_err(|e| format!("settings: {e}"))?,
            state: EventState::parse(&state).ok_or_else(|| format!("unknown state {state:?}"))?,
            created_by: text(6)?,
            created_at: int(7)?,
            version: int(8)?,
        })
    };
    Ok(read().map_err(|why| EventError::Unreadable(format!("{UNREADABLE_REASON} ({why})"))))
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
