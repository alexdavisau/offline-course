//! Who may use which theme, and the app's name (Phase 15,
//! Theme_Choice_Design sections 2 to 4). Server role only: the local app
//! keeps one active theme and the name it works out from it.
//!
//! Each theme has an approval and a visibility rule, the same
//! [`Visibility`] courses use, in `theme_access` in `progress.db`. A theme
//! with no row takes its kind's default: a built-in is approved for
//! everyone (like a bundled course), a user theme is unapproved. So a
//! theme made after the upgrade starts unapproved without a write, and the
//! upgrade itself changes nothing anyone sees: before it, only the active
//! theme ever showed. New, duplicated and imported themes are reset to
//! unapproved explicitly ([`ThemeAccessStore::reset`]), in case a row
//! survives from a theme of the same name removed by hand.
//!
//! The site default (the active theme) is always approved and visible to
//! everyone, whatever its row says, and its row can't be changed to say
//! otherwise while it is the default. That settles the zero-themes case
//! without widening anything: it is what everyone saw before.
//!
//! The app name is `app_name` in `site_settings`, stored once on the first
//! start of a server with this version from the name the header showed
//! before ([`super::ThemeStore::app_name`]), so nothing changes visibly.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Mutex;

use anyhow::Context;
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};

use super::ThemeSummary;
use crate::courses::targets::{Person, Target};
use crate::courses::visibility::{Mode, Visibility};

/// The longest app name, in characters.
pub const MAX_APP_NAME_CHARS: usize = 40;

/// One theme's approval and rule. `visibility` is `None` for a stored rule
/// this version can't read: it then admits no learner (fail closed).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Access {
    pub approved: bool,
    pub visibility: Option<Visibility>,
}

impl Access {
    /// A theme with no row: a built-in is approved for everyone, a user
    /// theme unapproved.
    pub fn default_for(builtin: bool) -> Access {
        Access {
            approved: builtin,
            visibility: Some(Visibility::ALL),
        }
    }

    /// What the site default always is.
    pub const DEFAULT_THEME: Access = Access {
        approved: true,
        visibility: Some(Visibility::ALL),
    };
}

/// What applies to theme `name`: the default's fixed access, its row, or
/// its kind's default.
pub fn effective(
    name: &str,
    builtin: bool,
    default: &str,
    rows: &HashMap<String, Access>,
) -> Access {
    if name == default {
        return Access::DEFAULT_THEME;
    }
    rows.get(name)
        .cloned()
        .unwrap_or_else(|| Access::default_for(builtin))
}

/// Who is asking which themes they may use.
#[derive(Clone, Copy, Debug)]
pub enum Chooser<'a> {
    /// Not signed in: the default only.
    Anonymous,
    /// An admin or a facilitator: every approved theme.
    Manager,
    /// Anyone else: approved themes whose rule admits them.
    Person(Person<'a>),
}

/// The themes `who` may use, by name: the default first, then every
/// approved, loadable theme whose rule admits them, in `themes` order. A
/// broken theme is never eligible; the default always is.
pub fn eligible(
    themes: &[ThemeSummary],
    default: &str,
    rows: &HashMap<String, Access>,
    who: Chooser<'_>,
) -> Vec<String> {
    let mut out = vec![default.to_string()];
    if matches!(who, Chooser::Anonymous) {
        return out;
    }
    for t in themes {
        if t.name == default || t.error.is_some() {
            continue;
        }
        let a = effective(&t.name, t.builtin, default, rows);
        let admitted = match (&who, &a.visibility) {
            (_, _) if !a.approved => false,
            (Chooser::Manager, _) => true,
            (Chooser::Person(p), Some(rule)) => rule.admits(Some(p)),
            _ => false,
        };
        if admitted {
            out.push(t.name.clone());
        }
    }
    out
}

/// The theme a person sees: their choice when it is eligible, else the
/// default. The second value is whether a saved choice isn't available
/// (the page says so; the saved key is kept).
pub fn resolve(eligible: &[String], default: &str, chosen: Option<&str>) -> (String, bool) {
    match chosen {
        Some(c) if eligible.iter().any(|e| e == c) => (c.to_string(), false),
        Some(_) => (default.to_string(), true),
        None => (default.to_string(), false),
    }
}

