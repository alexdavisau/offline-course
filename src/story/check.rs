//! The story-map checks (Adventure_Design §3.6): everything the validator
//! can say about a story without a learner, from a missing scene to a trap
//! that no ending can be reached from. `static_problems` runs these, so a
//! downloaded module gets them too.
//!
//! Reachability is one breadth-first search over `(scene, known facts)`
//! states, the same shape as `engine::best_path`, capped at
//! `MAX_STORY_STATES`. Past the cap the search-based checks are skipped and
//! the story is reported as too tangled to certify.

use super::engine::MAX_STORY_STATES;
use super::{Ending, Story};
use crate::diag::Diagnostic;
use crate::module::Lesson;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::fs;
use std::path::Path;

type Facts<'a> = BTreeSet<&'a str>;

/// A story with no `start` scene: the validator's message, and the local
/// app's answer when an unvalidated story is played.
pub const NO_START: &str = "a story needs scenes/start.md";

/// Every `(scene, facts)` state reachable from `start`, with the choices
/// taken between them.
struct Search<'a> {
    /// Scene id and facts known on arrival, in discovery order.
    states: Vec<(&'a str, Facts<'a>)>,
    /// Successor states of each state.
    edges: Vec<Vec<usize>>,
    /// The state each one was first reached from.
    parent: Vec<Option<usize>>,
    /// Set when the search hit `MAX_STORY_STATES` and stopped.
    overflow: bool,
}

/// Search from `start`, never entering the scene `skip` (used to test
/// whether a scene lies on every path).
fn explore<'a>(story: &'a Story, skip: Option<&str>) -> Search<'a> {
    let mut search = Search {
        states: Vec::new(),
        edges: Vec::new(),
        parent: Vec::new(),
        overflow: false,
    };
    let Some(start) = story.scenes.get("start") else {
        return search;
    };
    if skip == Some("start") {
        return search;
    }
    let mut seen: HashMap<(&str, Facts), usize> = HashMap::new();
    let first: Facts = start.reveals.iter().map(String::as_str).collect();
    seen.insert(("start", first.clone()), 0);
    search.states.push(("start", first));
    search.edges.push(Vec::new());
    search.parent.push(None);
    let mut queue = VecDeque::from([0]);
    while let Some(n) = queue.pop_front() {
        let (id, facts) = search.states[n].clone();
        let scene = &story.scenes[id];
        if scene.ending.is_some() {
            continue;
        }
        for c in &scene.choices {
            if !c.needs.iter().all(|f| facts.contains(f.as_str())) || skip == Some(c.to.as_str()) {
                continue;
            }
            let Some((to, next)) = story.scenes.get_key_value(&c.to) else {
                continue;
            };
            let mut known = facts.clone();
            known.extend(next.reveals.iter().map(String::as_str));
            let key = (to.as_str(), known);
            let idx = match seen.get(&key) {
                Some(&i) => i,
                None => {
                    if seen.len() >= MAX_STORY_STATES {
                        search.overflow = true;
                        return search;
                    }
                    let i = search.states.len();
                    search.states.push(key.clone());
                    search.edges.push(Vec::new());
                    search.parent.push(Some(n));
                    seen.insert(key, i);
                    queue.push_back(i);
                    i
                }
            };
            search.edges[n].push(idx);
        }
    }
    search
}

/// A scene's `decisive`, unless it is missing or blank.
fn decisive_of(scene: &super::Scene) -> Option<&str> {
    scene.decisive.as_deref().filter(|d| !d.trim().is_empty())
}

fn diag(file: &Path, line: Option<usize>, message: impl Into<String>) -> Diagnostic {
    Diagnostic {
        file: file.to_path_buf(),
        line,
        message: message.into(),
    }
}

/// The 1-based line of the first line in `file` that `pick` accepts.
fn find_line(file: &Path, pick: impl Fn(&str) -> bool) -> Option<usize> {
    let text = fs::read_to_string(file).ok()?;
    text.lines()
        .position(|l| pick(l.trim_start()))
        .map(|i| i + 1)
}

