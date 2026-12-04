//! The Regex course's mistake variants (course plan section 14.4, item 3):
//! each `tests/fixtures_regex_variants/<lesson key>.toml` lists patterns for
//! that lesson's `pattern.txt`, with the verdict each must get and, for a
//! fail, a substring of one of its failure messages. Each is graded through
//! the server's sandbox, where the check really runs, and (with the `local`
//! feature) natively too, which must agree.
//!
//! ```toml
//! [[variant]]
//! pattern = "R..7"            # the whole of the lesson's file: pattern.txt, or rule.txt / rules.txt in sub mode
//! verdict = "fail"            # or "pass": every required goal passes
//! message = 'matches "R117"'  # a fail or a failed stretch goal: some message contains this
//! stretch = "fail"            # optional, projects: the stretch goal's verdict
//! ```
//!
//! A project's messages read `<goal>: <message>`, stretch goals included.
//! The fixtures' own tests run in every build; grading them needs the
//! `sandbox` feature.

use std::collections::BTreeSet;
use std::fs;

use serde::Deserialize;
#[cfg(feature = "sandbox")]
use trainer::check::CheckOutcome;
use trainer::check::CheckSpec;
use trainer::module::{Lesson, Module, WorkArea};

#[cfg(feature = "sandbox")]
#[path = "support/runtime.rs"]
mod support;

#[path = "support/lessons.rs"]
mod lessons;
use lessons::{modules, scripts};
#[cfg(feature = "sandbox")]
use lessons::{par, sandbox_check, starter, with_file};

const DIR: &str = "tests/fixtures_regex_variants";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    variant: Vec<Variant>,
}

#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
struct Variant {
    #[cfg_attr(not(feature = "sandbox"), allow(dead_code))]
    pattern: String,
    verdict: String,
    message: Option<String>,
    stretch: Option<String>,
}

fn regex() -> Module {
    modules()
        .into_iter()
        .find(|m| m.id == "regex")
        .expect("modules/regex loads")
}

/// The lessons graded by `regexcheck.py`: every editor lesson of the course.
fn regex_lessons(m: &Module) -> Vec<&Lesson> {
    m.lessons()
        .filter(|l| {
            scripts(&l.check)
                .iter()
                .any(|s| s.ends_with("_lib/regexcheck.py"))
        })
        .collect()
}

fn variants(key: &str) -> Vec<Variant> {
    let path = format!("{DIR}/{key}.toml");
    let text = fs::read_to_string(&path).unwrap_or_else(|_| panic!("{path} is missing"));
    let f: File = toml::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"));
    f.variant
}

/// Every message, `<goal>: <message>` for a project's goals.
#[cfg(feature = "sandbox")]
fn messages(o: &CheckOutcome) -> Vec<String> {
    match &o.criteria {
        Some(goals) => goals
            .iter()
            .flat_map(|c| c.failures.iter().map(|f| format!("{}: {f}", c.name)))
            .collect(),
        None => o.failures.clone(),
    }
}

/// What's wrong with `o` for `v`, if anything.
#[cfg(feature = "sandbox")]
fn judge(v: &Variant, o: &CheckOutcome) -> Option<String> {
    let msgs = messages(o);
    let want_pass = match v.verdict.as_str() {
        "pass" => true,
        "fail" => false,
        other => return Some(format!("verdict {other:?} isn't pass or fail")),
    };
    if o.passed != want_pass {
        return Some(format!("expected {}, got {msgs:?}", v.verdict));
    }
    if let Some(sub) = &v.message {
        if !msgs.iter().any(|m| m.contains(sub.as_str())) {
            return Some(format!("no message contains {sub:?}: {msgs:?}"));
        }
    }
    if let Some(s) = &v.stretch {
        let goals = o.criteria.as_deref().unwrap_or_default();
        let stretch: Vec<bool> = goals
            .iter()
            .filter(|c| c.optional)
            .map(|c| c.passed)
            .collect();
        // Every stretch goal has the stated verdict (and there is one).
        if stretch.is_empty() || stretch.iter().any(|&p| p != (s == "pass")) {
            return Some(format!("stretch should {s}: {msgs:?}"));
        }
    }
    None
}

/// The fixtures cover each editor lesson, with at least one passing pattern
/// besides the solution and at least one mistake, and name no other lesson.
#[test]
fn every_regex_lesson_has_variants() {
    let m = regex();
    let ls = regex_lessons(&m);
    assert_eq!(
        ls.len(),
        25,
        "the Regex course's editor lessons, one project per chapter included"
    );
    assert!(ls.iter().all(|l| l.work_area == WorkArea::Editor));
    // The variants replace this one file.
    assert!(ls.iter().all(|l| l.editable.len() == 1));
    let keys: BTreeSet<String> = ls.iter().map(|l| l.key.clone()).collect();
    let files: BTreeSet<String> = fs::read_dir(DIR)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .map(|n| {
            n.strip_suffix(".toml")
                .expect("only .toml files")
                .to_string()
        })
        .collect();
    assert_eq!(files, keys, "one variants file per editor lesson");
    for key in &keys {
        let vs = variants(key);
        assert!(
            vs.iter().any(|v| v.verdict == "pass"),
            "{key}: no passing variant"
        );
        assert!(
            vs.iter().filter(|v| v.verdict == "fail").count() >= 3,
            "{key}: fewer than three mistakes"
        );
        assert!(
            vs.iter().all(|v| v.message.is_some()
                == (v.verdict == "fail" || v.stretch.as_deref() == Some("fail"))),
            "{key}: each fail (or failed stretch goal) names a message, and only those do"
        );
    }
}

