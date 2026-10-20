//! Event mode (Plan 2d): a facilitator runs a module as a timed, scored
//! event for tables of learners.
//!
//! This module holds the store: the `em_*` tables in `progress.db`.
//! [`settings`] holds the event's settings and their validation;
//! [`state`] decides transitions and reads the clock back from the log;
//! [`roster`] decides membership and seating.
//! Every write that touches an event, its teams, its roster or its log
//! appends to `em_log` and bumps the event's `version` in the same
//! IMMEDIATE transaction; nothing ever updates or deletes a log row.

pub mod roster;
pub mod settings;
pub mod state;

use std::fmt;
use std::path::Path;
use std::sync::{Arc, Mutex};

use rusqlite::{params, Connection, OptionalExtension, Transaction, TransactionBehavior};
use serde::{Deserialize, Serialize};

use crate::accounts::{unix_seconds, AccountStore, Clock};
use crate::check::runs_on_server;
use crate::module::{Lesson, Module};

pub use roster::{Member, SeatBy};
pub use settings::{EventSettings, Points, TeamMode, MAX_HINT_UNLOCK_AFTER, MAX_POINTS};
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
    checked_name(raw, MAX_TEAM_NAME_CHARS, "a table's name")
}

fn event_title(raw: &str) -> EventResult<String> {
    checked_name(raw, MAX_TITLE_CHARS, "an event's title")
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

/// An event with the size of its room, for the facilitator's list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventSummary {
    pub event: Event,
    pub tables: i64,
    pub members: i64,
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

    /// Runs `f` in one IMMEDIATE transaction, committed only on `Ok`. The
    /// clock is read once the transaction holds the write lock, so log
    /// times never run backwards against `seq`.
    fn write<T>(&self, f: impl FnOnce(&Transaction<'_>, i64) -> EventResult<T>) -> EventResult<T> {
        let mut conn = self.conn();
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let now = self.now();
        let out = f(&tx, now)?;
        tx.commit()?;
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
    }

    /// Creates a draft event for `m` with a table for each of `tables`
    /// (names), all in one transaction. The settings must validate.
    pub fn create_with_tables(
        &self,
        title: &str,
        m: &Module,
        settings: EventSettings,
        sandbox_on: bool,
        tables: &[String],
        by: &str,
    ) -> EventResult<Event> {
        let title = event_title(title)?;
        settings
            .validate(m, sandbox_on)
            .map_err(EventError::Invalid)?;
        if tables.len() > MAX_TABLES {
            return Err(EventError::Invalid(vec![format!(
                "an event has at most {MAX_TABLES} tables"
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
            for name in &names {
                insert_team(tx, &id, Some(name), now, by)?;
            }
            get_event(tx, &id)
        })
    }

    pub fn get(&self, id: &str) -> EventResult<Event> {
        get_event(&self.conn(), id)
    }

    /// Every event, newest first.
    pub fn list(&self) -> EventResult<Vec<Event>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(&format!(
            "{SELECT_EVENT} ORDER BY created_at DESC, rowid DESC"
        ))?;
        let rows = stmt.query_map([], event_from_row)?;
        rows.map(|r| r?).collect()
    }

    /// Every event, newest first, with its number of tables and members.
    pub fn summaries(&self) -> EventResult<Vec<EventSummary>> {
        let conn = self.conn();
        // The columns of SELECT_EVENT, then the two counts.
        let mut stmt = conn.prepare(
            "SELECT id, title, module_id, module_version, settings_json, state, created_by, \
             created_at, version, \
             (SELECT COUNT(*) FROM em_teams t WHERE t.event_id = em_events.id), \
             (SELECT COUNT(*) FROM em_members m WHERE m.event_id = em_events.id) \
             FROM em_events ORDER BY created_at DESC, rowid DESC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                event_from_row(r)?,
                r.get::<_, i64>(9)?,
                r.get::<_, i64>(10)?,
            ))
        })?;
        rows.map(|row| {
            let (event, tables, members) = row?;
            Ok(EventSummary {
                event: event?,
                tables,
                members,
            })
        })
        .collect()
    }

    /// The event, its tables and its roster, read together.
    pub fn detail(&self, id: &str) -> EventResult<(Event, Vec<Team>, Vec<roster::Member>)> {
        let conn = self.conn();
        let event = get_event(&conn, id)?;
        let teams = teams_of(&conn, id)?;
        let members = roster::members_of(&conn, id)?;
        Ok((event, teams, members))
    }

    /// Changes the title (until the event closes) and lays `patch` over
    /// the settings ([`EventSettings::patched`]; in `draft` or `lobby`
    /// only, validated again against `m`, the event's module), in one
    /// transaction: a refused part changes nothing.
    pub fn update(
        &self,
        id: &str,
        m: Option<&Module>,
        title: Option<&str>,
        patch: Option<&serde_json::Value>,
        sandbox_on: bool,
        by: &str,
    ) -> EventResult<Event> {
        let title = title.map(event_title).transpose()?;
        self.write(|tx, now| {
            let ev = get_event(tx, id)?;
            if ev.state == EventState::Closed {
                return Err(EventError::Conflict("the event is closed".into()));
            }
            let settings = match patch {
                None => None,
                Some(patch) => {
                    if !matches!(ev.state, EventState::Draft | EventState::Lobby) {
                        return Err(EventError::Conflict(format!(
                            "settings and points can only change before the event starts (it is {})",
                            ev.state.as_str()
                        )));
                    }
                    let m = m.filter(|m| m.id == ev.module_id).ok_or_else(|| {
                        EventError::Invalid(vec![format!(
                            "this event's settings are checked against {}",
                            ev.module_id
                        )])
                    })?;
                    let settings = ev.settings.patched(patch).map_err(EventError::Invalid)?;
                    settings
                        .validate(m, sandbox_on)
                        .map_err(EventError::Invalid)?;
                    Some(settings)
                }
            };
            if let Some(title) = &title {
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
                tx.execute(
                    "UPDATE em_events SET settings_json = ?2 WHERE id = ?1",
                    params![id, serde_json::to_string(settings)?],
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
            get_event(tx, id)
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
    /// reveal, and no more than [`MAX_TABLES`].
    pub fn add_team(&self, id: &str, name: Option<&str>, by: &str) -> EventResult<Team> {
        let name = name.map(team_name).transpose()?;
        self.write(|tx, now| {
            let ev = get_event(tx, id)?;
            if !ev.state.before_reveal() {
                return Err(EventError::Conflict(format!(
                    "tables can't be added once the event is {}",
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
                    "an event has at most {MAX_TABLES} tables"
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
        teams_of(&conn, id)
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
            settings: EventSettings::from_stored(&settings)?,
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
