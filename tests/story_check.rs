//! The story-map validator checks (Adventure_Design §3.6).
//!
//! Each broken fixture in `tests/fixtures_story/broken/<rule>/` holds only
//! the files of the lesson folder that differ from `basic`: its `scenes/`,
//! and sometimes `facts.toml`, `lesson.md` or a starter. The test lays it
//! over a copy of `basic`, replacing that fixture's scenes.

use std::fs;
use std::path::Path;
use trainer::diag::Diagnostic;
use trainer::module::load_module;
use trainer::validate::static_problems;

const BASIC: &str = "tests/fixtures_story/basic";
const BROKEN: &str = "tests/fixtures_story/broken";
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

fn problems_of(root: &Path) -> Vec<Diagnostic> {
    let m = load_module(root).unwrap_or_else(|d| panic!("the module should load: {d:?}"));
    static_problems(&m)
}

/// `basic` with the fixture's files laid over its lesson folder.
fn broken(rule: &str) -> Vec<Diagnostic> {
    let t = tempfile::tempdir().unwrap();
    copy_dir(Path::new(BASIC), t.path());
    let lesson = t.path().join(LESSON);
    fs::remove_dir_all(lesson.join("scenes")).unwrap();
    copy_dir(&Path::new(BROKEN).join(rule), &lesson);
    problems_of(t.path())
}

/// Exactly one diagnostic, shown as `file:line: message`, ending `want`.
fn expect(rule: &str, want: &str) {
    let d = broken(rule);
    assert_eq!(d.len(), 1, "{rule}: {d:?}");
    // `/` between folders on every OS, as `want` is written.
    let shown = d[0].to_string().replace('\\', "/");
    assert!(
        shown.ends_with(want),
        "{rule}: got `{shown}`, want `{want}`"
    );
}

#[test]
fn basic_fixture_is_clean() {
    assert_eq!(problems_of(Path::new(BASIC)), vec![]);
}

#[test]
fn missing_target() {
    expect(
        "missing_target",
        "scenes/a.md:5: choice leads to \"nowhere\", which has no scene",
    );
}

#[test]
fn unknown_fact() {
    expect(
        "unknown_fact",
        "scenes/a.md:5: needs \"ghost\", which facts.toml doesn't define",
    );
}

#[test]
fn no_start() {
    expect("no_start", "lesson.md: a story needs scenes/start.md");
}

#[test]
fn orphan_scene() {
    expect("orphan_scene", "scenes/lost.md: no path reaches this scene");
}

#[test]
fn dead_end() {
    expect(
        "dead_end",
        "scenes/a.md: a learner can arrive here with no visible choice (needs: owner)",
    );
}

#[test]
fn trap_loop() {
    expect(
        "trap_loop",
        "scenes/a.md: from here no ending can be reached",
    );
}

#[test]
fn no_good_ending() {
    expect("no_good_ending", "lesson.md: no good ending can be reached");
}

#[test]
fn fatal_without_decisive() {
    expect(
        "fatal_without_decisive",
        "scenes/f.md: a fatal ending needs decisive and better",
    );
}

#[test]
fn avoidable_decisive() {
    expect(
        "avoidable_decisive",
        "scenes/f.md: decisive scene \"a\" isn't on every path to this ending",
    );
}

#[test]
fn decisive_names_the_ending_itself() {
    expect(
        "decisive_self",
        "scenes/f.md:4: decisive \"f\" is this ending itself, not the choice that sealed it",
    );
}

#[test]
fn decisive_names_an_ending() {
    expect(
        "decisive_ending",
        "scenes/f.md:4: decisive \"fix\" is an ending, not the choice that sealed this one",
    );
}

#[test]
fn decisive_names_no_scene() {
    expect(
        "decisive_missing",
        "scenes/f.md:4: decisive \"nowhere\" names no scene",
    );
}

#[test]
fn decisive_empty_is_missing() {
    expect(
        "decisive_empty",
        "scenes/f.md: a fatal ending needs decisive and better",
    );
}

#[test]
fn fact_never_revealed() {
    expect(
        "fact_never_revealed",
        "scenes/a.md:9: needs \"owner\", but no reachable scene reveals it first",
    );
}

#[test]
fn ending_with_choices() {
    expect(
        "ending_with_choices",
        "scenes/e.md: an ending scene can't have choices",
    );
}

#[test]
fn duplicate_to() {
    expect(
        "duplicate_to",
        "scenes/a.md:9: two choices lead to \"fix\"; give each choice its own scene",
    );
}

/// The loader already refuses `[run]` outside an editor lesson, so a story
/// lesson with one never reaches the story checks; this pins that message.
#[test]
fn story_run() {
    let t = tempfile::tempdir().unwrap();
    copy_dir(Path::new(BASIC), t.path());
    let lesson = t.path().join(LESSON);
    fs::remove_dir_all(lesson.join("scenes")).unwrap();
    copy_dir(&Path::new(BROKEN).join("story_run"), &lesson);
    let d = load_module(t.path()).expect_err("a story lesson can't have [run]");
    assert_eq!(d.len(), 1, "{d:?}");
    assert!(d[0].to_string().ends_with(
        "lesson.md:4: [run] is only for editor lessons; this lesson's work_area is \"story\""
    ));
}

#[test]
fn story_editable() {
    expect(
        "story_editable",
        "lesson.md:3: a story lesson can't have editable files",
    );
}

/// Seventeen rooms that each add a fact and lead back to `start`: 2^17
/// combinations, past the 100000-state cap. Built here, not checked in.
#[test]
fn too_many_states() {
    let t = tempfile::tempdir().unwrap();
    copy_dir(Path::new(BASIC), t.path());
    let lesson = t.path().join(LESSON);
    fs::remove_dir_all(lesson.join("scenes")).unwrap();
    fs::create_dir(lesson.join("scenes")).unwrap();
    let mut facts = String::new();
    let mut start = String::from("+++\nid = \"start\"\nquestion = \"Where?\"\n");
    for i in 0..17 {
        facts += &format!("[[facts]]\nid = \"f{i}\"\ntext = \"Fact {i}.\"\n\n");
        start += &format!("\n[[choices]]\ntext = \"Room {i}\"\nto = \"r{i}\"\n");
        fs::write(
            lesson.join(format!("scenes/r{i}.md")),
            format!(
                "+++\nid = \"r{i}\"\nreveals = [\"f{i}\"]\n\n[[choices]]\ntext = \"Back\"\nto = \"start\"\n+++\nA room.\n"
            ),
        )
        .unwrap();
    }
    start += "\n[[choices]]\ntext = \"Leave\"\nto = \"fix\"\n+++\nA hall.\n";
    fs::write(lesson.join("scenes/start.md"), start).unwrap();
    fs::write(
        lesson.join("scenes/fix.md"),
        "+++\nid = \"fix\"\nending = \"good\"\n+++\nDone.\n",
    )
    .unwrap();
    fs::write(lesson.join("facts.toml"), facts).unwrap();
    let d = problems_of(t.path());
    assert_eq!(d.len(), 1, "{d:?}");
    assert!(
        d[0].to_string()
            .ends_with("lesson.md: too many fact combinations to check (over 100000)"),
        "{d:?}"
    );
}
