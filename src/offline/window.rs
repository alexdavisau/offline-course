//! The phone window of a course (PWA design section 3.3): which lessons a
//! phone can open now, offline and online.

use super::tier::{phone_tier, PhoneTier};
use crate::module::{Lesson, Module};
use serde::Serialize;
use std::collections::HashSet;

/// The lessons a phone may open, and what stops it going further.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct PhoneWindow {
    pub online_open: Vec<String>,
    pub offline_open: Vec<String>,
    pub blocked_online: Option<String>,
    pub blocked_offline: Option<String>,
    pub start_on_computer: bool,
}

/// The phone window of `m` for a learner who has passed `passed` (keys, at
/// any revision: [`crate::progress::ProgressStore::passed_any_revision`]).
///
/// A lesson is open if it is before the first not-passed blocker of its
/// route, or is passed (so finished work stays open for review). Online, a
/// blocker is a computer lesson; offline, any lesson that is not offline.
/// A module with `[certificate] complete_when` has routes: each chapter
/// before the one holding a `complete_when` lesson is windowed on its own,
/// and that chapter and those after it (the closing part) start only once
/// some route chapter has every lesson passed. Otherwise the whole module
/// is one route.
pub fn phone_window(m: &Module, passed: &HashSet<String>, sandbox_on: bool) -> PhoneWindow {
    let tier = |l: &Lesson| phone_tier(l, sandbox_on);
    let (routes, closing) = split_routes(m);
    let route_done = routes
        .iter()
        .any(|r| !r.is_empty() && r.iter().all(|l| passed.contains(&l.key)));
    let closing_open = routes.is_empty() || route_done;

    let mut online: HashSet<&str> = HashSet::new();
    let mut offline: HashSet<&str> = HashSet::new();
    let mut blocked_online: Vec<&str> = Vec::new();
    let mut blocked_offline: Vec<&str> = Vec::new();
    let parts = routes
        .iter()
        .map(|r| (r, true))
        .chain(std::iter::once((&closing, closing_open)));
    for (part, started) in parts {
        let (mut on_stopped, mut off_stopped) = (!started, !started);
        for l in part {
            let done = passed.contains(&l.key);
            let t = tier(l);
            // The first not-passed blocker is itself shut, and shuts the
            // rest of its route behind it.
            if !done && started && !on_stopped && t == PhoneTier::Computer {
                on_stopped = true;
                blocked_online.push(&l.key);
            }
            if !done && started && !off_stopped && t != PhoneTier::Offline {
                off_stopped = true;
                blocked_offline.push(&l.key);
            }
            if done || !on_stopped {
                online.insert(&l.key);
            }
            if done || !off_stopped {
                offline.insert(&l.key);
            }
        }
    }
    // Module order for the lists and for "first blocker".
    let in_order = |set: &HashSet<&str>| -> Vec<String> {
        m.lessons()
            .filter(|l| set.contains(l.key.as_str()))
            .map(|l| l.key.clone())
            .collect()
    };
    let first = |keys: &[&str]| -> Option<String> {
        m.lessons()
            .find(|l| keys.contains(&l.key.as_str()))
            .map(|l| l.key.clone())
    };
    let online_open = in_order(&online);
    PhoneWindow {
        start_on_computer: m.lessons().next().is_some() && online_open.is_empty(),
        online_open,
        offline_open: in_order(&offline),
        blocked_online: first(&blocked_online),
        blocked_offline: first(&blocked_offline),
    }
}

/// The module's routes (each chapter before the closing part, in lesson
/// order) and its closing part. Without `complete_when` (or when none of
/// its lessons is found) the whole module is one route and the closing part
/// is empty.
fn split_routes(m: &Module) -> (Vec<Vec<&Lesson>>, Vec<&Lesson>) {
    let closing_at = m.certificate.complete_when.as_ref().and_then(|keys| {
        m.chapters
            .iter()
            .position(|c| c.lessons.iter().any(|l| keys.contains(&l.key)))
    });
    match closing_at {
        Some(i) => (
            m.chapters[..i]
                .iter()
                .map(|c| c.lessons.iter().collect())
                .collect(),
            m.chapters[i..].iter().flat_map(|c| &c.lessons).collect(),
        ),
        None => (vec![m.lessons().collect()], Vec::new()),
    }
}