/// An app name as an admin typed it: trimmed, 1 to 40 characters, plain
/// text (no control characters). The problem, for the person, otherwise.
pub fn check_app_name(raw: &str) -> Result<String, String> {
    let name = raw.trim();
    let chars = name.chars().count();
    if chars == 0 {
        return Err("The app name can't be blank".to_string());
    }
    if chars > MAX_APP_NAME_CHARS {
        return Err(format!(
            "The app name is at most {MAX_APP_NAME_CHARS} characters"
        ));
    }
    if name.chars().any(char::is_control) {
        return Err("The app name is plain text on one line".to_string());
    }
    Ok(name.to_string())
}

/// Why a change was refused.
#[derive(Debug)]
pub enum AccessError {
    /// The change would unapprove or restrict the site default (409).
    Default(String),
    /// A value that can't be stored: an app name, or a group that doesn't
    /// exist (422).
    Invalid(String),
    Store(anyhow::Error),
}

impl std::fmt::Display for AccessError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AccessError::Default(m) | AccessError::Invalid(m) => f.write_str(m),
            AccessError::Store(e) => write!(f, "{e:#}"),
        }
    }
}

impl<E: Into<anyhow::Error>> From<E> for AccessError {
    fn from(e: E) -> Self {
        AccessError::Store(e.into())
    }
}

/// A change to one theme's access: each field left out stays.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccessChange {
    #[serde(default)]
    pub approved: Option<bool>,
    #[serde(default)]
    pub visibility: Option<Visibility>,
}

/// A theme's rule as it applies: an "only these people" list with nobody
/// in it means everyone (Phase 18). Themes only: a course's `Only([])`
/// still means nobody. Anything else passes through unchanged.
fn theme_rule(v: Visibility) -> Visibility {
    match v.mode {
        Mode::Only(ref targets) if targets.is_empty() => Visibility::ALL,
        _ => v,
    }
}

const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS theme_access (
         name TEXT PRIMARY KEY,
         approved INTEGER NOT NULL,
         visibility_json TEXT NOT NULL DEFAULT '{\"mode\":\"all\"}',
         updated_by TEXT,
         updated_at INTEGER NOT NULL
     );
     CREATE TABLE IF NOT EXISTS site_settings (
         key TEXT PRIMARY KEY,
         value TEXT NOT NULL,
         updated_by TEXT,
         updated_at INTEGER NOT NULL
     );";

pub struct ThemeAccessStore {
    conn: Mutex<Connection>,
}

impl ThemeAccessStore {
    /// Opens `progress.db` through `db::open`, creates the tables and, the
    /// first time only (no `app_name` yet: the upgrade to 0.14.0), seeds
    /// from `seed()`, which gives the app name and the then-default theme:
    /// the name is stored as the app's, and the default gets a row that
    /// approves it for everyone, so making another theme the default later
    /// never takes it away from anyone (before 0.14.0 everyone saw it).
    /// `INSERT OR IGNORE` both: a row already there (another process's, or
    /// an admin's) is never overwritten. Later starts never call `seed`.
    pub fn open(
        path: &Path,
        now: i64,
        seed: impl FnOnce() -> (String, String),
    ) -> anyhow::Result<Self> {
        let mut conn = crate::db::open(path)?;
        crate::db::create_schema(&mut conn, SCHEMA)?;
        let stored: Option<String> = conn
            .query_row(
                "SELECT value FROM site_settings WHERE key = 'app_name'",
                [],
                |r| r.get(0),
            )
            .optional()?;
        if stored.is_none() {
            let (app_name, default_theme) = seed();
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            tx.execute(
                "INSERT OR IGNORE INTO theme_access (name, approved, visibility_json, updated_by, updated_at) \
                 VALUES (?1, 1, '{\"mode\":\"all\"}', NULL, ?2)",
                params![default_theme, now],
            )
            .context("cannot store the default theme's approval")?;
            tx.execute(
                "INSERT OR IGNORE INTO site_settings (key, value, updated_by, updated_at) \
                 VALUES ('app_name', ?1, NULL, ?2)",
                params![app_name, now],
            )
            .context("cannot store the app name")?;
            tx.commit()?;
        }
        Ok(ThemeAccessStore {
            conn: Mutex::new(conn),
        })
    }

    fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The app's name.
    pub fn app_name(&self) -> anyhow::Result<String> {
        Ok(self.conn().query_row(
            "SELECT value FROM site_settings WHERE key = 'app_name'",
            [],
            |r| r.get(0),
        )?)
    }

    /// Sets the app's name ([`check_app_name`]); returns it as stored.
    pub fn set_app_name(&self, raw: &str, by: &str, now: i64) -> Result<String, AccessError> {
        let name = check_app_name(raw).map_err(AccessError::Invalid)?;
        self.conn().execute(
            "INSERT INTO site_settings (key, value, updated_by, updated_at) \
             VALUES ('app_name', ?1, ?2, ?3) \
             ON CONFLICT (key) DO UPDATE SET value = excluded.value, \
             updated_by = excluded.updated_by, updated_at = excluded.updated_at",
            params![name, by, now],
        )?;
        Ok(name)
    }

    /// Every stored row, by theme name.
    pub fn rows(&self) -> anyhow::Result<HashMap<String, Access>> {
        rows_in(&self.conn())
    }

    /// The live groups `user` is in (none on a database without groups).
    pub fn groups_of(&self, user: &str) -> anyhow::Result<HashSet<String>> {
        let conn = self.conn();
        if !crate::db::has_table(&conn, "cm_groups")?
            || !crate::db::has_table(&conn, "cm_group_members")?
        {
            return Ok(HashSet::new());
        }
        Ok(crate::courses::targets::groups_of(&conn, user)?)
    }

    /// Changes theme `name`'s approval and rule (a field left out stays)
    /// and returns what now applies. `builtin` and `is_default` describe
    /// the theme. The default can't be unapproved or restricted (409); a
    /// rule naming a group that isn't live is 422. The caller has checked
    /// the theme exists and the people a rule names have accounts.
    pub fn set(
        &self,
        name: &str,
        builtin: bool,
        is_default: bool,
        change: &AccessChange,
        by: &str,
        now: i64,
    ) -> Result<Access, AccessError> {
        // Normalised first, so `Only([])` (everyone, for a theme) is never
        // read as a restriction of the default.
        let visibility = change.visibility.clone().map(theme_rule);
        if is_default {
            let restricts = change.approved == Some(false)
                || visibility.as_ref().is_some_and(|v| *v != Visibility::ALL);
            if restricts {
                return Err(AccessError::Default(format!(
                    "{name} is the default theme, so it stays approved for everyone: make another theme the default first"
                )));
            }
        }
        let mut conn = self.conn();
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        if let Some(rule) = &visibility {
            require_live_groups(&tx, rule.targets())?;
        }
        let rows = rows_in(&tx)?;
        let mut now_access = rows
            .get(name)
            .cloned()
            .unwrap_or_else(|| Access::default_for(builtin));
        if let Some(a) = change.approved {
            now_access.approved = a;
        }
        if let Some(v) = visibility {
            now_access.visibility = Some(v);
        }
        // A rule this version can't read stays as stored until replaced.
        let rule_json = match &now_access.visibility {
            Some(v) => serde_json::to_string(v)?,
            None => tx.query_row(
                "SELECT visibility_json FROM theme_access WHERE name = ?1",
                [name],
                |r| r.get(0),
            )?,
        };
        tx.execute(
            "INSERT INTO theme_access (name, approved, visibility_json, updated_by, updated_at) \
             VALUES (?1, ?2, ?3, ?4, ?5) \
             ON CONFLICT (name) DO UPDATE SET approved = excluded.approved, \
             visibility_json = excluded.visibility_json, updated_by = excluded.updated_by, \
             updated_at = excluded.updated_at",
            params![name, now_access.approved, rule_json, by, now],
        )?;
        tx.commit()?;
        Ok(if is_default {
            Access::DEFAULT_THEME
        } else {
            now_access
        })
    }

