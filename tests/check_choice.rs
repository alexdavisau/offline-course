//! The multiple-choice check (`type = "choice"`): format, checker and validation.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use trainer::check::choice::{letter, parse_picks};
use trainer::check::{run_check, CheckContext, CheckOutcome, CheckSpec, ChoiceWhy};
use trainer::validate::validate_module;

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

const HINT: &str = "two of them watch, they don't stop";

/// Q1: a–c, `b` correct with a `why`. Q2: a–e, `b` and `d` correct, hinted.
fn two(q2_optional: bool) -> CheckSpec {
    spec(&format!(
        r#"
type = "choice"

[[items]]
label = "Item 1"
question = "Which property was lost?"

[[items.options]]
text = "Confidentiality"

[[items.options]]
text = "Integrity"
correct = true
why = "The data was altered."

[[items.options]]
text = "Availability"

[[items]]
label = "Item 2"
question = "Which **two** are detective controls?"
hint = "{HINT}"
optional = {q2_optional}

[[items.options]]
text = "Firewall"

[[items.options]]
text = "Log review"
correct = true

[[items.options]]
text = "Lock"

[[items.options]]
text = "Motion sensor alarm"
correct = true

[[items.options]]
text = "Encryption"
"#
    ))
}

fn check(s: &CheckSpec, picks: &[&str]) -> CheckOutcome {
    let d = tempfile::tempdir().unwrap();
    let given: Vec<String> = picks.iter().map(|p| p.to_string()).collect();
    run_check(s, &ctx(d.path(), Some(&given)))
}

/// Every failure message an outcome carries, top level and per goal.
fn all_failures(o: &CheckOutcome) -> Vec<String> {
    let mut out = o.failures.clone();
    for c in o.criteria.iter().flatten() {
        out.extend(c.failures.iter().cloned());
    }
    out
}

#[test]
fn parses_items_and_derives_choose_and_key() {
    let CheckSpec::Choice { items } = two(false) else {
        panic!("not a choice check");
    };
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].choose(), 1);
    assert_eq!(items[0].key(), "b");
    assert_eq!(items[1].choose(), 2);
    assert_eq!(items[1].key(), "b,d");
    assert_eq!(items[1].hint.as_deref(), Some(HINT));
    assert!(!items[0].optional);
    assert!(!items[0].options[0].correct);
    assert_eq!(
        items[0].options[1].why.as_deref(),
        Some("The data was altered.")
    );
}

#[test]
fn unknown_keys_are_rejected() {
    let e = toml::from_str::<CheckSpec>(
        "type='choice'\n[[items]]\nlabel='a'\nquestion='q'\nanswer='b'",
    )
    .unwrap_err();
    assert!(e.message().contains("unknown field `answer`"), "{e}");
    let e = toml::from_str::<CheckSpec>(
        "type='choice'\n[[items]]\nlabel='a'\nquestion='q'\n[[items.options]]\ntext='x'\nright=true",
    )
    .unwrap_err();
    assert!(e.message().contains("unknown field `right`"), "{e}");
}

#[test]
fn letters_start_at_a() {
    assert_eq!(letter(0), 'a');
    assert_eq!(letter(7), 'h');
}

#[test]
fn parse_picks_is_strict() {
    assert_eq!(parse_picks("", 4), Ok(BTreeSet::new()));
    assert_eq!(parse_picks("  ", 4), Ok(BTreeSet::new()));
    assert_eq!(parse_picks(" d , b ", 4), Ok(BTreeSet::from([1, 3])));
    for bad in ["B", "b,b", "e", "b,", "bd", "b;d", "It's c"] {
        assert_eq!(parse_picks(bad, 4), Err(()), "{bad}");
    }
}

#[test]
fn exact_set_passes_in_any_order() {
    for picks in [["b", "d,b"], ["b", " b , d "]] {
        let o = check(&two(false), &picks);
        assert!(o.passed, "{picks:?}: {:?}", o.failures);
        let c = o.criteria.as_ref().unwrap();
        assert!(c[0].passed && c[1].passed, "{picks:?}");
    }
}

#[test]
fn subset_superset_and_wrong_fail_with_the_hint() {
    for q2 in ["b", "b,d,e", "a,c"] {
        let o = check(&two(false), &["b", q2]);
        assert!(!o.passed, "{q2}");
        let c = &o.criteria.as_ref().unwrap()[1];
        assert!(!c.passed, "{q2}");
        assert_eq!(c.failures[0], format!("that isn't right — {HINT}"), "{q2}");
        assert_eq!(
            o.failures,
            vec![format!("Item 2: that isn't right — {HINT}")]
        );
    }
}

