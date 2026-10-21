//! Who sees a course (Plan 2e, Alex 2026-10-18): visible to everyone by
//! default, with an override at import and later. A course someone can't
//! see is absent for them: missing from the library (and so from search,
//! which filters it in the page), from the progress page and from a
//! paired device's download list, and every direct link to it answers as
//! an unknown id does.
//!
//! The rule lives in `cm_courses.visibility_json`. Bundled courses are
//! always visible to all: only imported ones carry a rule, and a bundled
//! module that shadows an import's id ignores the import's rule.
//! Admins and facilitators always see every course, and a member of a
//! live event always sees that event's course, so a rule can never break
//! a running event.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::json;

use super::targets::{includes, Person, Target};
use super::{append, get_course, CourseStore, LogEntry, Refusal};
use crate::accounts::{User, UserRole};
use crate::web::{AppState, LibrarySource, ModuleSet};

/// A visibility rule's kind and the targets it names, stored as
/// `{"mode": "all"}`, `{"mode": "only", "targets": [...]}` or
/// `{"mode": "except", "targets": [...]}`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "mode",
    content = "targets",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum Mode {
    /// Everyone, signed in or not (the default).
    #[default]
    All,
    /// Only the people the targets reach (nobody, with none).
    Only(Vec<Target>),
    /// Every signed-in person but those the targets reach.
    Except(Vec<Target>),
}

/// One course's visibility rule.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Visibility {
    pub mode: Mode,
}

impl Visibility {
    pub const ALL: Visibility = Visibility { mode: Mode::All };

    /// A stored rule. One this version can't read hides the course from
    /// everyone the rule could have excluded (fail closed): `None`.
    pub fn parse(json: &str) -> Option<Visibility> {
        serde_json::from_str(json).ok()
    }

    /// Whether the rule lets `user` (a person and their groups; `None`
    /// without a session) see the course. Anything but `All` needs a
    /// session.
    pub fn admits(&self, user: Option<&Person<'_>>) -> bool {
        let reached = |targets: &[Target], u: &Person<'_>| targets.iter().any(|t| includes(t, u));
        match (&self.mode, user) {
            (Mode::All, _) => true,
            (_, None) => false,
            (Mode::Only(t), Some(u)) => reached(t, u),
            (Mode::Except(t), Some(u)) => !reached(t, u),
        }
    }

    /// The targets the rule names.
    pub fn targets(&self) -> &[Target] {
        match &self.mode {
            Mode::All => &[],
            Mode::Only(t) | Mode::Except(t) => t,
        }
    }
}

/// What one viewer may see, read once for a request that weighs several
/// courses (a list): [`can_see`] for one.
pub struct Viewer {
    /// The local app (one learner who has everything), an admin or a
    /// facilitator.
    everything: bool,
    user: Option<String>,
    /// The live groups `user` is in, read when a rule could name one.
    groups: HashSet<String>,
    /// The imported courses whose rule isn't `All`, by id; `None` for a
    /// rule this version can't read.
    rules: HashMap<String, Option<Visibility>>,
    /// The store couldn't be read: every imported course is hidden.
    unreadable: bool,
    /// The module set and where its bundled and imported folders are, to
    /// tell a bundled module from an import.
    set: Arc<ModuleSet>,
    /// `None` without a `--modules` folder: then nothing is bundled.
    bundled_dir: Option<PathBuf>,
    courses_dir: PathBuf,
    /// The module of the live event `user` is a member of.
    event_module: Option<String>,
}

