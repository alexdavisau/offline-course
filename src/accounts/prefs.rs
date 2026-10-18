//! Per-user preferences (design §3.11): one JSON row per user in
//! `progress.db`, replaced whole on every save.

use std::path::Path;
use std::sync::Mutex;

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

/// The editor font sizes a learner may pick, in CSS pixels.
pub const EDITOR_FONT_PX: std::ops::RangeInclusive<u8> = 12..=24;

/// What a learner can choose. `None` follows the default (the theme, the
/// stylesheet, the system). Unknown keys are refused.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Prefs {
    /// `Some(false)` turns the theme's game layer off for this user only.
    #[serde(default)]
    pub game: Option<bool>,
    #[serde(default)]
    pub editor_font_px: Option<u8>,
    #[serde(default)]
    pub reduced_motion: Option<bool>,
}

impl Prefs {
    /// The problem with these preferences, for the person; `None` when valid.
    pub fn problem(&self) -> Option<String> {
        match self.editor_font_px {
            Some(px) if !EDITOR_FONT_PX.contains(&px) => Some(format!(
                "The editor font size is {} to {} pixels",
                EDITOR_FONT_PX.start(),
                EDITOR_FONT_PX.end()
            )),
            _ => None,
        }
    }

    /// Whether the user has turned the game layer off.
    pub fn game_off(&self) -> bool {
        self.game == Some(false)
    }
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

    /// The user's preferences and when they were saved (Unix seconds);
    /// `None` before the first save.
    pub fn get(&self, user: &str) -> anyhow::Result<Option<(Prefs, i64)>> {
        let row: Option<(String, i64)> = self
            .conn()
            .query_row(
                "SELECT json, updated_at FROM prefs WHERE user_id = ?1",
                [user],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        match row {
            Some((json, at)) => Ok(Some((serde_json::from_str(&json)?, at))),
            None => Ok(None),
        }
    }

    /// The user's preferences, or the defaults.
    pub fn current(&self, user: &str) -> anyhow::Result<Prefs> {
        Ok(self.get(user)?.map(|(p, _)| p).unwrap_or_default())
    }

    /// Replaces the user's preferences. Invalid ones are refused.
    pub fn set(&self, user: &str, prefs: &Prefs, updated_at: i64) -> anyhow::Result<()> {
        if let Some(problem) = prefs.problem() {
            anyhow::bail!(problem);
        }
        self.conn().execute(
            "INSERT INTO prefs (user_id, json, updated_at) VALUES (?1, ?2, ?3)
             ON CONFLICT (user_id) DO UPDATE SET json = excluded.json, updated_at = excluded.updated_at",
            params![user, serde_json::to_string(prefs)?, updated_at],
        )?;
        Ok(())
    }

    /// Replaces the user's preferences only when `updated_at` is later than
    /// the stored ones' (sync: the last writer wins). `true` when stored.
    pub fn set_if_newer(&self, user: &str, prefs: &Prefs, updated_at: i64) -> anyhow::Result<bool> {
        set_if_newer_in(&self.conn(), user, prefs, updated_at)
    }
}

/// [`PrefsStore::set_if_newer`] on any connection to `progress.db`, inside
/// the caller's transaction (a sync push).
pub fn set_if_newer_in(
    conn: &Connection,
    user: &str,
    prefs: &Prefs,
    updated_at: i64,
) -> anyhow::Result<bool> {
    if let Some(problem) = prefs.problem() {
        anyhow::bail!(problem);
    }
    let n = conn.execute(
        "INSERT INTO prefs (user_id, json, updated_at) VALUES (?1, ?2, ?3)
         ON CONFLICT (user_id) DO UPDATE SET json = excluded.json, updated_at = excluded.updated_at
         WHERE excluded.updated_at > prefs.updated_at",
        params![user, serde_json::to_string(prefs)?, updated_at],
    )?;
    Ok(n == 1)
}
