//! Per-user preferences on the server: one JSON row per user in
//! `progress.db`. A save merges into the stored row, key by key, so an
//! older app's save (which knows fewer keys) never drops a newer app's.

use std::path::Path;
use std::sync::Mutex;

use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// The editor font sizes a learner may pick, in CSS pixels.
pub const EDITOR_FONT_PX: std::ops::RangeInclusive<u8> = 12..=24;

/// The operating systems a learner may say they practise on, which pick a
/// setup lesson's OS blocks, as `web/practice_os.js` names them.
pub const OS_NAMES: [&str; 6] = [
    "windows",
    "macos",
    "linux-apt",
    "linux-dnf",
    "linux-pacman",
    "linux-other",
];

/// The keys an app older than 0.10.0 knows. It reads preferences with
/// `deny_unknown_fields`, so it is sent these and nothing else.
pub const LEGACY_KEYS: [&str; 3] = ["game", "editor_font_px", "reduced_motion"];

/// Every key [`Prefs`] has. A `null` on any other key removes it.
pub const KNOWN_KEYS: [&str; 7] = [
    "game",
    "editor_font_px",
    "reduced_motion",
    "practice_os",
    "other_computer",
    "avatar",
    "theme",
];

/// The first app version that reads keys it doesn't know.
pub const READS_NEW_KEYS_FROM: (u64, u64, u64) = (0, 10, 0);

/// The most a user's stored preferences may hold, as JSON: room for every
/// key there is many times over, but not a store for anything else.
pub const MAX_PREFS_BYTES: usize = 4096;

/// What a learner can choose. `None` follows the default (the theme, the
/// stylesheet, the system, the browser's OS). Keys it doesn't know are read
/// past here and kept in the stored JSON (a later app's).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Prefs {
    /// `Some(false)` turns the theme's game layer off for this user only.
    #[serde(default)]
    pub game: Option<bool>,
    #[serde(default)]
    pub editor_font_px: Option<u8>,
    #[serde(default)]
    pub reduced_motion: Option<bool>,
    /// The OS the learner practises on, one of [`OS_NAMES`]; `None` detects
    /// it from the browser.
    #[serde(default)]
    pub practice_os: Option<String>,
    /// "I'm practising on a different computer": tool checks read pasted
    /// output even on the app's own OS. A stored `null` (a cleared key)
    /// reads as `false`.
    #[serde(default, deserialize_with = "null_is_false")]
    pub other_computer: bool,
    /// The learner's avatar, one of [`crate::avatars::AVATARS`]; `None`
    /// is Terry. Whether it may be chosen depends on their progress, so
    /// the save handler checks that, not [`Prefs::problem`]; a stored id
    /// this version doesn't know (a later app's) is kept and shows as Terry.
    /// Read leniently: a value that isn't a string reads as none.
    #[serde(default, deserialize_with = "string_or_none")]
    pub avatar: Option<String>,
    /// The learner's own theme, a theme's folder name; `None`
    /// follows the site default. Whether it may be chosen depends on the
    /// theme's approval and who may use it, so the server's save handler
    /// and sync push check that, not [`Prefs::problem`]; a choice that
    /// stops being available is kept and the page shows the default.
    /// The local app keeps it as it syncs but doesn't use it.
    #[serde(default, deserialize_with = "string_or_none")]
    pub theme: Option<String>,
}

/// A bool where `null` means `false`.
fn null_is_false<'de, D: serde::Deserializer<'de>>(d: D) -> Result<bool, D::Error> {
    Ok(Option::<bool>::deserialize(d)?.unwrap_or(false))
}

/// A string, or `None` for anything else. Apps before 0.12.0 stored an
/// `avatar` key as an unknown one, with any value.
fn string_or_none<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    Ok(match Value::deserialize(d)? {
        Value::String(s) => Some(s),
        _ => None,
    })
}

/// Keys typed since apps that stored unknown keys with any value (0.10.0):
/// a save must give one a value of its type, and a stored value of another
/// type is dropped when merging, as if never saved.
const TYPED_SINCE_0_10: [&str; 2] = ["avatar", "theme"];

/// Whether `v` is a value `key` of [`TYPED_SINCE_0_10`] may hold. A
/// `theme` is a theme folder name (`[a-z0-9-]{1,40}`) or `null`.
fn typed_value_ok(key: &str, v: &Value) -> bool {
    match key {
        "avatar" => v.is_string() || v.is_null(),
        "theme" => v.is_null() || v.as_str().is_some_and(crate::theme::valid_name),
        _ => true,
    }
}