/// Each sample the lesson doesn't hide is shown in its `lesson.md`, in
/// backticks: the check names hidden samples only when they fail.
#[test]
fn visible_samples_are_in_the_lesson() {
    #[derive(Deserialize)]
    struct Cases {
        #[serde(default)]
        r#match: Vec<Sample>,
        #[serde(default)]
        reject: Vec<Sample>,
    }
    #[derive(Deserialize)]
    struct Sample {
        text: String,
        #[serde(default)]
        hidden: bool,
    }
    let m = regex();
    let mut missing = Vec::new();
    for l in regex_lessons(&m) {
        let body = fs::read_to_string(l.dir.join("lesson.md")).unwrap();
        let cases: Cases =
            toml::from_str(&fs::read_to_string(l.dir.join("cases.toml")).unwrap()).unwrap();
        for s in cases.r#match.iter().chain(&cases.reject) {
            if !s.hidden && !body.contains(&format!("`{}`", s.text)) {
                missing.push(format!("{}: {:?}", l.key, s.text));
            }
        }
    }
    assert!(missing.is_empty(), "not shown: {missing:#?}");
}

/// In a project, every sample names one of the lesson's goals (an item's
/// `args[0]`) and every goal has samples. A missing goal stops the check
/// script, but a mistyped one would only drop the sample from every goal,
/// and the script never sees the goal list, so it is checked here.
#[test]
fn every_project_sample_names_a_goal() {
    #[derive(Deserialize)]
    struct Cases {
        #[serde(default)]
        r#match: Vec<Sample>,
        #[serde(default)]
        reject: Vec<Sample>,
    }
    #[derive(Deserialize)]
    struct Sample {
        text: String,
        goal: Option<String>,
    }
    let m = regex();
    let mut projects = 0;
    let mut problems = Vec::new();
    for l in regex_lessons(&m) {
        let CheckSpec::Criteria { items } = &l.check else {
            continue;
        };
        projects += 1;
        let goals: BTreeSet<&str> = items
            .iter()
            .map(|i| match &i.check {
                CheckSpec::Python { args, .. } if args.len() == 1 => args[0].as_str(),
                _ => panic!(
                    "{}: goal {:?} isn't regexcheck.py with one argument",
                    l.key, i.name
                ),
            })
            .collect();
        let cases: Cases =
            toml::from_str(&fs::read_to_string(l.dir.join("cases.toml")).unwrap()).unwrap();
        let mut named = BTreeSet::new();
        for s in cases.r#match.iter().chain(&cases.reject) {
            match s.goal.as_deref() {
                Some(g) if goals.contains(g) => {
                    named.insert(g);
                }
                Some(g) => problems.push(format!(
                    "{}: {:?} names no goal of the lesson: {g:?}",
                    l.key, s.text
                )),
                None => problems.push(format!("{}: {:?} has no goal", l.key, s.text)),
            }
        }
        for g in goals.difference(&named) {
            problems.push(format!("{}: no sample for the goal {g:?}", l.key));
        }
    }
    assert_eq!(projects, 4, "one project per chapter");
    assert!(problems.is_empty(), "{problems:#?}");
}

#[cfg(feature = "sandbox")]
#[test]
fn regex_variants_in_the_sandbox() {
    let m = regex();
    let mut inputs: Vec<(&Lesson, Variant)> = Vec::new();
    for l in regex_lessons(&m) {
        assert!(matches!(
            &l.check,
            CheckSpec::Python { .. } | CheckSpec::Criteria { .. }
        ));
        for v in variants(&l.key) {
            inputs.push((l, v));
        }
    }
    let results = par(&inputs, |(l, v)| {
        // pattern.txt, or a sub lesson's rule.txt or rules.txt: the one editable file.
        let files = with_file(&starter(l), &l.editable[0], &v.pattern);
        let sandbox = sandbox_check(&m, l, files.clone());
        #[cfg(feature = "local")]
        let native = Some(lessons::native_check(&m, l, &files));
        #[cfg(not(feature = "local"))]
        let native: Option<CheckOutcome> = None;
        (sandbox, native)
    });
    let mut problems = Vec::new();
    for ((l, v), (sandbox, native)) in inputs.iter().zip(&results) {
        if let Some(p) = judge(v, sandbox) {
            problems.push(format!("{} {:?} (sandbox): {p}", l.key, v.pattern));
        }
        if let Some(native) = native {
            if let Some(p) = judge(v, native) {
                problems.push(format!("{} {:?} (native): {p}", l.key, v.pattern));
            }
        }
    }
    assert!(
        problems.is_empty(),
        "{} of {} variants:\n{}",
        problems.len(),
        inputs.len(),
        problems.join("\n")
    );
}
