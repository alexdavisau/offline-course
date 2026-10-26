//! Phase 6 Task 7: Insights for adventures (Adventure_Design §3.5). Fatal
//! endings never count toward Stuck; a `story` lesson's detail gains
//! Endings, Common wrong turns and Abandoned, and its funnel row an
//! Abandoned count. From the pure `trainer::insights` core over the demo
//! fixture plus `tests/fixtures_story/basic`.

#[path = "support/zips.rs"]
mod zips;

#[path = "support/insights.rs"]
mod insights;

use std::path::Path;

use insights::*;
use serde_json::{json, Value};
use trainer::insights::views::{funnel_view, lesson_view, FunnelView, LessonView};
use trainer::insights::{Facts, Filter, PersonLesson, ABANDONED_AFTER_DAYS};
use trainer::progress::EventKind;

const ADV: &str = "adventure_basic";
const KEY: &str = "01-orders";
const STORY: &str = "adventure_basic/01-orders";

/// The fixture with the adventure course loaded beside demo.
fn fx() -> Fx {
    let mut fx = Fx::new();
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures_story/basic");
    fx.courses.push((ADV.to_string(), zips::read_tree(&dir)));
    fx
}

/// The fixture's fatal endings and the scene whose choice sealed each.
fn decisive(ending: &str) -> &'static str {
    match ending {
        "waited" => "channel",
        "refresh" => "start",
        "deleted" => "lineage",
        _ => panic!("not a fatal ending: {ending}"),
    }
}

/// A fatal ending, as the story route records it.
fn fatal(fx: &mut Fx, who: &str, ending: &str, ago_secs: i64) {
    fatal_at(fx, who, ending, decisive(ending), ago_secs);
}

/// A fatal ending recorded with `decisive` as its sealing scene (as an
/// earlier revision of the story may have had it).
fn fatal_at(fx: &mut Fx, who: &str, ending: &str, decisive: &str, ago_secs: i64) {
    fx.event(
        who,
        STORY,
        EventKind::Attempt,
        json!({
            "passed": false, "blank": false, "fault": false, "revision": 1, "failures": [],
            "story": {"ending": ending, "kind": "fatal", "decisive": decisive, "steps": 3},
        }),
        ago_secs,
    );
}

/// A final answer at the good ending, as the check route records it; a
/// right one writes its `passed` beside it.
fn final_answer(fx: &mut Fx, who: &str, right: bool, ago_secs: i64) {
    fx.event(
        who,
        STORY,
        EventKind::Attempt,
        json!({
            "passed": right, "right": u32::from(right), "of": 1, "optional_met": 0,
            "blank": false, "fault": false, "revision": 1,
            "failures": if right { json!([]) } else { json!(["wrong"]) },
            "story": {"ending": "fix", "kind": "good", "steps": 4, "best_steps": 4},
        }),
        ago_secs,
    );
    if right {
        fx.pass_only(who, STORY, 1, ago_secs);
    }
}

fn on<'a>(f: &'a Facts, name: &str) -> &'a PersonLesson {
    f.people
        .iter()
        .find(|p| p.username == name)
        .and_then(|p| p.courses.get(ADV))
        .and_then(|c| c.lessons.get(KEY))
        .unwrap_or_else(|| panic!("no {name} on the story"))
}

fn detail(f: &Facts) -> LessonView {
    lesson_view(f, ADV, KEY, &Filter::default()).expect("the story lesson")
}

fn story(f: &Facts) -> Value {
    let v = serde_json::to_value(detail(f)).unwrap();
    v["story"].clone()
}

fn funnel(f: &Facts, course: &str) -> FunnelView {
    funnel_view(f, course, &Filter::default()).expect("a loaded course")
}

#[test]
fn fatal_endings_are_not_stuck() {
    let mut fx = fx();
    fx.learner("ana");
    for (ending, ago) in [("waited", 3), ("refresh", 2), ("deleted", 1)] {
        fatal(&mut fx, "ana", ending, ago * 3600);
    }
    let f = fx.facts();
    let pl = on(&f, "ana");
    assert_eq!(pl.stuck_since, None, "fatal endings are exploration");
    assert_eq!(pl.fatal_endings, 3);
    assert!(pl.attempted, "a fatal ending starts the lesson");
    assert_eq!(funnel(&f, ADV).rows[0].stuck, 0);
}