impl Prefs {
    /// The problem with these preferences, for the person; `None` when valid.
    pub fn problem(&self) -> Option<String> {
        if let Some(px) = self.editor_font_px {
            if !EDITOR_FONT_PX.contains(&px) {
                return Some(format!(
                    "The editor font size is {} to {} pixels",
                    EDITOR_FONT_PX.start(),
                    EDITOR_FONT_PX.end()
                ));
            }
        }
        match self.practice_os.as_deref() {
            Some(os) if !OS_NAMES.contains(&os) => Some(format!(
                "The practice OS is one of {}, or none to detect it",
                OS_NAMES.join(", ")
            )),
            _ => None,
        }
    }

    /// Whether the user has turned the game layer off.
    pub fn game_off(&self) -> bool {
        self.game == Some(false)
    }
}

/// Preferences refused, with the reason for the person (a 422).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrefsProblem(pub String);

impl std::fmt::Display for PrefsProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for PrefsProblem {}

/// A save's JSON, or the stored JSON after one, checked: an object of at
/// most [`MAX_PREFS_BYTES`] whose known keys have the right types and
/// values. Returns it and what it means.
pub fn check(json: &Value) -> Result<(Map<String, Value>, Prefs), PrefsProblem> {
    let Value::Object(map) = json else {
        return Err(PrefsProblem(
            "The preferences are a JSON object".to_string(),
        ));
    };
    if json.to_string().len() > MAX_PREFS_BYTES {
        return Err(PrefsProblem(format!(
            "The preferences are over {MAX_PREFS_BYTES} bytes"
        )));
    }
    if TYPED_SINCE_0_10
        .iter()
        .any(|k| map.get(*k).is_some_and(|v| !typed_value_ok(k, v)))
    {
        return Err(PrefsProblem(
            "The preferences have a value of the wrong type".to_string(),
        ));
    }
    let prefs: Prefs = serde_json::from_value(json.clone())
        .map_err(|_| PrefsProblem("The preferences have a value of the wrong type".to_string()))?;
    if let Some(problem) = prefs.problem() {
        return Err(PrefsProblem(problem));
    }
    Ok((map.clone(), prefs))
}

/// `stored` (JSON text, `None` before the first save) with each key of
/// `incoming` put over it, checked as a whole.
pub fn merge(
    stored: Option<&str>,
    incoming: &Map<String, Value>,
) -> anyhow::Result<(Map<String, Value>, Prefs)> {
    let mut merged = match stored {
        Some(text) => match serde_json::from_str(text)? {
            Value::Object(m) => m,
            _ => Map::new(),
        },
        None => Map::new(),
    };
    // A key typed since an older app stored it as unknown: a stored value
    // of the wrong type is dropped (see the note below).
    merged.retain(|k, v| typed_value_ok(k, v));
    for (k, v) in incoming {
        if v.is_null() && !KNOWN_KEYS.contains(&k.as_str()) {
            // A key this app doesn't know, cleared: gone, not kept as null.
            merged.remove(k);
        } else {
            // A known key keeps an explicit `null`: it clears the choice.
            merged.insert(k.clone(), v.clone());
        }
    }
    // Keys unknown here are stored with any value. When a later version
    // gives one of them a type, an invalid stored value for that key must be
    // dropped (as if never saved) before this check, not fail the whole
    // row: otherwise every later save of that user's preferences is refused.
    // `avatar` is the first such key and `theme` the second
    // ([`TYPED_SINCE_0_10`]).
    Ok(check(&Value::Object(merged))?)
}

/// The stored JSON as an app sends it: whole to one that reads keys it
/// doesn't know, only [`LEGACY_KEYS`] to an older one.
pub fn for_client(mut json: Map<String, Value>, reads_new_keys: bool) -> Map<String, Value> {
    if !reads_new_keys {
        json.retain(|k, _| LEGACY_KEYS.contains(&k.as_str()));
    }
    json
}

/// Whether the app that sent `User-Agent: trainer/<version>` (the sync
/// client's, `crate::sync::http`) reads keys it doesn't know: 0.10.0 or
/// later. No header, another agent or an unreadable version is an older
/// app, which is sent less rather than refusing everything.
pub fn reads_new_keys(user_agent: Option<&str>) -> bool {
    let Some(version) = user_agent.and_then(|a| a.strip_prefix("trainer/")) else {
        return false;
    };
    // A pre-release or build suffix (`0.10.0-rc.1`) is that version's.
    let core = version.split(['-', '+']).next().unwrap_or_default();
    crate::module::parse_version(core).is_some_and(|v| v >= READS_NEW_KEYS_FROM)
}

pub struct PrefsStore {
    conn: Mutex<Connection>,
}

