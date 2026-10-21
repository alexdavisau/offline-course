//! Who may manage which course (Plan 2e, Alex Q1 2026-10-20): the one
//! place per-course rights are decided.
//!
//! The course routes are open to admins and facilitators
//! (`roles::COURSE_ROUTES`); importing a new course and reading the lists
//! need only that. Changing an existing course (activate, remove, and in
//! later tasks its visibility and a source's secret) asks
//! [`CoursePolicy::can_manage`]: admins always; facilitators by the
//! server's `--facilitator-course-scope` (`all`, the default: every
//! imported course and source; `own`: the courses they imported and the
//! sources they added); nobody for a bundled course, which only a new
//! image changes.

use crate::accounts::{User, UserRole};

/// Which courses a facilitator manages (`--facilitator-course-scope`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, clap::ValueEnum)]
pub enum FacilitatorScope {
    /// Every imported course and every source (Alex Q1: the default).
    #[default]
    All,
    /// Only the courses they imported and the sources they added.
    Own,
}

/// What is being managed, as far as rights go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Managed<'a> {
    /// A module the image ships: read-only for everyone.
    Bundled,
    /// An imported course, with the user id that imported it.
    Imported { imported_by: Option<&'a str> },
    /// A GitHub source (Task 5), with the user id that added it.
    Source { added_by: Option<&'a str> },
}

/// Per-course rights, built from the server's configuration.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CoursePolicy {
    pub scope: FacilitatorScope,
}

impl CoursePolicy {
    pub fn new(scope: FacilitatorScope) -> Self {
        CoursePolicy { scope }
    }

    /// Whether `user` may change `what`: admins always; facilitators by
    /// the scope; nobody for a bundled course.
    pub fn can_manage(&self, user: &User, what: Managed<'_>) -> bool {
        let owner = match what {
            Managed::Bundled => return false,
            Managed::Imported { imported_by } => imported_by,
            Managed::Source { added_by } => added_by,
        };
        if user.has_role(UserRole::Admin) {
            return true;
        }
        if !user.has_role(UserRole::Facilitator) {
            return false;
        }
        match self.scope {
            FacilitatorScope::All => true,
            FacilitatorScope::Own => owner == Some(user.id.as_str()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user(id: &str, roles: &[UserRole]) -> User {
        User {
            id: id.into(),
            username: id.into(),
            display_name: id.into(),
            roles: roles.to_vec(),
            team_id: None,
            created_at: 0,
            disabled: false,
        }
    }

    #[test]
    fn rights_by_role_and_scope() {
        let admin = user("a", &[UserRole::Admin]);
        let fay = user("f", &[UserRole::Facilitator]);
        let gus = user("g", &[UserRole::Facilitator]);
        let lee = user("l", &[UserRole::Learner]);
        let fays = Managed::Imported {
            imported_by: Some("f"),
        };
        let source = Managed::Source {
            added_by: Some("f"),
        };
        let unknown = Managed::Imported { imported_by: None };
        for scope in [FacilitatorScope::All, FacilitatorScope::Own] {
            let p = CoursePolicy::new(scope);
            for who in [&admin, &fay, &gus, &lee] {
                assert!(!p.can_manage(who, Managed::Bundled), "{scope:?} {}", who.id);
            }
            assert!(p.can_manage(&admin, fays) && p.can_manage(&admin, unknown));
            assert!(p.can_manage(&fay, fays) && p.can_manage(&fay, source));
            assert!(!p.can_manage(&lee, fays));
            let all = scope == FacilitatorScope::All;
            assert_eq!(p.can_manage(&gus, fays), all);
            assert_eq!(p.can_manage(&gus, source), all);
            assert_eq!(p.can_manage(&fay, unknown), all);
        }
        assert_eq!(CoursePolicy::default().scope, FacilitatorScope::All);
    }
}
