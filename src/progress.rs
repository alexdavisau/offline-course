use crate::module::{Lesson, Module};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::sync::Mutex;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    Attempt,
    Passed,
    Criteria,
    LearnerLinked,
    /// The learner chose Show answer (design §3.7). Never counts as done.
    Revealed,
    /// The learner opened the hint (design §3.9). Halves the lesson's XP.
    Hinted,
}

impl EventKind {
    fn as_str(self) -> &'static str {
        match self {
            EventKind::Attempt => "attempt",
            EventKind::Passed => "passed",
            EventKind::Criteria => "criteria",
            EventKind::LearnerLinked => "learner_linked",
            EventKind::Revealed => "revealed",
            EventKind::Hinted => "hinted",
        }
    }

    fn parse(s: &str) -> Option<Self> {
        match s {
            "attempt" => Some(EventKind::Attempt),
            "passed" => Some(EventKind::Passed),
            "criteria" => Some(EventKind::Criteria),
            "learner_linked" => Some(EventKind::LearnerLinked),
            "revealed" => Some(EventKind::Revealed),
            "hinted" => Some(EventKind::Hinted),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    pub event_id: String,
    pub learner_id: String,
    pub device_id: String,
    pub module_id: String,
    pub module_version: String,
    pub lesson_id: String,
    pub kind: EventKind,
    pub detail: serde_json::Value,
    /// Unix seconds.
    pub at: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Learner {
    pub id: String,
    pub name: String,
}

pub struct ProgressStore {
    conn: Mutex<Connection>,
}

impl ProgressStore {
    pub fn open(path: &Path) -> anyhow::Result<Self> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS learners (id TEXT PRIMARY KEY, name TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS events (
                 event_id TEXT PRIMARY KEY,
                 learner_id TEXT NOT NULL,
                 device_id TEXT NOT NULL,
                 module_id TEXT NOT NULL,
                 module_version TEXT NOT NULL,
                 lesson_id TEXT NOT NULL,
                 kind TEXT NOT NULL,
                 detail TEXT NOT NULL,
                 at INTEGER NOT NULL
             );
             CREATE INDEX IF NOT EXISTS events_learner ON events (learner_id);",
        )?;
        Ok(ProgressStore {
            conn: Mutex::new(conn),
        })
    }

    fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// `SELECT 1`: the database answers (the healthcheck).
    pub fn ping(&self) -> anyhow::Result<()> {
        self.conn().query_row("SELECT 1", [], |_| Ok(()))?;
        Ok(())
    }

    pub fn create_learner(&self, name: &str) -> anyhow::Result<Learner> {
        let learner = Learner {
            id: uuid::Uuid::new_v4().to_string(),
            name: name.to_string(),
        };
        self.conn().execute(
            "INSERT INTO learners (id, name) VALUES (?1, ?2)",
            params![learner.id, learner.name],
        )?;
        Ok(learner)
    }

    pub fn learners(&self) -> anyhow::Result<Vec<Learner>> {
        let conn = self.conn();
        let mut stmt = conn.prepare("SELECT id, name FROM learners ORDER BY rowid")?;
        let rows = stmt.query_map([], |r| {
            Ok(Learner {
                id: r.get(0)?,
                name: r.get(1)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Idempotent on `event_id`.
    pub fn append(&self, e: &Event) -> anyhow::Result<()> {
        insert_event(&self.conn(), e)
    }

    /// Reads the learner's history, lets `decide` look at it, then appends `e`,
    /// all under one lock so overlapping requests cannot both see "first".
    pub fn append_after<R>(
        &self,
        e: &Event,
        decide: impl FnOnce(&[Event]) -> R,
    ) -> anyhow::Result<R> {
        let conn = self.conn();
        let history = read_events(&conn, &e.learner_id)?;
        let r = decide(&history);
        insert_event(&conn, e)?;
        Ok(r)
    }

    pub fn events_for(&self, learner_id: &str) -> anyhow::Result<Vec<Event>> {
        read_events(&self.conn(), learner_id)
    }

    /// Keys of lessons with a Passed event at a revision >= the lesson's current one.
    pub fn done_lessons(&self, learner_id: &str, m: &Module) -> anyhow::Result<HashSet<String>> {
        Ok(done_keys(&self.events_for(learner_id)?, m))
    }
}

fn insert_event(conn: &Connection, e: &Event) -> anyhow::Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO events
         (event_id, learner_id, device_id, module_id, module_version, lesson_id, kind, detail, at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            e.event_id,
            e.learner_id,
            e.device_id,
            e.module_id,
            e.module_version,
            e.lesson_id,
            e.kind.as_str(),
            serde_json::to_string(&e.detail)?,
            e.at
        ],
    )?;
    Ok(())
}

fn read_events(conn: &Connection, learner_id: &str) -> anyhow::Result<Vec<Event>> {
    let mut stmt = conn.prepare(
        "SELECT event_id, learner_id, device_id, module_id, module_version, lesson_id, kind, detail, at
         FROM events WHERE learner_id = ?1 ORDER BY at, rowid",
    )?;
    let rows = stmt.query_map([learner_id], |r| {
        let bad = |i: usize, msg: String| {
            rusqlite::Error::FromSqlConversionFailure(i, rusqlite::types::Type::Text, msg.into())
        };
        let kind: String = r.get(6)?;
        let detail: String = r.get(7)?;
        // A kind from a newer binary sharing this data dir is skipped,
        // not fatal: the event list only grows, so old readers must cope.
        let Some(kind) = EventKind::parse(&kind) else {
            return Ok(None);
        };
        let detail = serde_json::from_str(&detail).map_err(|e| bad(7, e.to_string()))?;
        Ok(Some(Event {
            event_id: r.get(0)?,
            learner_id: r.get(1)?,
            device_id: r.get(2)?,
            module_id: r.get(3)?,
            module_version: r.get(4)?,
            lesson_id: r.get(5)?,
            kind,
            detail,
            at: r.get(8)?,
        }))
    })?;
    let rows: Vec<Option<Event>> = rows.collect::<Result<_, _>>()?;
    Ok(rows.into_iter().flatten().collect())
}

/// The `revision` an event was recorded against (0 when absent).
pub fn event_revision(e: &Event) -> u64 {
    e.detail
        .get("revision")
        .and_then(|v| v.as_u64())
        .unwrap_or(0)
}

/// Whether `e` is a pass of `l` at its current revision or later.
/// The caller has already matched `e.lesson_id` to the lesson.
pub fn is_current_pass(e: &Event, l: &Lesson) -> bool {
    e.kind == EventKind::Passed && event_revision(e) >= u64::from(l.revision)
}

/// Keys of `m`'s lessons passed at their current revision, from a learner's events.
pub fn done_keys(events: &[Event], m: &Module) -> HashSet<String> {
    m.lessons()
        .filter(|l| {
            let id = m.lesson_id(l);
            events
                .iter()
                .any(|e| e.lesson_id == id && is_current_pass(e, l))
        })
        .map(|l| l.key.clone())
        .collect()
}

/// Stable per-install UUID, persisted to `{data}/device_id`.
pub fn device_id(data_dir: &Path) -> std::io::Result<String> {
    let path = data_dir.join("device_id");
    if let Ok(s) = fs::read_to_string(&path) {
        let s = s.trim();
        if !s.is_empty() {
            return Ok(s.to_string());
        }
    }
    let id = uuid::Uuid::new_v4().to_string();
    fs::create_dir_all(data_dir)?;
    fs::write(&path, &id)?;
    Ok(id)
}