    /// Theme `name` is new (created, duplicated or imported): unapproved,
    /// with the everyone rule, whatever a row of that name said before.
    pub fn reset(&self, name: &str, by: &str, now: i64) -> anyhow::Result<()> {
        self.conn().execute(
            "INSERT INTO theme_access (name, approved, visibility_json, updated_by, updated_at) \
             VALUES (?1, 0, '{\"mode\":\"all\"}', ?2, ?3) \
             ON CONFLICT (name) DO UPDATE SET approved = 0, \
             visibility_json = excluded.visibility_json, updated_by = excluded.updated_by, \
             updated_at = excluded.updated_at",
            params![name, by, now],
        )?;
        Ok(())
    }
}

fn rows_in(conn: &Connection) -> anyhow::Result<HashMap<String, Access>> {
    let mut stmt = conn.prepare("SELECT name, approved, visibility_json FROM theme_access")?;
    let rows = stmt.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, bool>(1)?,
            r.get::<_, String>(2)?,
        ))
    })?;
    let mut out = HashMap::new();
    for row in rows {
        let (name, approved, rule) = row?;
        out.insert(
            name,
            Access {
                approved,
                visibility: Visibility::parse(&rule).map(theme_rule),
            },
        );
    }
    Ok(out)
}

/// 422 unless every group `targets` names is live in `conn`.
fn require_live_groups(conn: &Connection, targets: &[Target]) -> Result<(), AccessError> {
    let groups = crate::db::has_table(conn, "cm_groups")?;
    for t in targets {
        if let Target::Group(g) = t {
            let live = groups
                && conn
                    .query_row(
                        "SELECT 1 FROM cm_groups WHERE id = ?1 AND removed_at IS NULL",
                        [g],
                        |_| Ok(()),
                    )
                    .optional()?
                    .is_some();
            if !live {
                return Err(AccessError::Invalid(format!("There is no group {g}")));
            }
        }
    }
    Ok(())
}