impl PrefsStore {
    /// Opens `progress.db` through `db::open` and creates the prefs table.
    pub fn open(path: &Path) -> anyhow::Result<Self> {
        let mut conn = crate::db::open(path)?;
        crate::db::create_schema(
            &mut conn,
            "CREATE TABLE IF NOT EXISTS prefs (
                 user_id TEXT PRIMARY KEY,
                 json TEXT NOT NULL,
                 updated_at INTEGER NOT NULL
             );",
        )?;
        Ok(PrefsStore {
            conn: Mutex::new(conn),
        })
    }

    fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The user's stored JSON and when it was saved (Unix seconds); `None`
    /// before the first save.
    fn row(conn: &Connection, user: &str) -> anyhow::Result<Option<(String, i64)>> {
        Ok(conn
            .query_row(
                "SELECT json, updated_at FROM prefs WHERE user_id = ?1",
                [user],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?)
    }

    /// The user's preferences and when they were saved (Unix seconds);
    /// `None` before the first save.
    pub fn get(&self, user: &str) -> anyhow::Result<Option<(Prefs, i64)>> {
        match Self::row(&self.conn(), user)? {
            Some((json, at)) => Ok(Some((serde_json::from_str(&json)?, at))),
            None => Ok(None),
        }
    }

    /// The user's stored JSON, keys this app doesn't know included, and when
    /// it was saved; `None` before the first save.
    pub fn get_json(&self, user: &str) -> anyhow::Result<Option<(Map<String, Value>, i64)>> {
        match Self::row(&self.conn(), user)? {
            Some((json, at)) => match serde_json::from_str(&json)? {
                Value::Object(m) => Ok(Some((m, at))),
                _ => Ok(Some((Map::new(), at))),
            },
            None => Ok(None),
        }
    }

    /// The user's preferences, or the defaults.
    pub fn current(&self, user: &str) -> anyhow::Result<Prefs> {
        Ok(self.get(user)?.map(|(p, _)| p).unwrap_or_default())
    }

    /// Merges a save (a JSON object) into the user's preferences and
    /// returns what they now are. Invalid ones are refused with a
    /// [`PrefsProblem`], nothing stored.
    pub fn set(&self, user: &str, incoming: &Value, updated_at: i64) -> anyhow::Result<Prefs> {
        let (incoming, _) = check(incoming)?;
        let mut conn = self.conn();
        // One IMMEDIATE transaction from read to write: a sync push on
        // another connection can't land in between and be written over.
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let stored = Self::row(&tx, user)?.map(|(j, _)| j);
        let (merged, prefs) = merge(stored.as_deref(), &incoming)?;
        write(&tx, user, &merged, updated_at, false)?;
        tx.commit()?;
        Ok(prefs)
    }

    /// Merges a save only when `updated_at` is later than the stored one's
    /// (sync: the last writer wins, key by key). `true` when stored.
    pub fn set_if_newer(
        &self,
        user: &str,
        incoming: &Value,
        updated_at: i64,
    ) -> anyhow::Result<bool> {
        let mut conn = self.conn();
        // Read and write in one IMMEDIATE transaction, as [`Self::set`].
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let stored = set_if_newer_in(&tx, user, incoming, updated_at)?;
        tx.commit()?;
        Ok(stored)
    }
}

/// Stores `json` as the user's row; `only_if_newer` keeps a stored row at
/// or after `updated_at`. `true` when stored.
fn write(
    conn: &Connection,
    user: &str,
    json: &Map<String, Value>,
    updated_at: i64,
    only_if_newer: bool,
) -> anyhow::Result<bool> {
    let sql = if only_if_newer {
        "INSERT INTO prefs (user_id, json, updated_at) VALUES (?1, ?2, ?3)
         ON CONFLICT (user_id) DO UPDATE SET json = excluded.json, updated_at = excluded.updated_at
         WHERE excluded.updated_at > prefs.updated_at"
    } else {
        "INSERT INTO prefs (user_id, json, updated_at) VALUES (?1, ?2, ?3)
         ON CONFLICT (user_id) DO UPDATE SET json = excluded.json, updated_at = excluded.updated_at"
    };
    let n = conn.execute(sql, params![user, serde_json::to_string(json)?, updated_at])?;
    Ok(n == 1)
}

/// The user's stored preferences on any connection to `progress.db`
/// (inside a sync push's transaction), or the defaults before the first save.
pub fn current_in(conn: &Connection, user: &str) -> anyhow::Result<Prefs> {
    match PrefsStore::row(conn, user)? {
        Some((json, _)) => Ok(serde_json::from_str(&json)?),
        None => Ok(Prefs::default()),
    }
}

/// [`PrefsStore::set_if_newer`] on any connection to `progress.db`, inside
/// the caller's transaction (a sync push).
pub fn set_if_newer_in(
    conn: &Connection,
    user: &str,
    incoming: &Value,
    updated_at: i64,
) -> anyhow::Result<bool> {
    let (incoming, _) = check(incoming)?;
    let stored = PrefsStore::row(conn, user)?;
    if stored.as_ref().is_some_and(|(_, at)| *at >= updated_at) {
        return Ok(false);
    }
    let (merged, _) = merge(stored.as_ref().map(|(j, _)| j.as_str()), &incoming)?;
    write(conn, user, &merged, updated_at, true)
}
