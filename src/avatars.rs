//! Terry avatars (Avatars_Design sections 2 to 5): the fixed set, what
//! unlocks each one, and what the API says about them. Like the rest of
//! the game layer nothing is stored but the learner's choice (the `avatar`
//! preference): whether an avatar is unlocked is worked out from the same
//! events and visible courses as their XP. The art is `web/avatars/<id>.svg`.

use std::borrow::Borrow;
use std::collections::HashSet;

use serde::Serialize;
use serde_json::{json, Value};

use crate::game::{level_for, total_xp};
use crate::module::Module;
use crate::progress::{done_keys, Event};

/// What unlocks an avatar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    /// Everyone has it from the start.
    Always,
    /// Reaching this level ([`crate::game::level_threshold`]).
    Level(u32),
    /// Finishing every lesson of any one course the learner can see.
    FinishCourse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Avatar {
    /// The preference value and the art's file name.
    pub id: &'static str,
    pub name: &'static str,
    pub rule: Rule,
}

/// The avatar of a learner who hasn't chosen one (Alex, 2026-10-18).
pub const DEFAULT: &str = "terry";

/// Every avatar, in the order the page shows them.
pub const AVATARS: [Avatar; 5] = [
    Avatar {
        id: "terry",
        name: "Terry",
        rule: Rule::Always,
    },
    Avatar {
        id: "teacher",
        name: "Teacher Terry",
        rule: Rule::Level(3),
    },
    Avatar {
        id: "scientist",
        name: "Scientist Terry",
        rule: Rule::Level(5),
    },
    Avatar {
        id: "detective",
        name: "Detective Terry",
        rule: Rule::FinishCourse,
    },
    Avatar {
        id: "terrydactyl",
        name: "Terrydactyl",
        rule: Rule::Level(8),
    },
];

/// The avatar called `id`, if there is one.
pub fn find(id: &str) -> Option<&'static Avatar> {
    AVATARS.iter().find(|a| a.id == id)
}

/// The avatar to show for a stored choice: the default when there is none,
/// or when it names one this version doesn't have (a later app's).
pub fn resolve(chosen: Option<&str>) -> &'static Avatar {
    chosen.and_then(find).unwrap_or(&AVATARS[0])
}

/// What the unlocks are worked out from: the learner's XP and whether they
/// have finished a whole course, both over the courses they can see.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Standing {
    pub xp: u32,
    pub finished_course: bool,
}

impl Standing {
    /// The learner's standing from their `events` over `modules` (only the
    /// visible ones), as [`crate::game::summarise`] counts XP and done.
    pub fn of<M: Borrow<Module>>(events: &[Event], modules: &[M]) -> Standing {
        let mut events = events.to_vec();
        events.sort_by_key(|e| e.at);
        Standing {
            xp: total_xp(&events, modules),
            finished_course: modules.iter().any(|m| finished(&events, m.borrow())),
        }
    }

    /// From a progress summary's numbers: its XP and each module's
    /// `(done, total)`.
    pub fn from_parts(xp: u32, modules: impl IntoIterator<Item = (u32, u32)>) -> Standing {
        Standing {
            xp,
            finished_course: modules
                .into_iter()
                .any(|(done, total)| total > 0 && done == total),
        }
    }

    /// The standing after one more pass, from this one (the standing
    /// before it): `xp` more, and the passed lesson's course at `(done,
    /// total)` with the pass counted. What [`Standing::of`] would work out
    /// afresh with the pass added, without reading the history again.
    pub fn after_pass(&self, xp: u32, (done, total): (usize, usize)) -> Standing {
        Standing {
            xp: self.xp + xp,
            finished_course: self.finished_course || (total > 0 && done == total),
        }
    }

    pub fn level(&self) -> u32 {
        level_for(self.xp).0
    }

    /// Whether `a` is unlocked at this standing.
    pub fn unlocks(&self, a: &Avatar) -> bool {
        match a.rule {
            Rule::Always => true,
            Rule::Level(l) => self.level() >= l,
            Rule::FinishCourse => self.finished_course,
        }
    }

    /// The ids unlocked at this standing.
    pub fn unlocked(&self) -> HashSet<&'static str> {
        AVATARS
            .iter()
            .filter(|a| self.unlocks(a))
            .map(|a| a.id)
            .collect()
    }
}

/// Whether every lesson of `m` is done. A course with no lessons is never
/// finished.
fn finished(events: &[Event], m: &Module) -> bool {
    let total = m.lessons().count();
    total > 0 && done_keys(events, m).len() == total
}

impl Rule {
    /// How to unlock it, as the page says it.
    pub fn sentence(&self) -> String {
        match self {
            Rule::Always => "Yours from the start".to_string(),
            Rule::Level(l) => format!("Reach level {l}"),
            Rule::FinishCourse => "Finish a whole course".to_string(),
        }
    }
}

/// One avatar as `/api/progress` lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Listed {
    pub id: &'static str,
    pub name: &'static str,
    pub unlocked: bool,
    pub rule: String,
}

/// Every avatar with whether it is unlocked and how to unlock it.
pub fn listing(standing: &Standing) -> Vec<Listed> {
    AVATARS
        .iter()
        .map(|a| Listed {
            id: a.id,
            name: a.name,
            unlocked: standing.unlocks(a),
            rule: a.rule.sentence(),
        })
        .collect()
}