/// The themes (names, sorted) whose rule names group `id`, on any
/// connection to `progress.db` (a group removal's transaction): a named
/// group can't be removed, since removing one an "except" rule names would
/// widen who sees the theme.
pub fn themes_naming(conn: &Connection, id: &str) -> rusqlite::Result<Vec<String>> {
    if !crate::db::has_table(conn, "theme_access")? {
        return Ok(Vec::new());
    }
    let target = Target::Group(id.to_string());
    let mut stmt = conn.prepare("SELECT name, visibility_json FROM theme_access ORDER BY name")?;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    let mut out = Vec::new();
    for row in rows {
        let (name, rule) = row?;
        if Visibility::parse(&rule).is_some_and(|v| v.targets().contains(&target)) {
            out.push(name);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::courses::visibility::Mode;

    fn summary(name: &str, builtin: bool) -> ThemeSummary {
        ThemeSummary {
            name: name.into(),
            display_name: name.into(),
            builtin,
            error: None,
        }
    }

    fn themes() -> Vec<ThemeSummary> {
        let mut broken = summary("broken", false);
        broken.error = Some("bad".into());
        vec![
            summary("arcade", true),
            summary("studio", true),
            summary("brand", false),
            summary("other", false),
            broken,
        ]
    }

    #[test]
    fn rows_left_out_take_their_kinds_default() {
        let rows = HashMap::new();
        let none = HashSet::new();
        let lee = Person {
            id: "lee",
            groups: &none,
        };
        // Built-ins for everyone; user themes unapproved; broken never.
        assert_eq!(
            eligible(&themes(), "arcade", &rows, Chooser::Person(lee)),
            ["arcade", "studio"]
        );
        // A user theme as the default is always eligible.
        assert_eq!(
            eligible(&themes(), "brand", &rows, Chooser::Person(lee)),
            ["brand", "arcade", "studio"]
        );
        assert_eq!(
            eligible(&themes(), "brand", &rows, Chooser::Anonymous),
            ["brand"]
        );
    }

    #[test]
    fn rules_and_roles_decide() {
        let mut rows = HashMap::new();
        rows.insert(
            "brand".to_string(),
            Access {
                approved: true,
                visibility: Some(Visibility {
                    mode: Mode::Except(vec![Target::Group("g".into())]),
                }),
            },
        );
        rows.insert(
            "other".to_string(),
            Access {
                approved: true,
                visibility: None,
            },
        );
        rows.insert(
            "studio".to_string(),
            Access {
                approved: false,
                visibility: Some(Visibility::ALL),
            },
        );
        let none = HashSet::new();
        let in_g: HashSet<String> = ["g".to_string()].into();
        let kim = Person {
            id: "kim",
            groups: &none,
        };
        let lee = Person {
            id: "lee",
            groups: &in_g,
        };
        assert_eq!(
            eligible(&themes(), "arcade", &rows, Chooser::Person(kim)),
            ["arcade", "brand"]
        );
        assert_eq!(
            eligible(&themes(), "arcade", &rows, Chooser::Person(lee)),
            ["arcade"]
        );
        // Managers see every approved theme, an unreadable rule's too,
        // never an unapproved one.
        assert_eq!(
            eligible(&themes(), "arcade", &rows, Chooser::Manager),
            ["arcade", "brand", "other"]
        );
        // The default ignores its row (studio's says unapproved); arcade,
        // no longer the default, is a built-in without a row.
        assert_eq!(
            eligible(&themes(), "studio", &rows, Chooser::Person(lee)),
            ["studio", "arcade"]
        );
    }

    #[test]
    fn a_choice_resolves_or_falls_back() {
        let e = vec!["arcade".to_string(), "brand".to_string()];
        assert_eq!(resolve(&e, "arcade", None), ("arcade".into(), false));
        assert_eq!(
            resolve(&e, "arcade", Some("brand")),
            ("brand".into(), false)
        );
        assert_eq!(resolve(&e, "arcade", Some("gone")), ("arcade".into(), true));
    }

    #[test]
    fn app_names_are_checked() {
        assert_eq!(check_app_name("  Acme Academy ").unwrap(), "Acme Academy");
        assert!(check_app_name("   ").is_err());
        assert!(check_app_name(&"é".repeat(40)).is_ok());
        assert!(check_app_name(&"é".repeat(41)).is_err());
        assert!(check_app_name("two\nlines").is_err());
    }

    #[test]
    fn the_app_name_is_stored_once() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("progress.db");
        let s =
            ThemeAccessStore::open(&db, 1, || ("Acme".to_string(), "brand".to_string())).unwrap();
        assert_eq!(s.app_name().unwrap(), "Acme");
        s.set_app_name(" Beta ", "ada", 2).unwrap();
        drop(s);
        let s = ThemeAccessStore::open(&db, 3, || panic!("asked again")).unwrap();
        // The then-default was approved for everyone, once.
        let rows = s.rows().unwrap();
        assert_eq!(rows.get("brand"), Some(&Access::DEFAULT_THEME));
        assert_eq!(s.app_name().unwrap(), "Beta");
    }

    #[test]
    fn the_default_cant_be_restricted() {
        let dir = tempfile::tempdir().unwrap();
        let s = ThemeAccessStore::open(&dir.path().join("p.db"), 1, || {
            ("T".to_string(), "seeded".to_string())
        })
        .unwrap();
        let unapprove = AccessChange {
            approved: Some(false),
            visibility: None,
        };
        assert!(matches!(
            s.set("arcade", true, true, &unapprove, "ada", 2),
            Err(AccessError::Default(_))
        ));
        // An empty "only" list means everyone, so only a real list restricts.
        let restrict = AccessChange {
            approved: None,
            visibility: Some(Visibility {
                mode: Mode::Only(vec![Target::User("u1".into())]),
            }),
        };
        assert!(matches!(
            s.set("arcade", true, true, &restrict, "ada", 2),
            Err(AccessError::Default(_))
        ));
        assert!(!s.rows().unwrap().contains_key("arcade"));
        // Not the default: both apply.
        let a = s.set("arcade", true, false, &unapprove, "ada", 2).unwrap();
        assert!(!a.approved);
        // A group that doesn't exist is refused.
        let group = AccessChange {
            approved: None,
            visibility: Some(Visibility {
                mode: Mode::Only(vec![Target::Group("nope".into())]),
            }),
        };
        assert!(matches!(
            s.set("brand", false, false, &group, "ada", 2),
            Err(AccessError::Invalid(_))
        ));
    }
}
