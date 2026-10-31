//! The `story` work area and its loader (Adventure_Design §3.1, §3.2, D11).

use serde_json::json;
use std::fs;
use std::path::Path;
use trainer::diag::Diagnostic;
use trainer::game::summarise;
use trainer::module::{load_module, Module};
use trainer::progress::{Event, EventKind};
use trainer::story::{load_story, Ending};
use trainer::validate::{static_problems, validate_module};

const FIXTURE: &str = "tests/fixtures_story/basic";
const LESSON: &str = "01-case/01-orders";

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let dest = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_dir(&e.path(), &dest);
        } else {
            fs::copy(e.path(), dest).unwrap();
        }
    }
}

/// A scratch copy of the fixture module to break on purpose.
fn scratch() -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    copy_dir(Path::new(FIXTURE), t.path());
    t
}

fn lesson_md(root: &Path) -> std::path::PathBuf {
    root.join(LESSON).join("lesson.md")
}

fn load_err(root: &Path) -> Vec<Diagnostic> {
    load_module(root).expect_err("the module should not load")
}

fn basic() -> Module {
    load_module(Path::new(FIXTURE)).unwrap()
}

#[test]
fn basic_story_loads() {
    let m = basic();
    let story = m.lessons().next().unwrap().story.as_ref().unwrap();
    assert_eq!(story.facts.len(), 4);
    assert_eq!(story.scenes.len(), 7);
    let start = &story.scenes["start"];
    assert_eq!(start.choices.len(), 3);
    assert_eq!(
        start
            .choices
            .iter()
            .filter(|c| c.needs == ["owner"])
            .count(),
        1
    );
    assert_eq!(
        start.choices[0].cost.as_deref(),
        Some("Half a day waiting for replies")
    );
    assert!(start.choices.iter().all(|c| c.line > 1));
    assert_eq!(story.scenes["channel"].reveals, ["owner"]);
    let fatal = story
        .scenes
        .values()
        .find(|s| s.ending == Some(Ending::Fatal) && s.decisive.as_deref() == Some("start"))
        .expect("a fatal ending sealed at start");
    assert!(fatal.better_md.as_deref().unwrap().contains("Ask who owns"));
    assert_eq!(story.scenes["fix"].ending, Some(Ending::Good));
    // The fixture is a sound module apart from the Task 3 story-map checks.
    assert_eq!(static_problems(&m), vec![]);
}

#[test]
fn story_lesson_needs_brief_final_question_and_hint() {
    let t = scratch();
    let p = lesson_md(t.path());
    let text = fs::read_to_string(&p).unwrap();
    fs::write(&p, text.replace("## Final question", "## Last question")).unwrap();
    let d = load_err(t.path());
    assert_eq!(d.len(), 1, "{d:?}");
    assert_eq!(d[0].message, "missing `## Final question` heading");
    assert_eq!(d[0].file, p);
}

#[test]
fn story_lesson_check_must_be_answer() {
    let t = scratch();
    let p = lesson_md(t.path());
    let text = fs::read_to_string(&p).unwrap();
    let start = text.find("[check]").unwrap();
    let end = text.rfind("+++").unwrap();
    let broken = format!(
        "{}[check]\ntype = \"file_contains\"\nfile = \"a.txt\"\nneedles = [\"x\"]\n{}",
        &text[..start],
        &text[end..]
    );
    fs::write(&p, broken).unwrap();
    let d = load_err(t.path());
    assert_eq!(d.len(), 1, "{d:?}");
    assert_eq!(
        d[0].message,
        "a story lesson's final question needs an answer check"
    );
}

#[test]
fn unknown_scene_key_is_a_named_problem() {
    let t = scratch();
    let p = t.path().join(LESSON).join("scenes/start.md");
    let text = fs::read_to_string(&p).unwrap();
    fs::write(&p, text.replacen("question =", "foo = 1\nquestion =", 1)).unwrap();
    let d = load_story(&t.path().join(LESSON)).unwrap_err();
    assert_eq!(d.len(), 1, "{d:?}");
    assert_eq!(d[0].line, Some(3));
    assert!(d[0]
        .to_string()
        .replace('\\', "/")
        .ends_with("scenes/start.md:3: unknown key \"foo\""));
    // The module reports the same problem.
    assert_eq!(load_err(t.path()), d);
}

#[test]
fn scene_id_must_match_file_name() {
    let t = scratch();
    let p = t.path().join(LESSON).join("scenes/start.md");
    let text = fs::read_to_string(&p).unwrap();
    fs::write(&p, text.replace("id = \"start\"", "id = \"begin\"")).unwrap();
    let d = load_story(&t.path().join(LESSON)).unwrap_err();
    assert_eq!(d.len(), 1, "{d:?}");
    assert_eq!(d[0].line, Some(2));
    assert!(d[0].message.contains("must match the file name \"start\""));
}

#[test]
fn bad_facts_and_missing_scenes_are_named() {
    let t = scratch();
    let lesson = t.path().join(LESSON);
    fs::write(
        lesson.join("facts.toml"),
        "[[facts]]\nid = \"a\"\ntxt = \"x\"\n",
    )
    .unwrap();
    fs::remove_dir_all(lesson.join("scenes")).unwrap();
    let d = load_story(&lesson).unwrap_err();
    assert_eq!(d.len(), 2, "{d:?}");
    assert!(d[0].file.ends_with("facts.toml") && d[0].line == Some(3));
    assert!(d[1].message.starts_with("cannot read scenes folder"));
}

#[test]
fn story_chapter_needs_no_project() {
    let m = basic();
    assert!(m.lessons().all(|l| !l.project));
    let report = validate_module(Path::new(FIXTURE));
    assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
}

#[test]
fn story_pass_earns_150_xp() {
    let m = vec![basic()];
    let id = "adventure_basic/01-orders";
    let pass = Event {
        event_id: "e1".into(),
        learner_id: "l".into(),
        device_id: "d".into(),
        module_id: "adventure_basic".into(),
        module_version: "0.1.0".into(),
        lesson_id: id.into(),
        kind: EventKind::Passed,
        detail: json!({"revision": 1}),
        at: 1_792_243_800,
    };
    assert_eq!(summarise(&[pass], &m, 0, 1_792_243_800).xp, 150);
}

#[test]
fn unknown_work_area_is_a_named_problem() {
    let t = scratch();
    // A second, sound lesson beside the broken one must raise nothing.
    copy_dir(&t.path().join(LESSON), &t.path().join("01-case/02-other"));
    let p = lesson_md(t.path());
    let text = fs::read_to_string(&p).unwrap();
    fs::write(
        &p,
        text.replace("work_area = \"story\"", "work_area = \"spaceship\""),
    )
    .unwrap();
    let d = load_err(t.path());
    assert_eq!(d.len(), 1, "{d:?}");
    assert!(d[0].message.contains("spaceship"), "{d:?}");
    assert!(d[0].line.is_some());
    assert!(d[0].file.ends_with("01-orders/lesson.md"));
}
