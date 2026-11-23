//! Course management on the server (Plan 2e): imported courses, their
//! versions and the audit log, in `progress.db` (tables `cm_*`).
//!
//! An imported course lives in `{data}/courses/<id>/<version>/`
//! ([`layout`]). A version folder never changes once it is in place, and
//! which version is loaded is the `cm_courses.active_version` pointer, not
//! "highest wins", so a rollback is a pointer move. Bundled modules (the
//! image's `--modules`) are never rows here: their ids are reserved.
//!
//! `cm_log` is append-only: triggers refuse every `UPDATE` and `DELETE`,
//! as 2d's `em_log`.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::path::Path;
use std::sync::{Arc, Mutex};

use rusqlite::{params, Connection, OptionalExtension, Transaction, TransactionBehavior};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::accounts::{unix_seconds, Clock};
use crate::module::{parse_version, Module};
use crate::sync::bundle::Bundle;
use crate::theme::base64;

pub mod assign;
pub mod github;
pub mod groups;
pub use crate::https;
pub mod layout;
pub mod pack;
pub mod package;
pub mod policy;
pub mod secrets;
pub mod sources;
pub mod starter;
pub mod swap;
pub mod targets;
pub mod updates;
pub mod vet;
pub mod visibility;

/// The `cm_*` tables. Additive only: new tables, indexes and triggers,
/// never a change to a table another store owns.
pub const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS cm_courses (
    id TEXT PRIMARY KEY,
    source_id TEXT,
    active_version TEXT,
    state TEXT NOT NULL CHECK (state IN ('active', 'removed')),
    visibility_json TEXT NOT NULL DEFAULT '{"mode":"all"}',
    imported_by TEXT,
    imported_at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS cm_versions (
    course_id TEXT NOT NULL REFERENCES cm_courses (id),
    version TEXT NOT NULL,
    digest TEXT NOT NULL,
    origin_json TEXT NOT NULL,
    state TEXT NOT NULL CHECK (state IN ('ready', 'active', 'superseded')),
    vetting_json TEXT NOT NULL,
    installed_by TEXT,
    installed_at INTEGER NOT NULL,
    PRIMARY KEY (course_id, version)
);
CREATE TABLE IF NOT EXISTS cm_log (
    seq INTEGER PRIMARY KEY AUTOINCREMENT,
    at INTEGER NOT NULL,
    actor_user_id TEXT,
    action TEXT NOT NULL,
    course_id TEXT,
    source_id TEXT,
    outcome TEXT NOT NULL,
    data_json TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS cm_sources (
    id TEXT PRIMARY KEY,
    owner TEXT NOT NULL,
    repo TEXT NOT NULL,
    ref TEXT,
    path TEXT,
    added_by TEXT,
    added_at INTEGER NOT NULL,
    last_checked_at INTEGER,
    last_commit TEXT,
    last_result_json TEXT,
    removed_at INTEGER
);
CREATE INDEX IF NOT EXISTS cm_log_course ON cm_log (course_id, seq);
CREATE INDEX IF NOT EXISTS cm_log_action ON cm_log (action, seq);
CREATE TRIGGER IF NOT EXISTS cm_log_no_update BEFORE UPDATE ON cm_log
BEGIN SELECT RAISE(ABORT, 'cm_log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS cm_log_no_delete BEFORE DELETE ON cm_log
BEGIN SELECT RAISE(ABORT, 'cm_log is append-only'); END;
"#;

/// Course ids no import may take: `upload` is a route of its own
/// (`POST /api/manage/courses/upload`), so `/api/manage/courses/upload`
/// could never reach a course of that name; so is `offline-saved` (the
/// saved answers for deleted courses, Phase 17).
pub const RESERVED_IDS: &[&str] = &["upload", "offline-saved"];

/// Where a version came from: an upload, or a GitHub source at a commit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Origin {
    Upload,
    Source { source: String, commit: String },
}

impl Origin {
    /// `cm_courses.source_id`: `None` for an upload.
    pub fn source_id(&self) -> Option<&str> {
        match self {
            Origin::Upload => None,
            Origin::Source { source, .. } => Some(source),
        }
    }
}

/// What installing a bundle would do, by the version rules (Plan 2e,
/// "Version rules").
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InstallPlan {
    /// An id never imported: install it, then activate it.
    New { digest: String },
    /// A higher version of a course from the same source: install it as
    /// `ready`. `active` is the version loaded now, if any.
    Update {
        digest: String,
        active: Option<String>,
    },
    /// This version is already installed with the same content.
    NoOp,
}

impl InstallPlan {
    pub fn digest(&self) -> Option<&str> {
        match self {
            InstallPlan::New { digest } | InstallPlan::Update { digest, .. } => Some(digest),
            InstallPlan::NoOp => None,
        }
    }
}

/// Why the store refused a change. The message is for the person and
/// never holds a secret or a path outside the course.
#[derive(Debug)]
pub enum Refusal {
    /// A rule says no (409): a bundled id, changed content under one
    /// version, an older version, another source's id.
    Conflict(String),
    /// A live event uses the course, so it can't change now (409); the
    /// message names the event.
    InUse(String),
    /// No such course or version (404).
    NotFound(String),
    /// The course itself can't be installed as given (422).
    Invalid(String),
    /// The database failed (500).
    Store(anyhow::Error),
}

impl Refusal {
    pub fn status(&self) -> u16 {
        match self {
            Refusal::Conflict(_) | Refusal::InUse(_) => 409,
            Refusal::NotFound(_) => 404,
            Refusal::Invalid(_) => 422,
            Refusal::Store(_) => 500,
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::Conflict(m)
            | Refusal::InUse(m)
            | Refusal::NotFound(m)
            | Refusal::Invalid(m) => f.write_str(m),
            Refusal::Store(_) => f.write_str("the course store failed"),
        }
    }
}

impl std::error::Error for Refusal {}

impl From<rusqlite::Error> for Refusal {
    fn from(e: rusqlite::Error) -> Self {
        Refusal::Store(e.into())
    }
}

impl From<serde_json::Error> for Refusal {
    fn from(e: serde_json::Error) -> Self {
        Refusal::Store(e.into())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CourseState {
    Active,
    Removed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VersionState {
    Ready,
    Active,
    Superseded,
}

/// One `cm_courses` row.
#[derive(Clone, Debug)]
pub struct Course {
    pub id: String,
    pub source_id: Option<String>,
    pub active_version: Option<String>,
    pub state: CourseState,
    pub visibility_json: String,
    pub imported_by: Option<String>,
    pub imported_at: i64,
}

/// One `cm_versions` row.
#[derive(Clone, Debug)]
pub struct CourseVersion {
    pub course_id: String,
    pub version: String,
    pub digest: String,
    pub origin: Origin,
    pub state: VersionState,
    pub vetting_json: String,
    pub installed_by: Option<String>,
    pub installed_at: i64,
}

/// One `cm_log` row to append. `actor` is `None` for the scheduler.
#[derive(Clone, Debug)]
pub struct LogEntry<'a> {
    pub actor: Option<&'a str>,
    pub action: &'a str,
    pub course_id: Option<&'a str>,
    pub source_id: Option<&'a str>,
    pub outcome: &'a str,
    pub data: serde_json::Value,
}

/// One `cm_log` row as stored.
#[derive(Clone, Debug, Serialize)]
pub struct LogRow {
    pub seq: i64,
    pub at: i64,
    pub actor_user_id: Option<String>,
    pub action: String,
    pub course_id: Option<String>,
    pub source_id: Option<String>,
    pub outcome: String,
    pub data: serde_json::Value,
}

/// The content digest of a course version (E26): SHA-256 over its files
/// sorted by path, each as its path's length, the path, its content's
/// length and the content, lengths as 8-byte big-endian integers, so no
/// two different file sets hash the same bytes. Lower-case hex.
pub fn digest<'a>(files: impl IntoIterator<Item = (&'a str, &'a [u8])>) -> String {
    let mut sorted: Vec<(&str, &[u8])> = files.into_iter().collect();
    sorted.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    let mut h = Sha256::new();
    for (path, bytes) in sorted {
        feed(&mut h, path.as_bytes(), bytes);
    }
    hex(&h.finalize())
}

fn feed(h: &mut Sha256, path: &[u8], bytes: &[u8]) {
    h.update((path.len() as u64).to_be_bytes());
    h.update(path);
    h.update((bytes.len() as u64).to_be_bytes());
    h.update(bytes);
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// [`digest`] of a wire bundle, decoding one file at a time, so the
/// decoded course is never held whole.
fn bundle_digest(b: &Bundle) -> Result<String, Refusal> {
    let mut files: Vec<&crate::sync::bundle::BundleFile> = b.files.iter().collect();
    files.sort_by(|a, b| a.path.as_bytes().cmp(b.path.as_bytes()));
    let mut h = Sha256::new();
    for f in files {
        let bytes = base64::decode(&f.data_b64)
            .ok_or_else(|| Refusal::Invalid(format!("{} isn't valid base64", f.path)))?;
        feed(&mut h, f.path.as_bytes(), &bytes);
    }
    Ok(hex(&h.finalize()))
}

/// Where a course came from, for a refusal: "an upload" or "source <id>".
fn described(source_id: Option<&str>) -> String {
    match source_id {
        None => "an upload".to_string(),
        Some(s) => format!("the source {s}"),
    }
}

const SELECT_COURSE: &str = "SELECT id, source_id, active_version, state, visibility_json, \
     imported_by, imported_at FROM cm_courses";
const SELECT_VERSION: &str = "SELECT course_id, version, digest, origin_json, state, \
     vetting_json, installed_by, installed_at FROM cm_versions";

fn course_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Course> {
    let state: String = r.get(3)?;
    Ok(Course {
        id: r.get(0)?,
        source_id: r.get(1)?,
        active_version: r.get(2)?,
        state: if state == "removed" {
            CourseState::Removed
        } else {
            CourseState::Active
        },
        visibility_json: r.get(4)?,
        imported_by: r.get(5)?,
        imported_at: r.get(6)?,
    })
}

fn version_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<(CourseVersion, String)> {
    let state: String = r.get(4)?;
    let origin_json: String = r.get(3)?;
    Ok((
        CourseVersion {
            course_id: r.get(0)?,
            version: r.get(1)?,
            digest: r.get(2)?,
            // Replaced below; a row whose origin doesn't parse is an error there.
            origin: Origin::Upload,
            state: match state.as_str() {
                "active" => VersionState::Active,
                "superseded" => VersionState::Superseded,
                _ => VersionState::Ready,
            },
            vetting_json: r.get(5)?,
            installed_by: r.get(6)?,
            installed_at: r.get(7)?,
        },
        origin_json,
    ))
}

fn get_course(conn: &Connection, id: &str) -> rusqlite::Result<Option<Course>> {
    conn.query_row(&format!("{SELECT_COURSE} WHERE id = ?1"), [id], course_row)
        .optional()
}

fn get_versions(conn: &Connection, id: &str) -> anyhow::Result<Vec<CourseVersion>> {
    let mut stmt = conn.prepare(&format!("{SELECT_VERSION} WHERE course_id = ?1"))?;
    let rows = stmt.query_map([id], version_row)?;
    let mut out = Vec::new();
    for r in rows {
        let (mut v, origin) = r?;
        v.origin = serde_json::from_str(&origin)?;
        out.push(v);
    }
    // Highest version first; one that doesn't parse sorts last.
    out.sort_by(|a, b| parse_version(&b.version).cmp(&parse_version(&a.version)));
    Ok(out)
}

/// Refuses (409) a change from source `id` once it has been removed: an
/// import in flight while its source was removed must not leave a course
/// naming a source that is gone (Task 5 review M3). Sources are never
/// deleted, only marked removed, so a removed one is always found. An
/// upload (`None`), and an id with no row (the store's own tests), pass.
fn source_still_there(tx: &Transaction<'_>, id: Option<&str>) -> Result<(), Refusal> {
    let Some(id) = id else { return Ok(()) };
    let removed: Option<i64> = tx
        .query_row(
            "SELECT 1 FROM cm_sources WHERE id = ?1 AND removed_at IS NOT NULL",
            [id],
            |r| r.get(0),
        )
        .optional()?;
    match removed {
        None => Ok(()),
        Some(_) => Err(Refusal::Conflict(
            "its source was removed during the import, so nothing was installed".into(),
        )),
    }
}

fn append(tx: &Transaction<'_>, at: i64, e: &LogEntry<'_>) -> rusqlite::Result<()> {
    tx.execute(
        "INSERT INTO cm_log (at, actor_user_id, action, course_id, source_id, outcome, data_json) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            at,
            e.actor,
            e.action,
            e.course_id,
            e.source_id,
            e.outcome,
            e.data.to_string()
        ],
    )?;
    Ok(())
}

/// The imported courses, their versions and the audit log.
pub struct CourseStore {
    conn: Mutex<Connection>,
    clock: Arc<dyn Clock>,
    /// The folder holding `progress.db`: `{data}`, where `courses/` lives.
    data_dir: std::path::PathBuf,
}

impl fmt::Debug for CourseStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CourseStore")
    }
}

impl CourseStore {
    /// Opens `progress.db` through `db::open` and creates the `cm_*`
    /// tables. Course folders are looked for beside it, in `courses/`. `clock` is `ServerState.clock`, so log times agree with the
    /// other stores under an injected clock.
    pub fn open(path: &Path, clock: Arc<dyn Clock>) -> anyhow::Result<Self> {
        let mut conn = crate::db::open(path)?;
        crate::db::create_schema(&mut conn, SCHEMA)?;
        crate::db::create_schema(&mut conn, assign::SCHEMA)?;
        crate::db::create_schema(&mut conn, groups::SCHEMA)?;
        Ok(CourseStore {
            conn: Mutex::new(conn),
            clock,
            data_dir: path.parent().map(Path::to_path_buf).unwrap_or_default(),
        })
    }

    fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Runs `f` in one IMMEDIATE transaction, committed only on `Ok`, with
    /// the time read once the write lock is held.
    fn write<T>(
        &self,
        f: impl FnOnce(&Transaction<'_>, i64) -> Result<T, Refusal>,
    ) -> Result<T, Refusal> {
        let mut conn = self.conn();
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let now = unix_seconds(self.clock.now());
        let out = f(&tx, now)?;
        tx.commit()?;
        Ok(out)
    }

    pub fn course(&self, id: &str) -> anyhow::Result<Option<Course>> {
        Ok(get_course(&self.conn(), id)?)
    }

    /// Every imported course, by id.
    pub fn courses(&self) -> anyhow::Result<Vec<Course>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(&format!("{SELECT_COURSE} ORDER BY id"))?;
        let rows = stmt.query_map([], course_row)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// A course's installed versions, highest first.
    pub fn versions(&self, id: &str) -> anyhow::Result<Vec<CourseVersion>> {
        get_versions(&self.conn(), id)
    }

    /// What the server loads: each course that isn't removed and has an
    /// active version, as `id -> version`.
    pub fn active_map(&self) -> anyhow::Result<HashMap<String, String>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(
            "SELECT id, active_version FROM cm_courses \
             WHERE state = 'active' AND active_version IS NOT NULL",
        )?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// When each loaded course's active version became active (Plan 2g,
    /// Insights): the later of the newest successful `activate` or
    /// `restore` row in `cm_log` and the active version's `installed_at`.
    /// A refused change, or one that left the version `unchanged`, didn't
    /// make anything active, so it doesn't count. Courses that are removed
    /// or have no active version have no entry.
    pub fn active_since(&self) -> anyhow::Result<HashMap<String, i64>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(
            "SELECT c.id, MAX(COALESCE(v.installed_at, 0), COALESCE((
                 SELECT MAX(l.at) FROM cm_log l
                 WHERE l.course_id = c.id AND l.action IN ('activate', 'restore')
                   AND l.outcome = 'ok'), 0))
             FROM cm_courses c
             LEFT JOIN cm_versions v ON v.course_id = c.id AND v.version = c.active_version
             WHERE c.state = 'active' AND c.active_version IS NOT NULL",
        )?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// The ids of the courses marked removed.
    pub fn removed_ids(&self) -> anyhow::Result<HashSet<String>> {
        let conn = self.conn();
        let mut stmt = conn.prepare("SELECT id FROM cm_courses WHERE state = 'removed'")?;
        let rows = stmt.query_map([], |r| r.get(0))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// What installing `b` from `origin` would do, by the version rules:
    /// an id in the server's `--modules` folder is refused (those ids are reserved); an id held by
    /// another source, removed or not, is refused; the same version is a
    /// no-op with the same digest and refused with another; a version
    /// lower than the highest installed one is refused (roll back
    /// instead); a higher one is an update; a new id is new.
    pub fn plan_install(
        &self,
        b: &Bundle,
        origin: &Origin,
        bundled_ids: &HashSet<String>,
    ) -> Result<InstallPlan, Refusal> {
        let digest = bundle_digest(b)?;
        self.plan_rules(&b.id, &b.version, digest, origin, bundled_ids)
    }

    /// [`plan_install`](Self::plan_install) for files already decoded (an
    /// import read from a zip), so they are never base64-encoded just to
    /// be decoded again (E28).
    pub fn plan_install_files(
        &self,
        id: &str,
        version: &str,
        files: &[(String, Vec<u8>)],
        origin: &Origin,
        bundled_ids: &HashSet<String>,
    ) -> Result<InstallPlan, Refusal> {
        // The caps first, so an over-cap import is never hashed.
        crate::sync::bundle::check_files(files).map_err(Refusal::Invalid)?;
        let digest = digest(files.iter().map(|(p, b)| (p.as_str(), b.as_slice())));
        self.plan_rules(id, version, digest, origin, bundled_ids)
    }

    /// The version rules, for a course whose content has `digest`.
    fn plan_rules(
        &self,
        id: &str,
        version: &str,
        digest: String,
        origin: &Origin,
        bundled_ids: &HashSet<String>,
    ) -> Result<InstallPlan, Refusal> {
        if bundled_ids.contains(id) {
            return Err(Refusal::Conflict(format!(
                "{id} is in the server's --modules folder: those ids are reserved, so an import can't replace it"
            )));
        }
        if !crate::module::is_identifier(id) {
            return Err(Refusal::Invalid(format!(
                "course id {id:?} must use only letters, digits, `_` and `-`"
            )));
        }
        if RESERVED_IDS.contains(&id) {
            return Err(Refusal::Invalid(format!(
                "course id {id:?} is reserved: the manage screens use /api/manage/courses/{id} for something else, so no course can be reached there; pick another id"
            )));
        }
        let Some(wanted) = parse_version(version) else {
            return Err(Refusal::Invalid(format!(
                "version {version:?} must be MAJOR.MINOR.PATCH (no leading zeros, no pre-release)"
            )));
        };
        let conn = self.conn();
        let Some(course) = get_course(&conn, id)? else {
            return Ok(InstallPlan::New { digest });
        };
        if course.source_id.as_deref() != origin.source_id() {
            let from = described(course.source_id.as_deref());
            return Err(Refusal::Conflict(match course.state {
                CourseState::Removed => format!(
                    "{id} is held by the removed course {id}, imported from {from}; restore it from there, or pick another id"
                ),
                CourseState::Active => {
                    format!("{id} is already imported from {from}; remove it first")
                }
            }));
        }
        let versions = get_versions(&conn, id).map_err(Refusal::Store)?;
        if let Some(same) = versions.iter().find(|v| v.version == version) {
            return if same.digest == digest {
                Ok(InstallPlan::NoOp)
            } else {
                Err(Refusal::Conflict(format!(
                    "{id} {version} is already installed with different content: bump the version"
                )))
            };
        }
        if let Some(highest) = versions
            .iter()
            .find(|v| parse_version(&v.version).is_some_and(|h| h > wanted))
        {
            return Err(Refusal::Conflict(format!(
                "{id} {version} is older than {}, which is installed: use Roll back to go back to a kept version",
                highest.version
            )));
        }
        Ok(InstallPlan::Update {
            digest,
            active: course.active_version,
        })
    }

    /// Records a version installed at `{data}/courses/<id>/<version>`
    /// (after [`layout::commit`]) as `ready`, with its course row for a new
    /// id, and logs it, in one IMMEDIATE transaction. A `NoOp` records
    /// nothing. Nothing is loaded until [`activate`](Self::activate).
    pub fn record_install(
        &self,
        id: &str,
        version: &str,
        plan: &InstallPlan,
        origin: &Origin,
        vetting: &serde_json::Value,
        by: Option<&str>,
    ) -> Result<(), Refusal> {
        self.record_install_with_visibility(id, version, plan, origin, vetting, by, None)
    }

    /// [`record_install`](Self::record_install), giving a new course the
    /// rule `visibility` in the same transaction as its row (and its
    /// `visibility` log row), so it can never be activated visible to all
    /// by mistake. `None`, or a plan that isn't `New`, leaves the default.
    #[allow(clippy::too_many_arguments)]
    pub fn record_install_with_visibility(
        &self,
        id: &str,
        version: &str,
        plan: &InstallPlan,
        origin: &Origin,
        vetting: &serde_json::Value,
        by: Option<&str>,
        visibility: Option<&visibility::Visibility>,
    ) -> Result<(), Refusal> {
        self.record_install_owned(id, version, plan, origin, vetting, by, visibility, by)
    }

    /// [`record_install_with_visibility`](Self::record_install_with_visibility),
    /// recording a new course as imported by `imported_by` while the
    /// `install` row's actor stays `by`: the daily check (actor `None`)
    /// records the source's adder, so they can manage what it found under
    /// `--facilitator-course-scope own` (Task 6 review I1).
    #[allow(clippy::too_many_arguments)]
    pub fn record_install_owned(
        &self,
        id: &str,
        version: &str,
        plan: &InstallPlan,
        origin: &Origin,
        vetting: &serde_json::Value,
        by: Option<&str>,
        visibility: Option<&visibility::Visibility>,
        imported_by: Option<&str>,
    ) -> Result<(), Refusal> {
        let Some(digest) = plan.digest() else {
            return Ok(());
        };
        let origin_json = serde_json::to_string(origin)?;
        let rule = visibility.filter(|v| **v != visibility::Visibility::ALL);
        let rule_json = serde_json::to_string(rule.unwrap_or(&visibility::Visibility::ALL))?;
        self.write(|tx, now| {
            source_still_there(tx, origin.source_id())?;
            if let (InstallPlan::New { .. }, Some(rule)) = (plan, rule) {
                // E10: the id may have assignments from when a server
                // bundled it (Plan 2e.1).
                visibility::refuse_hiding_assignees(tx, id, rule)?;
            }
            if matches!(plan, InstallPlan::New { .. }) {
                tx.execute(
                    "INSERT INTO cm_courses (id, source_id, active_version, state, visibility_json, \
                     imported_by, imported_at) VALUES (?1, ?2, NULL, 'active', ?3, ?4, ?5)",
                    params![id, origin.source_id(), rule_json, imported_by, now],
                )
                .map_err(|e| match e {
                    rusqlite::Error::SqliteFailure(f, _)
                        if f.code == rusqlite::ErrorCode::ConstraintViolation =>
                    {
                        Refusal::Conflict(format!("{id} was imported meanwhile; try again"))
                    }
                    e => e.into(),
                })?;
            }
            tx.execute(
                "INSERT INTO cm_versions (course_id, version, digest, origin_json, state, \
                 vetting_json, installed_by, installed_at) \
                 VALUES (?1, ?2, ?3, ?4, 'ready', ?5, ?6, ?7)",
                params![id, version, digest, origin_json, vetting.to_string(), by, now],
            )
            .map_err(|e| match e {
                rusqlite::Error::SqliteFailure(f, _)
                    if f.code == rusqlite::ErrorCode::ConstraintViolation =>
                {
                    Refusal::Conflict(format!("{id} {version} was installed meanwhile"))
                }
                e => e.into(),
            })?;
            append(
                tx,
                now,
                &LogEntry {
                    actor: by,
                    action: "install",
                    course_id: Some(id),
                    source_id: origin.source_id(),
                    outcome: "ready",
                    data: serde_json::json!({ "version": version, "digest": digest }),
                },
            )?;
            if let (InstallPlan::New { .. }, Some(rule)) = (plan, rule) {
                append(
                    tx,
                    now,
                    &LogEntry {
                        actor: by,
                        action: "visibility",
                        course_id: Some(id),
                        source_id: origin.source_id(),
                        outcome: "ok",
                        data: serde_json::json!({ "from": null, "to": rule }),
                    },
                )?;
            }
            Ok(())
        })
    }

    /// Makes `version` the one the server loads for `course`, in one
    /// IMMEDIATE transaction that moves the pointer, marks the version
    /// rows and appends to `cm_log`. The caller then reloads the library
    /// ([`crate::web::SharedModules::reload`], off the async workers).
    /// Callers hold the library gate and have made the live-event and
    /// final-board checks ([`swap`]); this does neither. A removed course
    /// is refused: [`restore`](Self::restore) brings it back.
    pub fn activate(&self, course: &str, version: &str, by: Option<&str>) -> Result<(), Refusal> {
        self.point_at(course, version, by, "activate")
    }

    /// Brings a removed `course` back, loading `version` (a re-import of
    /// it from the same source), and logs `restore`. Called from
    /// [`swap`] only.
    pub fn restore(&self, course: &str, version: &str, by: Option<&str>) -> Result<(), Refusal> {
        self.point_at(course, version, by, "restore")
    }

    /// [`activate`](Self::activate) (`action` "activate", a course that
    /// isn't removed) or [`restore`](Self::restore) ("restore", a removed
    /// one, which becomes active again).
    fn point_at(
        &self,
        course: &str,
        version: &str,
        by: Option<&str>,
        action: &str,
    ) -> Result<(), Refusal> {
        let restoring = action == "restore";
        self.write(|tx, now| {
            let c = get_course(tx, course)?
                .ok_or_else(|| Refusal::NotFound(format!("no imported course {course}")))?;
            if restoring {
                source_still_there(tx, c.source_id.as_deref())?;
            }
            let known: Option<String> = tx
                .query_row(
                    "SELECT state FROM cm_versions WHERE course_id = ?1 AND version = ?2",
                    params![course, version],
                    |r| r.get(0),
                )
                .optional()?;
            if known.is_none() {
                return Err(Refusal::NotFound(format!(
                    "{course} has no installed version {version}"
                )));
            }
            match (c.state, restoring) {
                (CourseState::Removed, false) => {
                    return Err(Refusal::Conflict(format!(
                        "{course} has been removed; import it again to restore it"
                    )))
                }
                (CourseState::Active, true) => {
                    return Err(Refusal::Conflict(format!("{course} isn't removed")))
                }
                _ => {}
            }
            // A pointer to a folder that isn't there would only show as a load error.
            let real = |p: &Path| std::fs::symlink_metadata(p).is_ok_and(|m| m.is_dir());
            let dir = layout::version_dir(&self.data_dir, course, version);
            if !real(dir.parent().unwrap_or(&dir)) || !real(&dir) || !dir.join("module.toml").is_file() {
                return Err(Refusal::Conflict(format!(
                    "{course} {version} is recorded but its folder is missing, so it can't be activated"
                )));
            }
            let from = c.active_version.clone();
            let outcome = if from.as_deref() == Some(version) && !restoring {
                "unchanged"
            } else {
                tx.execute(
                    "UPDATE cm_versions SET state = 'superseded' \
                     WHERE course_id = ?1 AND state = 'active' AND version <> ?2",
                    params![course, version],
                )?;
                tx.execute(
                    "UPDATE cm_versions SET state = 'active' WHERE course_id = ?1 AND version = ?2",
                    params![course, version],
                )?;
                tx.execute(
                    "UPDATE cm_courses SET active_version = ?2, state = 'active' WHERE id = ?1",
                    params![course, version],
                )?;
                // A lower version still `ready` is retired with it, so a
                // later roll back isn't undone by Update all offering it
                // (Task 6 review M1).
                if let Some(now_at) = parse_version(version) {
                    for v in get_versions(tx, course).map_err(Refusal::Store)? {
                        if v.state == VersionState::Ready
                            && parse_version(&v.version).is_some_and(|p| p < now_at)
                        {
                            tx.execute(
                                "UPDATE cm_versions SET state = 'superseded' \
                                 WHERE course_id = ?1 AND version = ?2",
                                params![course, v.version],
                            )?;
                        }
                    }
                }
                "ok"
            };
            append(
                tx,
                now,
                &LogEntry {
                    actor: by,
                    action,
                    course_id: Some(course),
                    source_id: c.source_id.as_deref(),
                    outcome,
                    data: serde_json::json!({ "from": from, "to": version }),
                },
            )?;
            Ok(())
        })
    }

    /// Unloads `course` and marks it removed, in one IMMEDIATE transaction
    /// that logs `remove`. Its versions, files and progress stay; a
    /// re-import from the same source restores it. Callers hold the
    /// library gate and have made the live-event and final-board checks
    /// ([`swap`]), then reload.
    pub fn remove(&self, course: &str, by: Option<&str>) -> Result<(), Refusal> {
        self.write(|tx, now| {
            let c = get_course(tx, course)?
                .ok_or_else(|| Refusal::NotFound(format!("no imported course {course}")))?;
            if c.state == CourseState::Removed {
                return Err(Refusal::Conflict(format!("{course} is already removed")));
            }
            tx.execute(
                "UPDATE cm_courses SET state = 'removed' WHERE id = ?1",
                [course],
            )?;
            // Its live assignments go with it (Task 8 review I2), so a
            // re-import never brings them back.
            let unassigned = assign::remove_for_course(tx, course, now)?;
            append(
                tx,
                now,
                &LogEntry {
                    actor: by,
                    action: "remove",
                    course_id: Some(course),
                    source_id: c.source_id.as_deref(),
                    outcome: "ok",
                    data: serde_json::json!({
                        "version": c.active_version,
                        "assignments_removed": unassigned,
                    }),
                },
            )?;
            Ok(())
        })
    }

    /// Appends one row to `cm_log` (a job start, a refusal, a source change).
    pub fn append_log(&self, entry: &LogEntry<'_>) -> Result<i64, Refusal> {
        self.write(|tx, now| {
            append(tx, now, entry)?;
            Ok(tx.last_insert_rowid())
        })
    }

    /// A kept version of `id` (Phase 17, PWA design section 3.6): the
    /// `{data}/courses/<id>/<version>` folder of an installed version,
    /// active or not, the course removed or not, loaded as the library
    /// loads it. `None` when the version was never installed here or its
    /// folder is gone; neither the folders nor `courses/` may be a link.
    /// An error when the folder is there but doesn't load as `id`
    /// `version`.
    pub fn load_version(&self, id: &str, version: &str) -> anyhow::Result<Option<Module>> {
        if !crate::module::is_identifier(id) || parse_version(version).is_none() {
            return Ok(None);
        }
        if !self.has_version(id, version)? {
            return Ok(None);
        }
        let courses = crate::module::courses_dir(&self.data_dir);
        let dir = layout::version_dir(&self.data_dir, id, version);
        let real = |p: &Path| std::fs::symlink_metadata(p).is_ok_and(|m| m.is_dir());
        if !real(&courses) || !real(&courses.join(id)) || !real(&dir) {
            return Ok(None);
        }
        let m = crate::module::load_module(&dir).map_err(|diags| {
            let text: Vec<String> = diags.iter().map(ToString::to_string).collect();
            anyhow::anyhow!("{id} {version} doesn't load: {}", text.join("; "))
        })?;
        if m.id != id || m.version != version {
            anyhow::bail!(
                "the folder says {id} {version} but module.toml says {}@{}",
                m.id,
                m.version
            );
        }
        Ok(Some(m))
    }

    /// When `course` at `version` was last committed or made active: the
    /// later of its `cm_versions.installed_at` and the newest successful
    /// `activate` or `restore` to it in `cm_log`. `None` with neither. A
    /// saved answers' permanently deleted mark older than this is stale.
    pub fn version_since(&self, course: &str, version: &str) -> anyhow::Result<Option<i64>> {
        Ok(self
            .conn()
            .query_row(
                "SELECT MAX(COALESCE((SELECT installed_at FROM cm_versions \
                                  WHERE course_id = ?1 AND version = ?2), -1), \
                        COALESCE((SELECT MAX(at) FROM cm_log \
                                  WHERE course_id = ?1 AND action IN ('activate', 'restore') \
                                    AND outcome = 'ok' \
                                    AND json_extract(data_json, '$.to') = ?2), -1))",
                params![course, version],
                |r| r.get::<_, i64>(0),
            )
            .map(|at| (at >= 0).then_some(at))?)
    }

    /// Whether `course` has a `cm_versions` row for `version`.
    pub fn has_version(&self, course: &str, version: &str) -> anyhow::Result<bool> {
        Ok(self
            .conn()
            .query_row(
                "SELECT 1 FROM cm_versions WHERE course_id = ?1 AND version = ?2",
                params![course, version],
                |_| Ok(()),
            )
            .optional()?
            .is_some())
    }

    /// The jobs (their `data.job` ids) that logged `job_started` and never
    /// an end, `job_ended` or `job_interrupted`, oldest first (E37). One
    /// pass over the job rows only (`cm_log_action`), matched in memory:
    /// linear in the log, however long the server has run.
    pub fn unfinished_jobs(&self) -> anyhow::Result<Vec<String>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(
            "SELECT action, json_extract(data_json, '$.job') FROM cm_log \
             WHERE action IN ('job_started', 'job_ended', 'job_interrupted') ORDER BY seq",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?))
        })?;
        let mut started = Vec::new();
        let mut ended = HashSet::new();
        for r in rows {
            let (action, job) = r?;
            let Some(job) = job else { continue };
            if action == "job_started" {
                started.push(job);
            } else {
                ended.insert(job);
            }
        }
        started.retain(|j| !ended.contains(j));
        Ok(started)
    }

    /// The last `limit` `cm_log` rows about `course`, newest first. The
    /// course page shows course changes, not reads or exports, so every
    /// `insights_` action (an export, a refresh) is left out.
    pub fn log(&self, course: &str, limit: usize) -> anyhow::Result<Vec<LogRow>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(
            "SELECT seq, at, actor_user_id, action, course_id, source_id, outcome, data_json \
             FROM cm_log WHERE course_id = ?1 AND action NOT LIKE 'insights!_%' ESCAPE '!' \
             ORDER BY seq DESC LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![course, limit as i64], |r| {
            let data: String = r.get(7)?;
            let data = serde_json::from_str(&data).map_err(|e| {
                rusqlite::Error::FromSqlConversionFailure(
                    7,
                    rusqlite::types::Type::Text,
                    Box::new(e),
                )
            })?;
            Ok(LogRow {
                seq: r.get(0)?,
                at: r.get(1)?,
                actor_user_id: r.get(2)?,
                action: r.get(3)?,
                course_id: r.get(4)?,
                source_id: r.get(5)?,
                outcome: r.get(6)?,
                data,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
}