#[test]
fn wrong_without_a_hint_says_only_that() {
    let o = check(&two(false), &["a", "b,d"]);
    let c = &o.criteria.as_ref().unwrap()[0];
    assert_eq!(c.failures, vec!["that isn't right"]);
    assert_eq!(c.unhinted, None);
}

#[test]
fn empty_required_says_pick_first() {
    let o = check(&two(false), &["", "b,d"]);
    assert!(!o.passed);
    assert_eq!(
        o.criteria.as_ref().unwrap()[0].failures,
        vec!["pick an answer first"]
    );
    // A missing entry reads as empty too.
    let o = check(&two(false), &[]);
    assert_eq!(
        o.criteria.as_ref().unwrap()[0].failures,
        vec!["pick an answer first"]
    );
}

#[test]
fn empty_optional_is_open_without_message() {
    let o = check(&two(true), &["b", ""]);
    assert!(o.passed, "{:?}", o.failures);
    let c = &o.criteria.as_ref().unwrap()[1];
    assert!(!c.passed);
    assert!(c.failures.is_empty());
}

#[test]
fn bad_picks_are_not_options() {
    for bad in ["B", "b,b", "z", "f", "It's c", "b;d"] {
        let o = check(&two(false), &["b", bad]);
        assert_eq!(
            o.criteria.as_ref().unwrap()[1].failures,
            vec!["that isn't one of the options"],
            "{bad}"
        );
    }
}

#[test]
fn why_only_on_passed_questions() {
    let o = check(&two(false), &["b", "a"]);
    let c = o.criteria.as_ref().unwrap();
    assert_eq!(
        c[0].why,
        Some(vec![ChoiceWhy {
            letter: 'b',
            why: "The data was altered.".to_string()
        }])
    );
    assert_eq!(c[1].why, None);
    // A passed question with no `why` at all carries none.
    let o = check(&two(false), &["b", "b,d"]);
    assert_eq!(o.criteria.as_ref().unwrap()[1].why, None);
}

#[test]
fn why_serialises_only_when_present() {
    let o = check(&two(false), &["b", "a"]);
    let v = serde_json::to_value(&o).unwrap();
    assert_eq!(v["criteria"][0]["why"][0]["letter"], "b");
    assert_eq!(v["criteria"][0]["why"][0]["why"], "The data was altered.");
    assert!(v["criteria"][1].get("why").is_none());
}

#[test]
fn failure_never_names_a_letter() {
    let cases: [&[&str]; 8] = [
        &["b", "b"],
        &["b", "b,d,e"],
        &["b", "a,c"],
        &["", "b,d"],
        &["b", "B"],
        &["b", "z"],
        &["a", "d"],
        &["c", "b,d"],
    ];
    for picks in cases {
        // The author's hint is theirs to word: only the framework's text counts.
        let o = check(&two(false), picks).without_check_hints();
        for f in all_failures(&o) {
            // The label "Item N" carries the only digit allowed.
            let msg = f
                .strip_prefix("Item 1: ")
                .or(f.strip_prefix("Item 2: "))
                .unwrap_or(&f);
            for bad in [" b", " d", "b,", "d,", "\"b", "\"d"] {
                assert!(!msg.contains(bad), "{picks:?}: {f}");
            }
            assert!(!msg.chars().any(|c| c.is_ascii_digit()), "{picks:?}: {f}");
        }
    }
}

#[test]
fn unhinted_drops_the_hint() {
    let o = check(&two(false), &["b", "a,c"]);
    let c = &o.criteria.as_ref().unwrap()[1];
    assert_eq!(c.unhinted, Some(vec!["that isn't right".to_string()]));
    assert_eq!(
        o.unhinted,
        Some(vec!["Item 2: that isn't right".to_string()])
    );
    let plain = o.without_check_hints();
    assert_eq!(plain.failures, vec!["Item 2: that isn't right"]);
}

#[test]
fn without_answers_in_the_context_the_working_copy_file_is_read() {
    let d = tempfile::tempdir().unwrap();
    fs::write(
        d.path().join("answers.toml"),
        "answers = [\"b\", \"b,d\"]\n",
    )
    .unwrap();
    assert!(run_check(&two(false), &ctx(d.path(), None)).passed);
    fs::write(d.path().join("answers.toml"), "answers = 3\n").unwrap();
    let o = run_check(&two(false), &ctx(d.path(), None));
    assert!(!o.passed);
    assert!(
        o.failures[0].starts_with("answers.toml"),
        "{:?}",
        o.failures
    );
}

