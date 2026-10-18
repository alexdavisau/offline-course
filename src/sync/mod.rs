//! The sync wire format (design §3.11), shared by the server's
//! `/api/sync/*` routes and the local app's sync client.
//!
//! Events travel as they are stored and are idempotent on `event_id`.
//! Both cursors are the server's: `events` `seq` and the user's working
//! file `seq`, each continued from the `*_next` the last page returned.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::accounts::files::{PutOutcome, WorkFile};
use crate::progress::Event;

pub mod bundle;
pub mod client;
pub mod http;
pub mod local;

/// The most events one push may carry.
pub const MAX_PUSH_EVENTS: usize = 1000;
/// The most working files one push may carry.
pub const MAX_PUSH_FILES: usize = 200;
/// The most events, and separately files, one pull returns.
pub const MAX_PULL: usize = 1000;

/// `POST /api/sync/pair` body; the key goes in `Authorization: Pairing <key>`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PairRequest {
    /// The local install's stable id (`{data}/device_id`).
    pub device_id: String,
    /// What the owner will see in their device list.
    pub device_name: String,
    /// The local profile being linked to the account.
    pub local_learner_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairedUser {
    pub id: String,
    pub display_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairResponse {
    /// Sent once; the server keeps only its digest.
    pub device_token: String,
    pub user: PairedUser,
}

/// One working file as the device has it. `base_seq` is the server `seq`
/// the device last saw for this name (`None` if it never saw one), which
/// decides between a plain write and a conflict.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FilePush {
    pub module_id: String,
    pub lesson_key: String,
    pub revision: i64,
    pub name: String,
    pub content: String,
    /// Unix seconds, from the device's clock.
    pub edited_at: i64,
    #[serde(default)]
    pub base_seq: Option<i64>,
    /// The device deleted the file (a dismissed `.conflict` copy, or a
    /// file its Reset removed); `content` is empty. Applied only when
    /// `base_seq` is the stored version's.
    #[serde(default)]
    pub deleted: bool,
}

/// The learner's preferences and when they were saved (Unix seconds).
/// The later `updated_at` wins.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrefsPush {
    pub json: serde_json::Value,
    pub updated_at: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PushRequest {
    #[serde(default)]
    pub events: Vec<Event>,
    #[serde(default)]
    pub files: Vec<FilePush>,
    #[serde(default)]
    pub prefs: Option<PrefsPush>,
}

/// An event the server refused, and why. Nothing of it was stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rejected {
    pub event_id: String,
    pub reason: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrefsOutcome {
    /// The pushed preferences are now the server's.
    Stored,
    /// The server's are as new or newer; pull them instead.
    Older,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PushResponse {
    /// New events stored.
    pub accepted: usize,
    /// Events the server already had (a retry).
    pub duplicate: usize,
    pub rejected: Vec<Rejected>,
    /// One outcome per pushed file, in order.
    pub files: Vec<PutOutcome>,
    pub prefs: Option<PrefsOutcome>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PullResponse {
    pub events: Vec<Event>,
    /// Pass as `events_after` next time.
    pub events_next: i64,
    /// Changes in `seq` order, tombstones (`deleted`) included.
    pub files: Vec<WorkFile>,
    /// Pass as `files_after` next time.
    pub files_next: i64,
    /// The server's preferences, or `None` before the first save.
    pub prefs: Option<PrefsPush>,
    /// A page filled up: pull again from the `*_next` cursors.
    pub more: bool,
}

/// What `trainer sync-audit` prints for one learner: how many events their
/// identity set holds, and a SHA-256 over the sorted `event_id`s. Two
/// stores hold the same events for the learner when both agree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Audit {
    pub events: usize,
    pub sha256: String,
}

/// Reads the learner's identity set (design §3.4) and its events from
/// `{data_dir}/progress.db`, in either role. Read-only: it creates no
/// table and writes no row, and refuses a data directory with no database.
pub fn audit(data_dir: &Path, learner: &str) -> anyhow::Result<Audit> {
    let db = data_dir.join("progress.db");
    if !db.is_file() {
        anyhow::bail!("no progress.db in {}", data_dir.display());
    }
    let conn = crate::db::open(&db)?;
    let ids = crate::progress::identity_set(&conn, learner)?;
    let sql = format!(
        "SELECT event_id FROM events WHERE learner_id IN ({})",
        vec!["?"; ids.len()].join(", ")
    );
    let mut stmt = conn.prepare(&sql)?;
    let mut event_ids: Vec<String> = stmt
        .query_map(rusqlite::params_from_iter(&ids), |r| r.get(0))?
        .collect::<Result<_, _>>()?;
    event_ids.sort();
    let mut joined = String::new();
    for id in &event_ids {
        joined.push_str(id);
        joined.push('\n');
    }
    Ok(Audit {
        events: event_ids.len(),
        sha256: crate::accounts::token::digest(&joined),
    })
}