impl Viewer {
    /// The viewer `user` (`None` without a session). Store failures are
    /// logged and hide every imported course (fail closed).
    pub fn load(state: &AppState, user: Option<&User>) -> Viewer {
        let server = state.server.as_ref().filter(|_| state.is_server());
        let manager =
            user.is_some_and(|u| u.has_role(UserRole::Admin) || u.has_role(UserRole::Facilitator));
        let set = state.modules.snapshot();
        let mut viewer = Viewer {
            everything: server.is_none() || manager,
            user: user.map(|u| u.id.clone()),
            groups: HashSet::new(),
            rules: HashMap::new(),
            unreadable: false,
            set,
            bundled_dir: None,
            courses_dir: PathBuf::new(),
            event_module: None,
        };
        let (Some(server), false) = (server, viewer.everything) else {
            return viewer;
        };
        let Some(LibrarySource::Server {
            modules_dir,
            data_dir,
            courses,
        }) = state.modules.source()
        else {
            // A server library without imports holds bundled courses only.
            viewer.everything = true;
            return viewer;
        };
        viewer.bundled_dir.clone_from(modules_dir);
        viewer.courses_dir = crate::module::courses_dir(data_dir);
        match courses.courses() {
            Ok(rows) => {
                for c in rows {
                    let rule = Visibility::parse(&c.visibility_json);
                    if rule.as_ref() != Some(&Visibility::ALL) {
                        if rule.is_none() {
                            (server.log)(format!(
                                "courses: {} has a visibility rule this version can't read, so it is hidden",
                                c.id
                            ));
                        }
                        viewer.rules.insert(c.id, rule);
                    }
                }
            }
            Err(e) => {
                (server.log)(format!(
                    "courses: visibility rules couldn't be read, so imported courses are hidden: {e:#}"
                ));
                viewer.unreadable = true;
            }
        }
        if let (Some(u), false) = (&viewer.user, viewer.rules.is_empty()) {
            match courses.groups_of(u) {
                Ok(g) => viewer.groups = g,
                Err(e) => {
                    (server.log)(format!(
                        "courses: a person's groups couldn't be read, so imported courses are hidden: {e:#}"
                    ));
                    viewer.unreadable = true;
                }
            }
        }
        if let Some(u) = &viewer.user {
            if viewer.unreadable || !viewer.rules.is_empty() {
                match server.events.live_event_ref(u) {
                    Ok(ev) => viewer.event_module = ev.map(|e| e.module_id),
                    Err(e) => (server.log)(format!(
                        "courses: a member's live event couldn't be read for visibility: {e}"
                    )),
                }
            }
        }
        viewer
    }

    /// Whether the loaded module `id` is from the server's `--modules`
    /// folder: its folder is in that one, not under `{data}/courses`.
    /// Never, on a server without one.
    fn bundled(&self, id: &str) -> bool {
        let Some(dir) = &self.bundled_dir else {
            return false;
        };
        self.set.modules.iter().any(|m| {
            m.id == id && m.root.starts_with(dir) && !m.root.starts_with(&self.courses_dir)
        })
    }

    /// This viewer without the live-event exemption: what a paired
    /// device's course list and bundle use. The exemption covers playing
    /// the course in the web app during the event only; a device would
    /// keep a hidden course's copy after the event ends.
    pub fn without_event(mut self) -> Self {
        self.event_module = None;
        self
    }

    /// Whether this viewer sees course `id`.
    pub fn sees(&self, id: &str) -> bool {
        if self.everything || self.bundled(id) || self.event_module.as_deref() == Some(id) {
            return true;
        }
        if self.unreadable {
            return false;
        }
        match self.rules.get(id) {
            None => true,
            Some(None) => false,
            Some(Some(rule)) => rule.admits(
                self.user
                    .as_deref()
                    .map(|id| Person {
                        id,
                        groups: &self.groups,
                    })
                    .as_ref(),
            ),
        }
    }

    /// Whether every course is visible to this viewer, so a list needs no
    /// filtering.
    pub fn sees_everything(&self) -> bool {
        self.everything || (!self.unreadable && self.rules.is_empty())
    }
}

/// Whether `user` (`None` without a session) sees course `module_id`:
/// admins and facilitators always; a member of a live event on that
/// course always; otherwise its rule. Always in the local app.
pub fn can_see(state: &AppState, user: Option<&User>, module_id: &str) -> bool {
    Viewer::load(state, user).sees(module_id)
}

/// Why an upload's rule can't apply to `id`, already imported with
/// another rule: an upload sets the rule only for a new course.
pub fn upload_rule_conflict(id: &str) -> String {
    format!(
        "{id} is already imported with another visibility: an upload sets it only for a new course, so change it on the course's page"
    )
}

/// The people (usernames) who hold a live assignment of `course` that
/// `to` would hide it from, read in the same transaction as the change
/// (E10). Admins and facilitators always see it, so never count.
/// E10 for a rule `to` on `course`: refused (409, naming them) when it
/// would hide the course from someone with a live assignment of it.
/// [`CourseStore::set_visibility`] and a new import's rule both use it:
/// since Plan 2e.1 a new import can take an id that has assignments from
/// when a server bundled it.
pub(super) fn refuse_hiding_assignees(
    conn: &rusqlite::Connection,
    course: &str,
    to: &Visibility,
) -> Result<(), Refusal> {
    let orphaned = super::assign::hidden_assignees(conn, course, Some(to))?;
    if orphaned.is_empty() {
        return Ok(());
    }
    Err(Refusal::Conflict(format!(
        "That would hide {course} from {}, who {} an assignment of it: remove {} first",
        super::assign::listed(&orphaned),
        if orphaned.len() == 1 { "has" } else { "have" },
        if orphaned.len() == 1 { "it" } else { "them" },
    )))
}

impl CourseStore {
    /// [`refuse_hiding_assignees`] for an import's rule, before it stages
    /// anything (the dry run reports it too); the install checks it again
    /// in its own transaction.
    pub fn check_import_rule(&self, course: &str, to: &Visibility) -> Result<(), Refusal> {
        refuse_hiding_assignees(&self.conn(), course, to)
    }

