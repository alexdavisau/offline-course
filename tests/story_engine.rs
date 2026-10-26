//! The pure story engine (Adventure_Design §2.2, §2.3, D4, D5).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use trainer::module::load_module;
use trainer::story::engine::{best_path, detours, replay, ReplayError, MAX_STORY_STATES};
use trainer::story::{Choice, Ending, Scene, Story};

fn fixture() -> Story {
    let m = load_module(Path::new("tests/fixtures_story/basic")).unwrap();
    let s = m.lessons().next().unwrap().story.as_ref().unwrap();
    (**s).clone()
}

fn p(ids: &[&str]) -> Vec<String> {
    ids.iter().map(|s| s.to_string()).collect()
}

#[test]
fn start_alone_is_step_one() {
    let s = replay(&fixture(), &p(&["start"])).unwrap();
    assert_eq!(s.path, p(&["start"]));
    assert!(s.facts.is_empty()); // `start` reveals nothing in the fixture
    assert_eq!(s.visible, vec![0, 1]); // the `needs` choice (2) is hidden
    assert_eq!(s.ending, None);
}

#[test]
fn needs_unhide_after_reveal() {
    let s = replay(&fixture(), &p(&["start", "channel", "start"])).unwrap();
    assert_eq!(s.facts, p(&["owner"]));
    assert_eq!(s.visible, vec![0, 1, 2]);
}

#[test]
fn facts_follow_the_path_only() {
    let story = fixture();
    let long = replay(&story, &p(&["start", "channel", "start", "refresh"])).unwrap();
    assert_eq!(long.facts, p(&["owner", "stale"]));
    // Replaying only the short path forgets what the detour taught.
    let short = replay(&story, &p(&["start", "refresh"])).unwrap();
    assert_eq!(short.facts, p(&["stale"]));
}

#[test]
fn fatal_ending_reports_fatal() {
    let s = replay(&fixture(), &p(&["start", "refresh"])).unwrap();
    assert_eq!(s.ending, Some(Ending::Fatal));
    assert!(s.visible.is_empty());
}

#[test]
fn good_ending_reports_good() {
    let s = replay(&fixture(), &p(&["start", "channel", "lineage", "fix"])).unwrap();
    assert_eq!(s.ending, Some(Ending::Good));
}

#[test]
fn cannot_continue_past_ending() {
    let (e, st) = replay(&fixture(), &p(&["start", "refresh", "start"])).unwrap_err();
    assert_eq!(e, ReplayError::PastEnding { step: 2 });
    assert_eq!(st.path, p(&["start", "refresh"]));
    assert_eq!(st.ending, Some(Ending::Fatal));
}

#[test]
fn not_a_choice_is_refused() {
    let (e, st) = replay(&fixture(), &p(&["start", "lineage"])).unwrap_err();
    assert_eq!(e, ReplayError::NotAChoice { step: 1 });
    assert_eq!(st.path, p(&["start"]));
    assert_eq!(st.visible, vec![0, 1]);
}

#[test]
fn hidden_choice_cannot_be_taken() {
    // start -> fix needs `owner`, which the learner does not know yet.
    let (e, _) = replay(&fixture(), &p(&["start", "fix"])).unwrap_err();
    assert_eq!(e, ReplayError::NotAChoice { step: 1 });
}

#[test]
fn unknown_empty_and_wrong_first_scene() {
    let story = fixture();
    let (e, st) = replay(&story, &p(&["start", "nowhere"])).unwrap_err();
    assert_eq!(e, ReplayError::UnknownScene { step: 1 });
    assert_eq!(st.path, p(&["start"]));
    let (e, st) = replay(&story, &[]).unwrap_err();
    assert_eq!(e, ReplayError::Empty);
    assert!(st.path.is_empty());
    let (e, _) = replay(&story, &p(&["channel"])).unwrap_err();
    assert_eq!(e, ReplayError::NotAChoice { step: 0 });
}

#[test]
fn best_path_is_shortest_and_respects_needs() {
    // start -> fix needs `owner`, so the shortest legal route learns it at
    // channel. Via `start` again is also 4 scenes; `lineage` comes first in
    // channel's choice order, so it wins the tie.
    assert_eq!(
        best_path(&fixture()),
        Some(p(&["start", "channel", "lineage", "fix"]))
    );
}

#[test]
fn detours_list_costs_off_the_best_path() {
    let story = fixture();
    let best = best_path(&story).unwrap();
    // The first start -> channel is the best path's own move; the second,
    // taken at step 3, is a detour. Step numbers are 1-based, counted from
    // the scene the choice was taken at.
    let taken = p(&["start", "channel", "start", "channel", "lineage", "fix"]);
    assert_eq!(
        detours(&story, &taken, &best),
        vec![(3, "Half a day waiting for replies".to_string())]
    );
    assert_eq!(detours(&story, &best, &best), vec![]);
}

#[test]
fn best_path_none_without_a_good_ending_and_at_the_cap() {
    let mut story = fixture();
    story.scenes.remove("fix");
    assert_eq!(best_path(&story), None);

    // A hub with 17 fact-revealing side rooms has 2^17 (scene, facts)
    // states and no good ending, so the search must give up at the cap.
    let scene = |id: &str, reveals: Vec<String>, choices: Vec<Choice>| Scene {
        id: id.into(),
        file: PathBuf::new(),
        text_md: String::new(),
        question: None,
        reveals,
        choices,
        ending: None,
        decisive: None,
        better_md: None,
    };
    let go = |to: &str| Choice {
        text: String::new(),
        to: to.into(),
        needs: vec![],
        cost: None,
        line: 1,
    };
    let mut scenes = BTreeMap::new();
    let rooms: Vec<String> = (0..17).map(|i| format!("r{i}")).collect();
    scenes.insert(
        "start".to_string(),
        scene("start", vec![], rooms.iter().map(|r| go(r)).collect()),
    );
    for r in &rooms {
        scenes.insert(r.clone(), scene(r, vec![r.clone()], vec![go("start")]));
    }
    assert!(2usize.pow(17) > MAX_STORY_STATES);
    let big = Story {
        facts: vec![],
        scenes,
    };
    assert_eq!(best_path(&big), None);
}