/// Every problem in a story lesson's map, each pinned to its file and line.
pub fn story_problems(l: &Lesson, s: &Story) -> Vec<Diagnostic> {
    let mut out = Vec::new();

    // A story lesson is only scenes and a final question. (`[run]` is
    // already refused by the loader for any non-editor lesson.)
    if !l.editable.is_empty() {
        let line = find_line(&l.file, |t| {
            t.strip_prefix("editable")
                .is_some_and(|r| r.trim_start().starts_with('='))
        });
        out.push(diag(
            &l.file,
            line,
            "a story lesson can't have editable files",
        ));
    }

    // Checks that need no search: every id resolves, endings are sound.
    let facts: HashSet<&str> = s.facts.iter().map(|f| f.id.as_str()).collect();
    for scene in s.scenes.values() {
        for r in &scene.reveals {
            if !facts.contains(r.as_str()) {
                let line = find_line(&scene.file, |t| t.starts_with("reveals"));
                out.push(diag(
                    &scene.file,
                    line,
                    format!("reveals \"{r}\", which facts.toml doesn't define"),
                ));
            }
        }
        if scene.ending.is_some() && !scene.choices.is_empty() {
            out.push(diag(
                &scene.file,
                None,
                "an ending scene can't have choices",
            ));
        }
        let mut targets = HashSet::new();
        for c in &scene.choices {
            if !s.scenes.contains_key(&c.to) {
                out.push(diag(
                    &scene.file,
                    Some(c.line),
                    format!("choice leads to \"{}\", which has no scene", c.to),
                ));
            }
            for n in &c.needs {
                if !facts.contains(n.as_str()) {
                    out.push(diag(
                        &scene.file,
                        Some(c.line),
                        format!("needs \"{n}\", which facts.toml doesn't define"),
                    ));
                }
            }
            if !targets.insert(c.to.as_str()) {
                out.push(diag(
                    &scene.file,
                    Some(c.line),
                    format!(
                        "two choices lead to \"{}\"; give each choice its own scene",
                        c.to
                    ),
                ));
            }
        }
        if scene.ending == Some(Ending::Fatal)
            && (decisive_of(scene).is_none()
                || scene
                    .better_md
                    .as_deref()
                    .is_none_or(|b| b.trim().is_empty()))
        {
            out.push(diag(
                &scene.file,
                None,
                "a fatal ending needs decisive and better",
            ));
        }
        // `decisive` names the scene whose choice sealed this ending: a
        // scene with choices, never an ending (this one or another).
        if let (Some(Ending::Fatal), Some(d)) = (scene.ending, decisive_of(scene)) {
            let why = match s.scenes.get(d) {
                None => Some(format!("decisive \"{d}\" names no scene")),
                Some(_) if d == scene.id => Some(format!(
                    "decisive \"{d}\" is this ending itself, not the choice that sealed it"
                )),
                Some(t) if t.ending.is_some() => Some(format!(
                    "decisive \"{d}\" is an ending, not the choice that sealed this one"
                )),
                Some(_) => None,
            };
            if let Some(why) = why {
                let line = find_line(&scene.file, |t| t.starts_with("decisive"));
                out.push(diag(&scene.file, line, why));
            }
        }
    }

    if !s.scenes.contains_key("start") {
        out.push(diag(&l.file, None, NO_START));
        return out;
    }

    let search = explore(s, None);
    if search.overflow {
        out.push(diag(
            &l.file,
            None,
            format!("too many fact combinations to check (over {MAX_STORY_STATES})"),
        ));
        return out;
    }
    let n = search.states.len();

    // Which scenes can be reached at all, and with which facts.
    let mut at: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, (id, _)) in search.states.iter().enumerate() {
        at.entry(id).or_default().push(i);
    }
    for (id, scene) in &s.scenes {
        if !at.contains_key(id.as_str()) {
            out.push(diag(&scene.file, None, "no path reaches this scene"));
        }
    }

    // A state can finish if an ending is reachable from it: walk the
    // edges backwards from every ending state.
    let mut back: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (from, tos) in search.edges.iter().enumerate() {
        for &to in tos {
            back[to].push(from);
        }
    }
    let mut can_end = vec![false; n];
    let mut queue = VecDeque::new();
    for (i, (id, _)) in search.states.iter().enumerate() {
        if s.scenes[*id].ending.is_some() {
            can_end[i] = true;
            queue.push_back(i);
        }
    }
    while let Some(i) = queue.pop_front() {
        for &p in &back[i] {
            if !can_end[p] {
                can_end[p] = true;
                queue.push_back(p);
            }
        }
    }

    let mut dead_reported = HashSet::new();
    let mut trap_reported = HashSet::new();
    for (i, (id, known)) in search.states.iter().enumerate() {
        let scene = &s.scenes[*id];
        if scene.ending.is_some() {
            continue;
        }
        let visible = scene
            .choices
            .iter()
            .any(|c| c.needs.iter().all(|f| known.contains(f.as_str())));
        if !visible {
            if dead_reported.insert(*id) {
                let missing: BTreeSet<&str> = scene
                    .choices
                    .iter()
                    .flat_map(|c| c.needs.iter().map(String::as_str))
                    .filter(|f| !known.contains(f))
                    .collect();
                let hint = if missing.is_empty() {
                    String::new()
                } else {
                    format!(
                        " (needs: {})",
                        missing.into_iter().collect::<Vec<_>>().join(", ")
                    )
                };
                out.push(diag(
                    &scene.file,
                    None,
                    format!("a learner can arrive here with no visible choice{hint}"),
                ));
            }
        } else if !can_end[i]
            && search.parent[i].is_none_or(|p| can_end[p])
            && trap_reported.insert(*id)
        {
            // The first trapped state on a path is the way in; the rest of
            // the trap is just downstream of it.
            out.push(diag(
                &scene.file,
                None,
                "from here no ending can be reached",
            ));
        }
    }

    // A choice that needs facts must be visible in some reachable state.
    for (id, states) in &at {
        let scene = &s.scenes[*id];
        if scene.ending.is_some() {
            continue;
        }
        for c in &scene.choices {
            if c.needs.is_empty() || c.needs.iter().any(|f| !facts.contains(f.as_str())) {
                continue;
            }
            let shown = states.iter().any(|&i| {
                c.needs
                    .iter()
                    .all(|f| search.states[i].1.contains(f.as_str()))
            });
            if shown {
                continue;
            }
            let never = c
                .needs
                .iter()
                .find(|f| {
                    !states
                        .iter()
                        .any(|&i| search.states[i].1.contains(f.as_str()))
                })
                .unwrap_or(&c.needs[0]);
            out.push(diag(
                &scene.file,
                Some(c.line),
                format!("needs \"{never}\", but no reachable scene reveals it first"),
            ));
        }
    }

    let good = search
        .states
        .iter()
        .any(|(id, _)| s.scenes[*id].ending == Some(Ending::Good));
    if !good {
        out.push(diag(&l.file, None, "no good ending can be reached"));
    }

    // `decisive` must dominate its ending: with that scene taken away, the
    // ending can no longer be reached. One that names no scene, or an
    // ending, was reported above.
    let mut without: HashMap<&str, HashSet<&str>> = HashMap::new();
    for (id, scene) in &s.scenes {
        let (Some(Ending::Fatal), Some(d)) = (scene.ending, decisive_of(scene)) else {
            continue;
        };
        if !at.contains_key(id.as_str()) || s.scenes.get(d).is_none_or(|t| t.ending.is_some()) {
            continue;
        }
        let reach = without.entry(d).or_insert_with(|| {
            explore(s, Some(d))
                .states
                .iter()
                .map(|(sid, _)| *sid)
                .collect()
        });
        if reach.contains(id.as_str()) {
            out.push(diag(
                &scene.file,
                None,
                format!("decisive scene \"{d}\" isn't on every path to this ending"),
            ));
        }
    }
    out
}