#[test]
fn wrong_final_answers_still_stick() {
    let mut fx = fx();
    fx.learner("ana");
    fatal(&mut fx, "ana", "waited", 5 * 3600);
    for ago in [3, 2, 1] {
        final_answer(&mut fx, "ana", false, ago * 3600);
    }
    let f = fx.facts();
    let pl = on(&f, "ana");
    assert_eq!(pl.stuck_since, Some(NOW - 3600), "the third wrong answer");
    assert_eq!(pl.fatal_endings, 1);
    assert_eq!(funnel(&f, ADV).rows[0].stuck, 1);
}

#[test]
fn endings_counted_per_person_and_time() {
    let mut fx = fx();
    fx.learner("ana");
    fx.learner("bob");
    fx.learner("cara");
    fatal(&mut fx, "ana", "waited", 50);
    fatal(&mut fx, "ana", "waited", 40);
    fatal(&mut fx, "ana", "refresh", 30);
    // Bob reaches the same ending on two devices: his local app's id is
    // linked to his account, so he is one person.
    fx.link("local-bob", "bob");
    fatal(&mut fx, "local-bob", "waited", 20);
    fatal(&mut fx, "bob", "waited", 10);
    final_answer(&mut fx, "cara", false, 9);
    final_answer(&mut fx, "cara", true, 8);
    // A row read twice (the same event id) counts once.
    let again = fx
        .events
        .iter()
        .find(|e| e.learner_id == user_id("ana") && e.kind == EventKind::Attempt)
        .cloned()
        .unwrap();
    fx.events.push(again);
    let f = fx.facts();

    let s = story(&f);
    let row = |id: &str| {
        s["endings"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["id"] == id)
            .cloned()
            .unwrap_or_else(|| panic!("no {id} row in {s}"))
    };
    assert_eq!(
        row("waited"),
        json!({"id": "waited", "kind": "fatal", "people": 2, "times": 4})
    );
    assert_eq!(
        row("refresh"),
        json!({"id": "refresh", "kind": "fatal", "people": 1, "times": 1})
    );
    assert_eq!(
        row("fix"),
        json!({"id": "fix", "kind": "good", "people": 1, "times": 2})
    );
    assert_eq!(
        row("deleted"),
        json!({"id": "deleted", "kind": "fatal", "people": 0, "times": 0}),
        "an ending nobody reached is still listed"
    );
    let ids: Vec<&str> = s["endings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        ids,
        ["waited", "fix", "refresh", "deleted"],
        "most people first"
    );
    assert_eq!(on(&f, "bob").fatal_endings, 2);
    assert_eq!(on(&f, "ana").endings, ["waited", "waited", "refresh"]);
}

#[test]
fn wrong_turns_ranked() {
    let mut fx = fx();
    fx.learner("ana");
    fx.learner("bob");
    fatal(&mut fx, "ana", "refresh", 60);
    fatal(&mut fx, "ana", "deleted", 50);
    fatal(&mut fx, "bob", "deleted", 40);
    fatal(&mut fx, "ana", "waited", 30);
    fatal(&mut fx, "bob", "waited", 20);
    fatal(&mut fx, "bob", "waited", 10);
    final_answer(&mut fx, "ana", false, 5);
    let f = fx.facts();
    assert_eq!(
        story(&f)["wrong_turns"],
        json!([
            {"decisive": "channel", "ending": "waited", "times": 3},
            {"decisive": "lineage", "ending": "deleted", "times": 2},
            {"decisive": "start", "ending": "refresh", "times": 1},
        ])
    );
}