    /// Sets imported course `course`'s rule to `to`, appending a
    /// `visibility` row to `cm_log` in the same IMMEDIATE transaction
    /// (outcome `ok`, or `unchanged` for the rule it already has).
    /// Refused (409, naming them) when it would hide the course from
    /// someone with an assignment of it; 404 for an unknown course.
    /// Returns whether the rule changed.
    pub fn set_visibility(
        &self,
        course: &str,
        to: &Visibility,
        by: Option<&str>,
    ) -> Result<bool, Refusal> {
        self.write(|tx, now| {
            let c = get_course(tx, course)?
                .ok_or_else(|| Refusal::NotFound(format!("No course {course}")))?;
            super::groups::require_live(tx, to.targets())?;
            refuse_hiding_assignees(tx, course, to)?;
            let changed = Visibility::parse(&c.visibility_json).as_ref() != Some(to);
            if changed {
                tx.execute(
                    "UPDATE cm_courses SET visibility_json = ?2 WHERE id = ?1",
                    rusqlite::params![course, serde_json::to_string(to)?],
                )?;
            }
            let from = serde_json::from_str::<serde_json::Value>(&c.visibility_json)
                .unwrap_or(serde_json::Value::Null);
            append(
                tx,
                now,
                &LogEntry {
                    actor: by,
                    action: "visibility",
                    course_id: Some(course),
                    source_id: c.source_id.as_deref(),
                    outcome: if changed { "ok" } else { "unchanged" },
                    data: json!({ "from": from, "to": to }),
                },
            )?;
            Ok(changed)
        })
    }

    /// Course `course`'s rule, if it is imported; `Some(None)` for a rule
    /// this version can't read.
    pub fn visibility(&self, course: &str) -> anyhow::Result<Option<Option<Visibility>>> {
        Ok(self
            .course(course)?
            .map(|c| Visibility::parse(&c.visibility_json)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user(id: &str) -> Target {
        Target::User(id.into())
    }

    #[test]
    fn stored_forms() {
        assert_eq!(
            serde_json::to_string(&Visibility::ALL).unwrap(),
            r#"{"mode":"all"}"#
        );
        let only = Visibility {
            mode: Mode::Only(vec![user("u1")]),
        };
        let text = serde_json::to_string(&only).unwrap();
        assert_eq!(text, r#"{"mode":"only","targets":[{"user":"u1"}]}"#);
        assert_eq!(Visibility::parse(&text), Some(only));
        // The schema's default is the `All` rule.
        assert_eq!(
            Visibility::parse(r#"{"mode":"all"}"#),
            Some(Visibility::ALL)
        );
        for bad in [
            r#"{"mode":"hidden"}"#,
            r#"{"mode":"only"}"#,
            r#"{"mode":"all","colour":"red"}"#,
            r#"{"mode":"except","targets":[{"team":"g"}]}"#,
            r#"{"mode":"except","targets":[{"user":"u","x":1}]}"#,
        ] {
            assert_eq!(Visibility::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn group_rules_parse() {
        let text = r#"{"mode":"except","targets":[{"group":"g"}]}"#;
        assert_eq!(
            Visibility::parse(text),
            Some(Visibility {
                mode: Mode::Except(vec![Target::Group("g".into())]),
            })
        );
    }

    #[test]
    fn rules_admit() {
        let only = Visibility {
            mode: Mode::Only(vec![user("a")]),
        };
        let except = Visibility {
            mode: Mode::Except(vec![user("a")]),
        };
        let nobody = Visibility {
            mode: Mode::Only(vec![]),
        };
        let none = HashSet::new();
        let in_g: HashSet<String> = ["g".to_string()].into();
        let a = Person {
            id: "a",
            groups: &none,
        };
        let b = Person {
            id: "b",
            groups: &none,
        };
        let c = Person {
            id: "c",
            groups: &in_g,
        };
        assert!(Visibility::ALL.admits(None) && Visibility::ALL.admits(Some(&a)));
        assert!(only.admits(Some(&a)) && !only.admits(Some(&b)) && !only.admits(None));
        assert!(!except.admits(Some(&a)) && except.admits(Some(&b)) && !except.admits(None));
        assert!(!nobody.admits(Some(&a)));
        let group = |mode: fn(Vec<Target>) -> Mode| Visibility {
            mode: mode(vec![Target::Group("g".into())]),
        };
        assert!(group(Mode::Only).admits(Some(&c)) && !group(Mode::Only).admits(Some(&a)));
        assert!(!group(Mode::Except).admits(Some(&c)) && group(Mode::Except).admits(Some(&a)));
    }
}
