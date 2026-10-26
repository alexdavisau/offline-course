//! The pure story engine (Adventure_Design §2.2, §2.3, D4, D5): replay a
//! learner's path into a notebook and the choices on offer, find the best
//! path, and list the detours a path took. No I/O; the validator, the
//! server route and the player all build on this.

use super::{Ending, Story};
use std::collections::{BTreeSet, HashMap, VecDeque};

/// The most `(scene, known facts)` states `best_path` will explore. A
/// story whose search needs more is too tangled to certify (Task 3 reuses
/// this cap for the validator).
pub const MAX_STORY_STATES: usize = 100_000;

/// Where a path has got to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoryState {
    /// The scene ids visited, in order (the valid prefix on error).
    pub path: Vec<String>,
    /// Fact ids known along the path, in the order they were learned.
    pub facts: Vec<String>,
    /// Indexes into the current scene's `choices` whose `needs` are met.
    pub visible: Vec<usize>,
    /// The current scene's ending, if it is one.
    pub ending: Option<Ending>,
}

/// Why a path could not be replayed. `step` is the 0-based index into the
/// path of the first scene that does not fit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplayError {
    /// The scene id does not exist.
    UnknownScene { step: usize },
    /// No visible choice of the previous scene leads here.
    NotAChoice { step: usize },
    /// The previous scene was an ending.
    PastEnding { step: usize },
    /// The path has no scenes.
    Empty,
}

fn visible_choices(story: &Story, scene: &str, facts: &[String]) -> Vec<usize> {
    story.scenes.get(scene).map_or_else(Vec::new, |s| {
        s.choices
            .iter()
            .enumerate()
            .filter(|(_, c)| c.needs.iter().all(|n| facts.contains(n)))
            .map(|(i, _)| i)
            .collect()
    })
}

fn learn(story: &Story, scene: &str, facts: &mut Vec<String>) {
    if let Some(s) = story.scenes.get(scene) {
        for f in &s.reveals {
            if !facts.contains(f) {
                facts.push(f.clone());
            }
        }
    }
}

/// Replay `path` from `start`. On error the state is the longest valid
/// prefix, so the player can still show where the learner got to.
pub fn replay(story: &Story, path: &[String]) -> Result<StoryState, (ReplayError, StoryState)> {
    let mut state = StoryState {
        path: Vec::new(),
        facts: Vec::new(),
        visible: Vec::new(),
        ending: None,
    };
    for (step, id) in path.iter().enumerate() {
        let Some(scene) = story.scenes.get(id) else {
            return Err((ReplayError::UnknownScene { step }, state));
        };
        if step == 0 {
            if id != "start" {
                return Err((ReplayError::NotAChoice { step }, state));
            }
        } else {
            let prev = &story.scenes[state.path.last().expect("step > 0 has a prefix")];
            if prev.ending.is_some() {
                return Err((ReplayError::PastEnding { step }, state));
            }
            if !state.visible.iter().any(|&i| prev.choices[i].to == *id) {
                return Err((ReplayError::NotAChoice { step }, state));
            }
        }
        state.path.push(id.clone());
        learn(story, id, &mut state.facts);
        state.visible = visible_choices(story, id, &state.facts);
        state.ending = scene.ending;
    }
    if state.path.is_empty() {
        return Err((ReplayError::Empty, state));
    }
    Ok(state)
}

/// The shortest path from `start` to any good ending that respects
/// `needs`, ties broken by choice order. `None` when no good ending can be
/// reached, or the search passes `MAX_STORY_STATES`.
pub fn best_path(story: &Story) -> Option<Vec<String>> {
    story.scenes.get("start")?;
    // A state is a scene plus the facts known on arrival; `nodes` holds
    // each state's scene and the index of the state it came from.
    type Key = (String, BTreeSet<String>);
    let mut seen: HashMap<Key, usize> = HashMap::new();
    let mut nodes: Vec<(String, Option<usize>)> = Vec::new();
    let mut known: Vec<BTreeSet<String>> = Vec::new();
    let mut queue = VecDeque::new();

    let mut facts = Vec::new();
    learn(story, "start", &mut facts);
    let facts: BTreeSet<String> = facts.into_iter().collect();
    seen.insert(("start".to_string(), facts.clone()), 0);
    nodes.push(("start".to_string(), None));
    known.push(facts);
    queue.push_back(0);

    while let Some(n) = queue.pop_front() {
        let scene = &story.scenes[&nodes[n].0];
        if scene.ending == Some(Ending::Good) {
            let mut path = Vec::new();
            let mut at = Some(n);
            while let Some(i) = at {
                path.push(nodes[i].0.clone());
                at = nodes[i].1;
            }
            path.reverse();
            return Some(path);
        }
        if scene.ending.is_some() {
            continue;
        }
        for c in &scene.choices {
            if !c.needs.iter().all(|f| known[n].contains(f)) {
                continue;
            }
            let Some(next) = story.scenes.get(&c.to) else {
                continue;
            };
            let mut facts = known[n].clone();
            facts.extend(next.reveals.iter().cloned());
            let key = (c.to.clone(), facts);
            if seen.contains_key(&key) {
                continue;
            }
            if seen.len() >= MAX_STORY_STATES {
                return None;
            }
            let idx = nodes.len();
            nodes.push((c.to.clone(), Some(n)));
            known.push(key.1.clone());
            seen.insert(key, idx);
            queue.push_back(idx);
        }
    }
    None
}

/// `(step, cost)` for each choice on `path` that has a `cost` and is not
/// the same move as `best` makes at that position. `step` is the 1-based
/// step the choice was taken at. Stops at the first step that does not
/// replay.
pub fn detours(story: &Story, path: &[String], best: &[String]) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let mut facts = Vec::new();
    for i in 0..path.len() {
        learn(story, &path[i], &mut facts);
        let Some(next) = path.get(i + 1) else { break };
        let Some(scene) = story.scenes.get(&path[i]) else {
            break;
        };
        let Some(choice) = scene
            .choices
            .iter()
            .find(|c| c.to == *next && c.needs.iter().all(|n| facts.contains(n)))
        else {
            break;
        };
        let on_best = best.get(i) == Some(&path[i]) && best.get(i + 1) == Some(next);
        if let (Some(cost), false) = (&choice.cost, on_best) {
            out.push((i + 1, cost.clone()));
        }
    }
    out
}