#[test]
fn abandoned_after_14_idle_days() {
    assert_eq!(ABANDONED_AFTER_DAYS, 14);
    let mut fx = fx();
    fx.learner("ana");
    fx.learner("bob");
    fx.learner("cara");
    fx.learner("eve");
    fatal(&mut fx, "ana", "waited", 13 * DAY);
    fatal(&mut fx, "bob", "waited", 15 * DAY);
    fatal(&mut fx, "eve", "waited", 14 * DAY);
    // Cara only opened it, long ago: started, so she can abandon it.
    fx.open("cara", STORY, 30 * DAY);
    let f = fx.facts();
    assert!(!on(&f, "ana").abandoned, "13 idle days is not abandoned");
    assert!(on(&f, "bob").abandoned, "15 idle days is");
    assert!(!on(&f, "eve").abandoned, "exactly 14 idle days is not, yet");
    assert!(on(&f, "cara").abandoned, "an open starts the lesson");
    assert_eq!(on(&f, "bob").last_activity_at, Some(NOW - 15 * DAY));
    assert_eq!(story(&f)["abandoned"]["people"], 2);

    let v = serde_json::to_value(funnel(&f, ADV)).unwrap();
    assert_eq!(v["rows"][0]["abandoned"], 2, "{v}");
    // Other lessons carry no abandoned figure at all.
    fx.learner("dan");
    fx.attempt("dan", "L1", Fail, 30 * DAY);
    let f = fx.facts();
    let demo = serde_json::to_value(funnel(&f, DEMO)).unwrap();
    for r in demo["rows"].as_array().unwrap() {
        assert!(r.get("abandoned").is_none(), "{r}");
    }
    let l1 =
        serde_json::to_value(lesson_view(&f, DEMO, "L1", &Filter::default()).unwrap()).unwrap();
    assert!(l1.get("story").is_none(), "{l1}");
    assert!(!f.people.iter().any(|p| p
        .courses
        .get(DEMO)
        .is_some_and(|c| c.lessons.values().any(|l| l.abandoned))));
}

#[test]
fn coming_back_clears_abandoned() {
    let mut fx = fx();
    fx.learner("ana");
    fx.learner("bob");
    fx.learner("cara");
    fatal(&mut fx, "ana", "waited", 20 * DAY);
    fx.open("ana", STORY, DAY);
    fatal(&mut fx, "bob", "waited", 20 * DAY);
    fx.hinted("bob", STORY, 2 * DAY);
    // A pass, however long ago, is never abandoned.
    fatal(&mut fx, "cara", "waited", 30 * DAY);
    final_answer(&mut fx, "cara", true, 20 * DAY);
    // Dan finished an earlier revision: a revision bump doesn't make a
    // past finisher an abandoner.
    fx.learner("dan");
    fatal(&mut fx, "dan", "waited", 31 * DAY);
    fx.pass_only("dan", STORY, 0, 30 * DAY);
    let f = fx.facts();
    assert!(!on(&f, "ana").abandoned, "an open brings her back");
    assert!(!on(&f, "bob").abandoned, "any event on it brings him back");
    assert!(!on(&f, "cara").abandoned, "she passed");
    assert_eq!(on(&f, "dan").current_pass_at, None, "not at this revision");
    assert!(!on(&f, "dan").abandoned, "he passed an earlier revision");
    assert_eq!(story(&f)["abandoned"]["people"], 0);
    assert_eq!(story(&f)["abandoned"]["median_fatal_before"], 0.0);
}

#[test]
fn fatal_before_giving_up_distribution() {
    let mut fx = fx();
    for n in ["ana", "bob", "cara", "dan"] {
        fx.learner(n);
    }
    fx.open("ana", STORY, 40 * DAY);
    fatal(&mut fx, "bob", "refresh", 31 * DAY);
    fatal(&mut fx, "bob", "waited", 30 * DAY);
    fatal(&mut fx, "cara", "deleted", 26 * DAY);
    fatal(&mut fx, "cara", "waited", 25 * DAY);
    // Dan is still playing: not an abandoner.
    for ago in [3, 2, 1] {
        fatal(&mut fx, "dan", "refresh", ago * DAY);
    }
    let f = fx.facts();
    let a = &story(&f)["abandoned"];
    assert_eq!(a["people"], 3, "{a}");
    assert_eq!(a["fatal_before"], json!({"0": 1, "2": 2}));
    assert_eq!(a["median_fatal_before"].as_f64(), Some(2.0));
    assert_eq!(
        a["last_ending"],
        json!([{"id": "waited", "people": 2}]),
        "Ana reached no ending"
    );
}