/// A listing with the game layer off: only the unlocked avatars, without
/// their rules, since how far along someone is counts as score (design
/// section 4). The picker still works from it.
pub fn hide_locked(avatars: &mut Value) {
    if let Some(list) = avatars.as_array_mut() {
        list.retain(|a| a["unlocked"] == json!(true));
        for a in list.iter_mut() {
            if let Some(o) = a.as_object_mut() {
                o.remove("rule");
            }
        }
    }
}

/// The avatars a pass unlocked: those unlocked at `after` and not at
/// `before`, as `{id, name}`, in the set's order.
pub fn newly_unlocked(before: &Standing, after: &Standing) -> Vec<Value> {
    AVATARS
        .iter()
        .filter(|a| after.unlocks(a) && !before.unlocks(a))
        .map(|a| json!({"id": a.id, "name": a.name}))
        .collect()
}

/// Why `chosen` can't be saved as this learner's avatar, for the person;
/// `None` when it can. `stored` is their current choice, which may always
/// be saved again (a chosen avatar stays even if it now reads as locked,
/// design section 2).
pub fn choice_problem(chosen: &str, standing: &Standing, stored: Option<&str>) -> Option<String> {
    if stored == Some(chosen) {
        return None;
    }
    let Some(a) = find(chosen) else {
        return Some("That isn't one of the avatars.".to_string());
    };
    if standing.unlocks(a) {
        return None;
    }
    Some(match a.rule {
        Rule::Always => unreachable!("an Always avatar is never locked"),
        Rule::Level(l) => format!("{} unlocks at level {l}.", a.name),
        Rule::FinishCourse => format!("{} unlocks when you finish a whole course.", a.name),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::level_threshold;

    fn at(xp: u32) -> Standing {
        Standing {
            xp,
            finished_course: false,
        }
    }

    #[test]
    fn levels_unlock_at_their_threshold() {
        assert_eq!(level_threshold(3), 500);
        assert_eq!(level_threshold(5), 1400);
        assert_eq!(level_threshold(8), 3500);
        let teacher = find("teacher").unwrap();
        assert!(!at(499).unlocks(teacher));
        assert!(at(500).unlocks(teacher));
        let scientist = find("scientist").unwrap();
        assert!(!at(1399).unlocks(scientist));
        assert!(at(1400).unlocks(scientist));
        let dactyl = find("terrydactyl").unwrap();
        assert!(!at(3499).unlocks(dactyl));
        assert!(at(3500).unlocks(dactyl));
        // Terry is always there; the detective never by XP alone.
        assert!(at(0).unlocks(find("terry").unwrap()));
        assert!(!at(100_000).unlocks(find("detective").unwrap()));
    }

    #[test]
    fn a_whole_course_unlocks_the_detective() {
        let detective = find("detective").unwrap();
        let short = Standing::from_parts(0, [(3, 4), (0, 2)]);
        assert!(!short.unlocks(detective));
        let done = Standing::from_parts(0, [(3, 4), (2, 2)]);
        assert!(done.unlocks(detective));
        // A course with no lessons finishes nothing.
        assert!(!Standing::from_parts(0, [(0, 0)]).unlocks(detective));
    }

    #[test]
    fn resolve_falls_back_to_terry() {
        assert_eq!(resolve(None).id, DEFAULT);
        assert_eq!(resolve(Some("teacher")).id, "teacher");
        assert_eq!(resolve(Some("a-later-one")).id, DEFAULT);
    }

    #[test]
    fn choices_are_checked_against_the_standing() {
        assert_eq!(choice_problem("terry", &at(0), None), None);
        assert_eq!(choice_problem("teacher", &at(500), None), None);
        assert_eq!(
            choice_problem("teacher", &at(499), None).as_deref(),
            Some("Teacher Terry unlocks at level 3.")
        );
        assert_eq!(
            choice_problem("detective", &at(0), None).as_deref(),
            Some("Detective Terry unlocks when you finish a whole course.")
        );
        assert_eq!(
            choice_problem("rex", &at(0), None).as_deref(),
            Some("That isn't one of the avatars.")
        );
        // The current choice may be saved again, locked or not.
        assert_eq!(choice_problem("teacher", &at(0), Some("teacher")), None);
    }

    #[test]
    fn newly_unlocked_lists_only_the_crossing() {
        assert!(newly_unlocked(&at(400), &at(450)).is_empty());
        let crossed = newly_unlocked(&at(450), &at(1500));
        assert_eq!(
            crossed,
            vec![
                json!({"id": "teacher", "name": "Teacher Terry"}),
                json!({"id": "scientist", "name": "Scientist Terry"}),
            ]
        );
    }

    #[test]
    fn game_off_keeps_only_unlocked_without_rules() {
        let mut v = serde_json::to_value(listing(&at(500))).unwrap();
        assert_eq!(v[1]["rule"], "Reach level 3");
        hide_locked(&mut v);
        assert_eq!(
            v,
            json!([
                {"id": "terry", "name": "Terry", "unlocked": true},
                {"id": "teacher", "name": "Teacher Terry", "unlocked": true},
            ])
        );
    }
}