#[test]
fn choice_is_answers_only_and_stores_answers() {
    let s = two(true);
    assert!(!s.runs_code());
    assert!(s.stores_answers());
    assert_eq!(
        s.answer_labels(),
        Some(vec![("Item 1", false), ("Item 2", true)])
    );
    assert_eq!(
        s.choice_key(),
        Some(vec!["b".to_string(), "b,d".to_string()])
    );
    let a = spec("type='answers'\n[[items]]\nlabel='a'\nexpected='x'");
    assert!(a.stores_answers());
    assert_eq!(a.answer_labels(), Some(vec![("a", false)]));
    assert_eq!(a.choice_key(), None);
    let one = spec("type='answer'\nexpected='x'");
    assert!(!one.stores_answers());
    assert_eq!(one.answer_labels(), None);
    assert_eq!(one.choice_key(), None);
}

#[test]
fn tally_counts_choice_goals_even_when_the_file_is_unreadable() {
    let s = two(true);
    let t = CheckOutcome::from_failures(vec!["answers.toml: broken".into()]).tally_for(&s);
    assert_eq!((t.right, t.of, t.optional_met), (0, 1, 0));
}

// ---- validation ----

fn slashed(d: impl std::fmt::Display) -> String {
    d.to_string().replace('\\', "/")
}

/// The problems `validate` reports for each lesson folder of a module, with
/// the solution run's own messages left out (a broken key fails its run).
fn problems_by_lesson(root: &Path) -> Vec<(String, String)> {
    let r = validate_module(root);
    r.diagnostics
        .iter()
        .filter(|d| {
            !d.message.starts_with("solution fails")
                && !d.message.starts_with("no solution in")
                && !d.message.starts_with("starter already passes")
        })
        .map(|d| {
            let file = slashed(d.file.display());
            let lesson = file.split('/').rev().nth(1).unwrap_or_default().to_string();
            (lesson, d.message.clone())
        })
        .collect()
}

#[test]
fn valid_fixture_validates_clean_with_no_solutions_folder() {
    let root = Path::new("tests/fixtures_choice/valid");
    assert!(!root.join("solutions").exists());
    let r = validate_module(root);
    assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);
    assert_eq!(r.lessons_checked, 2);
}

#[test]
fn valid_fixture_solution_run_uses_the_key() {
    let m = trainer::module::load_module(Path::new("tests/fixtures_choice/valid")).unwrap();
    for l in m.lessons() {
        let o = trainer::validate::run_against_solution(&m, l).unwrap();
        assert!(o.passed, "{}: {:?}", l.key, o.failures);
    }
}

#[test]
fn every_choice_problem_is_reported() {
    let want: &[(&str, &str)] = &[
        ("01-no-items", "a choice check needs at least one question"),
        ("02-all-optional", "every question in a choice check is optional"),
        ("03-no-label", "a choice question needs a label"),
        ("04-no-question", "Q4: needs question text"),
        ("05-one-option", "Q5: needs 2 to 8 options"),
        ("06-nine-options", "Q6: needs 2 to 8 options"),
        ("07-none-correct", "Q7: needs at least one correct option"),
        ("08-all-correct", "Q8: can't have every option correct"),
        ("09-twice", "Q9: option \"Integrity\" appears twice"),
        (
            "10-in-criteria",
            "goal \"pick\": a choice check can't sit inside criteria — make it the lesson's own check",
        ),
        (
            "11-stray",
            "solutions/01-bad/11-stray/answers.toml isn't used: a choice lesson's key is in the lesson",
        ),
    ];
    let got = problems_by_lesson(Path::new("tests/fixtures_choice/bad"));
    let mut want: Vec<(String, String)> = want
        .iter()
        .map(|(l, m)| (l.to_string(), m.to_string()))
        .collect();
    let mut got = got;
    got.sort();
    want.sort();
    assert_eq!(got, want);
}

#[test]
fn choice_needs_the_answer_work_area() {
    let r = validate_module(Path::new("tests/fixtures_choice/work-area"));
    let msgs: Vec<&str> = r.diagnostics.iter().map(|d| d.message.as_str()).collect();
    assert_eq!(msgs, vec!["a choice check needs work_area = \"answer\""]);
}