#[test]
fn no_learner_text_in_story_block() {
    let mut fx = fx();
    fx.learner("ana");
    fx.learner("bob");
    fatal(&mut fx, "ana", "waited", 20 * DAY);
    // A synced event can carry anything: none of it may surface.
    fx.event(
        "ana",
        STORY,
        EventKind::Attempt,
        json!({
            "passed": false, "blank": false, "fault": false, "failures": [ZEBRA],
            "answer": ZEBRA,
            "story": {"ending": ZEBRA, "kind": "fatal", "decisive": ZEBRA, "steps": 2, "note": ZEBRA},
        }),
        19 * DAY,
    );
    fx.event(
        "bob",
        STORY,
        EventKind::Attempt,
        json!({
            "passed": false, "blank": false, "fault": false, "failures": [ZEBRA],
            "story": {"ending": "fix", "kind": "good", "steps": 4, "decisive": ZEBRA, "answer": ZEBRA},
        }),
        18 * DAY,
    );
    let f = fx.facts();
    let s = story(&f);
    let text = s.to_string();
    assert!(!text.contains(ZEBRA), "{text}");
    // Only scene ids, the two kinds and counts.
    let scenes = [
        "start", "channel", "lineage", "fix", "refresh", "waited", "deleted",
    ];
    fn walk(v: &Value, scenes: &[&str]) {
        match v {
            Value::Object(m) => m.values().for_each(|x| walk(x, scenes)),
            Value::Array(a) => a.iter().for_each(|x| walk(x, scenes)),
            Value::String(s) => assert!(
                scenes.contains(&s.as_str()) || s == "fatal" || s == "good",
                "unexpected string {s:?}"
            ),
            Value::Number(_) => {}
            other => panic!("unexpected value {other}"),
        }
    }
    walk(&s, &scenes);
    assert_eq!(
        on(&f, "ana").endings,
        ["waited"],
        "an unknown ending is dropped"
    );
}

#[test]
fn fatal_endings_are_not_tries_before_pass() {
    let mut fx = fx();
    fx.learner("ana");
    fx.learner("bob");
    fatal(&mut fx, "ana", "waited", 50);
    fatal(&mut fx, "ana", "refresh", 40);
    final_answer(&mut fx, "ana", true, 30);
    fatal(&mut fx, "bob", "deleted", 50);
    final_answer(&mut fx, "bob", false, 40);
    final_answer(&mut fx, "bob", true, 30);
    let f = fx.facts();
    assert_eq!(on(&f, "ana").attempts_before_pass, Some(1));
    assert_eq!(on(&f, "bob").attempts_before_pass, Some(2));
    let v = detail(&f);
    assert_eq!(
        (v.first_time.n, v.first_time.d),
        (1, 2),
        "Ana passed first time"
    );
    assert_eq!(v.attempts_median, Some(1.5));
}

#[test]
fn wrong_turns_from_the_event() {
    let mut fx = fx();
    fx.learner("ana");
    fx.learner("bob");
    // An earlier revision sealed `waited` at `start`; the story now says
    // `channel`. Old endings stay credited to the scene they named.
    fatal_at(&mut fx, "ana", "waited", "start", 60);
    fatal_at(&mut fx, "bob", "waited", "start", 50);
    fatal(&mut fx, "bob", "waited", 40);
    // A decisive the story doesn't define is never shown.
    fatal_at(&mut fx, "ana", "waited", ZEBRA, 30);
    // A row read twice counts once.
    let again = fx.events.last().cloned().unwrap();
    fx.events.push(again.clone());
    fatal_at(&mut fx, "ana", "refresh", "start", 20);
    let dup = fx.events.last().cloned().unwrap();
    fx.events.push(dup);
    let f = fx.facts();
    assert_eq!(
        story(&f)["wrong_turns"],
        json!([
            {"decisive": "start", "ending": "waited", "times": 2},
            {"decisive": "channel", "ending": "waited", "times": 1},
            {"decisive": "start", "ending": "refresh", "times": 1},
        ])
    );
    assert_eq!(
        on(&f, "ana").fatal_endings,
        3,
        "the ZEBRA ending still counts as reached"
    );
}

#[test]
fn the_story_decides_which_endings_are_fatal() {
    let mut fx = fx();
    fx.learner("ana");
    // A synced event calling the good ending fatal is a wrong final answer.
    for ago in [3, 2, 1] {
        fx.event(
            "ana",
            STORY,
            EventKind::Attempt,
            json!({
                "passed": false, "blank": false, "fault": false, "revision": 1, "failures": ["wrong"],
                "story": {"ending": "fix", "kind": "fatal", "decisive": "lineage", "steps": 4},
            }),
            ago * 3600,
        );
    }
    let f = fx.facts();
    let pl = on(&f, "ana");
    assert_eq!(pl.stuck_since, Some(NOW - 3600));
    assert_eq!(pl.fatal_endings, 0);
    assert_eq!(story(&f)["wrong_turns"], json!([]));
}
