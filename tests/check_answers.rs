//! The multi-answer check (`type = "answers"`) and optional (stretch) goals.

use std::fs;
use std::path::Path;
use trainer::check::{run_check, CheckContext, CheckSpec};

fn ctx<'a>(dir: &'a Path, answers: Option<&'a [String]>) -> CheckContext<'a> {
    CheckContext {
        module_dir: dir,
        lesson_dir: dir,
        work_dir: dir,
        answer: None,
        answers,
        nvim_lesson: false,
        exec: trainer::check::exec::default_exec(),
    }
}

fn spec(toml_text: &str) -> CheckSpec {
    toml::from_str(toml_text).unwrap()
}

fn owned(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

const FOUR: &str = r#"
type = "answers"

[[items]]
label = "Total bill"
match = "number"
expected = "84.5"
hint = "Add the three meals."

[[items]]
label = "Owner"
match = "case_insensitive"
expected = "Priya"

[[items]]
label = "Table code"
match = "regex"
expected = "T-?\\d{2}"

[[items]]
label = "Bonus: the tip word"
expected = "gratuity"
optional = true
"#;

#[test]
fn parses_items_with_label_mode_hint_and_optional() {
    let CheckSpec::Answers { items } = spec(FOUR) else {
        panic!("not an answers check");
    };
    assert_eq!(items.len(), 4);
    assert_eq!(items[0].label, "Total bill");
    assert_eq!(items[0].hint.as_deref(), Some("Add the three meals."));
    assert!(!items[0].optional);
    assert!(items[3].optional);
}

#[test]
fn mode_is_accepted_as_a_spelling_of_match() {
    let s = spec("type='answers'\n[[items]]\nlabel='a'\nmode='number'\nexpected='2'");
    let d = tempfile::tempdir().unwrap();
    assert!(run_check(&s, &ctx(d.path(), Some(&owned(&["2.0"])))).passed);
}

#[test]
fn unknown_item_key_is_rejected() {
    let e = toml::from_str::<CheckSpec>("type='answers'\n[[items]]\nlabl='a'\nexpected='x'")
        .unwrap_err();
    assert!(e.message().contains("unknown field `labl`"), "{e}");
}

#[test]
fn every_mode_passes_and_fails_per_item() {
    let d = tempfile::tempdir().unwrap();
    let s = spec(FOUR);
    let out = run_check(
        &s,
        &ctx(d.path(), Some(&owned(&["84.50", "PRIYA", "T07", ""]))),
    );
    assert!(out.passed, "{:?}", out.failures);
    let goals = out.criteria.as_ref().unwrap();
    assert_eq!(goals.len(), 4);
    assert_eq!(
        goals.iter().map(|g| g.passed).collect::<Vec<_>>(),
        vec![true, true, true, false]
    );

    // Each mode's typical mistake fails only its own goal.
    let out = run_check(
        &s,
        &ctx(d.path(), Some(&owned(&["84", "Pria", "T7", "tip"]))),
    );
    assert!(!out.passed);
    let goals = out.criteria.unwrap();
    assert_eq!(
        goals.iter().map(|g| g.passed).collect::<Vec<_>>(),
        vec![false, false, false, false]
    );
    assert_eq!(goals[0].name, "Total bill");
    assert_eq!(
        goals[0].failures,
        vec![r#"you answered "84", which isn't right — Add the three meals."#]
    );
    assert_eq!(
        goals[1].failures,
        vec![r#"you answered "Pria", which isn't right"#]
    );
}

#[test]
fn exact_mode_is_the_default_and_trims() {
    let d = tempfile::tempdir().unwrap();
    let s = spec("type='answers'\n[[items]]\nlabel='a'\nexpected='Hello'");
    assert!(run_check(&s, &ctx(d.path(), Some(&owned(&[" Hello \n"])))).passed);
    assert!(!run_check(&s, &ctx(d.path(), Some(&owned(&["hello"])))).passed);
}

#[test]
fn empty_and_missing_answers_fail_with_type_an_answer() {
    let d = tempfile::tempdir().unwrap();
    let s = spec(FOUR);
    let out = run_check(&s, &ctx(d.path(), Some(&[])));
    assert!(!out.passed);
    let goals = out.criteria.unwrap();
    assert_eq!(goals[0].failures, vec!["type an answer first"]);
    // An unanswered stretch goal is open, not wrong: no message under it.
    assert!(!goals[3].passed);
    assert!(goals[3].failures.is_empty(), "{:?}", goals[3].failures);
    assert!(goals[3].optional);
}

#[test]
fn optional_answer_never_blocks_a_pass_and_is_kept_out_of_failures() {
    let d = tempfile::tempdir().unwrap();
    let s = spec(FOUR);
    let out = run_check(
        &s,
        &ctx(d.path(), Some(&owned(&["84.5", "priya", "T-12", "tip"]))),
    );
    assert!(out.passed);
    assert!(out.failures.is_empty(), "{:?}", out.failures);
    let goals = out.criteria.unwrap();
    assert!(!goals[3].passed);
    assert_eq!(
        goals[3].failures,
        vec![r#"you answered "tip", which isn't right"#]
    );
    let out = run_check(
        &s,
        &ctx(
            d.path(),
            Some(&owned(&["84.5", "priya", "T-12", "gratuity"])),
        ),
    );
    assert!(out.criteria.unwrap()[3].passed);
}

#[test]
fn top_level_failures_name_the_label() {
    let d = tempfile::tempdir().unwrap();
    let out = run_check(
        &spec(FOUR),
        &ctx(d.path(), Some(&owned(&["1", "Priya", "T12"]))),
    );
    assert_eq!(
        out.failures,
        vec![r#"Total bill: you answered "1", which isn't right — Add the three meals."#]
    );
}

#[test]
fn without_answers_in_the_context_the_working_copy_file_is_read() {
    let d = tempfile::tempdir().unwrap();
    let s = spec(FOUR);
    // No file yet: nothing answered.
    assert!(!run_check(&s, &ctx(d.path(), None)).passed);
    fs::write(
        d.path().join("answers.toml"),
        "answers = [\"84.5\", \"Priya\", \"T12\"]\n",
    )
    .unwrap();
    assert!(run_check(&s, &ctx(d.path(), None)).passed);
    fs::write(d.path().join("answers.toml"), "answers = 3\n").unwrap();
    let out = run_check(&s, &ctx(d.path(), None));
    assert!(!out.passed);
    assert!(
        out.failures[0].starts_with("answers.toml"),
        "{:?}",
        out.failures
    );
}

#[test]
fn answers_file_round_trips_awkward_text() {
    let v = owned(&["a \"quoted\" \\ line", "über ✓", "", "line\nbreak"]);
    let text = trainer::check::answer::answers_file(&v);
    assert_eq!(
        trainer::check::answer::parse_answers_file(&text).unwrap(),
        v
    );
}

#[test]
fn problems_flag_bad_answers_checks() {
    let p = |t: &str| spec(t).problems();
    assert_eq!(
        p("type='answers'\nitems=[]"),
        vec!["an answers check needs at least one [[check.items]] box"]
    );
    assert_eq!(
        p("type='answers'\n[[items]]\nlabel='a'\nexpected='x'\noptional=true"),
        vec!["every answer box is optional — at least one must be required, or nothing can be checked"]
    );
    assert_eq!(
        p("type='answers'\n[[items]]\nlabel=' '\nexpected='x'"),
        vec!["answer box 1 has an empty `label` — learners need to know what to type"]
    );
    assert_eq!(
        p("type='answers'\n[[items]]\nlabel='a'\nexpected='('\nmatch='regex'"),
        vec!["answer box \"a\": `expected` is not a valid pattern: error: unclosed group"]
    );
    assert!(p(FOUR).is_empty());
}

// ---------- optional criteria goals ----------

const CRITERIA: &str = r#"
type = "criteria"

[[items]]
name = "notes written"
[items.check]
type = "file_contains"
file = "notes.txt"
needles = ["done"]

[[items]]
name = "a joke added"
optional = true
[items.check]
type = "file_contains"
file = "notes.txt"
needles = ["joke"]
"#;

#[test]
fn optional_criterion_never_blocks_a_pass() {
    let d = tempfile::tempdir().unwrap();
    fs::write(d.path().join("notes.txt"), "done\n").unwrap();
    let out = run_check(&spec(CRITERIA), &ctx(d.path(), None));
    assert!(out.passed, "{:?}", out.failures);
    assert!(out.failures.is_empty());
    let goals = out.criteria.unwrap();
    assert!(!goals[0].optional);
    assert!(goals[1].optional);
    assert!(!goals[1].passed);
    assert!(!goals[1].failures.is_empty(), "the stretch goal says why");

    fs::write(d.path().join("notes.txt"), "joke\n").unwrap();
    let out = run_check(&spec(CRITERIA), &ctx(d.path(), None));
    assert!(
        !out.passed,
        "a stretch goal can't stand in for a required one"
    );
    assert_eq!(out.failures.len(), 1, "{:?}", out.failures);
    assert!(out.failures[0].starts_with("notes written: "));
}

#[test]
fn criteria_with_only_optional_goals_is_a_problem() {
    let s = spec(
        "type='criteria'\n[[items]]\nname='n'\noptional=true\n[items.check]\ntype='file_equals'\nfile='a'\nexpected='b'",
    );
    assert_eq!(
        s.problems(),
        vec!["every criteria goal is optional — at least one must be required, or nothing can be checked"]
    );
}

#[test]
fn answers_inside_criteria_is_a_problem() {
    let s = spec(
        "type='criteria'\n[[items]]\nname='n'\n[items.check]\ntype='answers'\n[[items.check.items]]\nlabel='a'\nexpected='b'",
    );
    assert_eq!(
        s.problems(),
        vec!["goal \"n\": an answers check can't sit inside criteria — make it the lesson's own check"]
    );
}

#[test]
fn optional_serialises_on_every_goal() {
    let d = tempfile::tempdir().unwrap();
    fs::write(d.path().join("notes.txt"), "done\n").unwrap();
    let out = run_check(&spec(CRITERIA), &ctx(d.path(), None));
    let v = serde_json::to_value(&out).unwrap();
    assert_eq!(v["criteria"][0]["optional"], false);
    assert_eq!(v["criteria"][1]["optional"], true);
}
