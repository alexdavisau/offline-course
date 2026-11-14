//! The parity fixture (Phase 17, Task 3): every offline lesson in
//! `modules/*`, checked by the Rust checker against a spread of answers.
//! `web/offline/check.js` must give the same outcome for each case
//! (`tests/js/offline_check.test.mjs`). `UPDATE_PARITY=1` (exactly) rewrites
//! the fixture instead of comparing it.
//!
//! The fixture is grouped by lesson, `[{module, lesson, spec, cases: [{given,
//! outcome}]}]`, so each spec is written once. After the course lessons come
//! patterns that exercise every construct `offline_regex_ok` allows, under
//! the module name `_regex_subset`, and text and number answers beyond the
//! courses' own, under `_text_rules`, and answer-only `criteria` lessons
//! from `tests/fixtures_offline/criteria`, under `_criteria`.

use serde_json::{json, Value};
use std::collections::HashSet;
use std::path::Path;
use std::sync::OnceLock;
use trainer::check::answer::check_answer;
use trainer::check::exec::NoExec;
use trainer::check::{run_check, CheckContext, CheckOutcome, CheckSpec, MatchMode};
use trainer::module::{load_modules, Lesson, Module};
use trainer::offline::{offline_regex_ok, offline_solution, offline_spec, phone_tier, PhoneTier};

const FIXTURE: &str = "tests/js/fixtures/offline_parity.json";

/// The answers a learner gives: one string, or one per box or question.
#[derive(Clone, PartialEq, Eq, Hash)]
enum Given {
    One(String),
    Many(Vec<String>),
}

impl Given {
    fn json(&self) -> Value {
        match self {
            Given::One(s) => json!(s),
            Given::Many(v) => json!(v),
        }
    }
}

const QUOTES: [(&str, &str); 5] = [("\"", "\""), ("'", "'"), ("`", "`"), ("“", "”"), ("‘", "’")];

/// Variants of one typed answer `s`: the brief's list, then the non-ASCII
/// and control-character cases the JS port must also agree on, then the
/// `number` mode's own.
fn text_variants(s: &str, mode: MatchMode) -> Vec<String> {
    let mut out = vec![
        s.to_string(),
        s.to_uppercase(),
        s.to_lowercase(),
        format!("  {s}  "),
        format!("{s}."),
        format!("{s}!"),
        format!("{s}?"),
        format!("{s}?!."),
    ];
    for (open, close) in QUOTES {
        out.push(format!("{open}{s}{close}"));
    }
    out.push(format!("\"{s}.\""));
    out.push(String::new());
    out.push("   ".to_string());
    // Non-ASCII and control characters (controller ruling).
    out.push(format!("{s}é"));
    out.push(format!("{s}\r"));
    out.push(format!("{s}\r\n{s}"));
    let mut chars = s.chars();
    if let Some(first) = chars.next() {
        out.push(format!("{first}\r{}", chars.as_str()));
    }
    out.push(format!("{s}\n{s}"));
    out.push(format!("\u{a0}{s}"));
    out.push(format!("{s}\u{a0}"));
    out.push(format!("{s}\u{feff}"));
    out.push(format!("{s}\u{85}"));
    out.push(format!("{s}٣"));
    out.push(format!("{s}_"));
    out.push(format!("{s}\u{301}"));
    // Case folding beyond ASCII: Kelvin sign and long s.
    out.push(s.replace(['k', 'K'], "\u{212a}"));
    out.push(s.replace(['s', 'S'], "ſ"));
    out.push(s.replace(' ', "\u{a0}"));
    if mode == MatchMode::Number {
        for n in [
            "5.0",
            "5 customers.",
            "1,000",
            "-0",
            "٣",
            "\u{a0}5",
            "about five",
            "$ 20",
            "75 %",
            "3days",
            "1e3",
            "inf",
        ] {
            out.push(n.to_string());
        }
    }
    out
}

/// Choice answers, every question changed at once (so each case shows how
/// each question reads it), then each question left blank on its own.
fn choice_variants(key: &[String], options: &[usize]) -> Vec<Given> {
    let all = |f: &dyn Fn(usize, &str) -> String| {
        Given::Many(key.iter().enumerate().map(|(n, k)| f(n, k)).collect())
    };
    let letter = |i: usize| char::from(b'a' + i as u8).to_string();
    let most = options.iter().copied().max().unwrap_or(0);
    let mut out = vec![all(&|_, k| k.to_string())];
    // Each single wrong letter, where a question has it.
    for i in 0..most {
        out.push(all(&|n, k| {
            if i < options[n] {
                letter(i)
            } else {
                k.to_string()
            }
        }));
    }
    // The key plus one.
    out.push(all(&|n, k| {
        let extra = (0..options[n])
            .map(letter)
            .find(|l| !k.split(',').any(|p| p == l));
        extra.map_or(k.to_string(), |l| format!("{k},{l}"))
    }));
    for s in ["B", "d, b", "z", "", " ", "a,a", " b ", "é"] {
        out.push(all(&|_, _| s.to_string()));
    }
    // The key reordered and spaced: still a pass.
    out.push(all(&|_, k| {
        k.split(',').rev().collect::<Vec<_>>().join(" , ")
    }));
    for n in 0..key.len() {
        let mut v = key.to_vec();
        v[n] = String::new();
        out.push(Given::Many(v));
    }
    out.push(Given::Many(vec![]));
    out
}

fn inputs(m: &Module, l: &Lesson) -> Vec<Given> {
    let solution = offline_solution(m, l).unwrap_or_default();
    let out: Vec<Given> = match &l.check {
        CheckSpec::Choice { items } => {
            let options: Vec<usize> = items.iter().map(|i| i.options.len()).collect();
            choice_variants(&solution, &options)
        }
        CheckSpec::Answers { items } => {
            let sol: Vec<String> = (0..items.len())
                .map(|n| solution.get(n).cloned().unwrap_or_default())
                .collect();
            let per_box: Vec<Vec<String>> = items
                .iter()
                .zip(&sol)
                .map(|(i, s)| text_variants(s, i.mode))
                .collect();
            let most = per_box.iter().map(Vec::len).max().unwrap_or(0);
            // Every box the same way, then each box blank or wrong alone.
            let mut out: Vec<Given> = (0..most)
                .map(|k| {
                    Given::Many(
                        per_box
                            .iter()
                            .zip(&sol)
                            .map(|(v, s)| v.get(k).unwrap_or(s).clone())
                            .collect(),
                    )
                })
                .collect();
            for n in 0..sol.len() {
                for v in ["", "z"] {
                    let mut g = sol.clone();
                    g[n] = v.to_string();
                    out.push(Given::Many(g));
                }
            }
            out.push(Given::Many(vec![]));
            out
        }
        CheckSpec::Answer { mode, .. } => {
            let s = solution.first().cloned().unwrap_or_default();
            text_variants(&s, *mode)
                .into_iter()
                .map(Given::One)
                .collect()
        }
        CheckSpec::Criteria { items } => {
            let s = solution.first().cloned().unwrap_or_default();
            let mut out = Vec::new();
            for i in items {
                if let CheckSpec::Answer { mode, .. } = &i.check {
                    out.extend(text_variants(&s, *mode).into_iter().map(Given::One));
                }
            }
            out
        }
        _ => unreachable!("not an offline check"),
    };
    dedup(out)
}

fn dedup<T: Clone + Eq + std::hash::Hash>(v: Vec<T>) -> Vec<T> {
    let mut seen = HashSet::new();
    v.into_iter().filter(|g| seen.insert(g.clone())).collect()
}

fn outcome_json(o: &CheckOutcome) -> Value {
    let mut v = serde_json::to_value(o).unwrap();
    v["unhinted"] = json!(o.unhinted);
    v
}

fn outcome(m: &Module, l: &Lesson, given: &Given) -> Value {
    let (answer, answers) = match given {
        Given::One(s) => (Some(s.as_str()), None),
        Given::Many(v) => (None, Some(v.as_slice())),
    };
    let exec = NoExec;
    let o = run_check(
        &l.check,
        &CheckContext {
            module_dir: &m.root,
            lesson_dir: &l.dir,
            work_dir: Path::new("/nonexistent-offline-parity"),
            answer,
            answers,
            nvim_lesson: false,
            exec: &exec,
        },
    );
    outcome_json(&o)
}

/// Patterns covering each construct of the offline subset, with answers
/// that tell Rust's Unicode meanings from JavaScript's defaults.
const SUBSET: [&str; 27] = [
    r"\d+",
    r"\D+",
    r"\w+",
    r"\W+",
    r"\s",
    r"a\Sb",
    r"a.b",
    r"\bcat\b.*",
    r"a\Bb",
    r"x\b",
    r"[\d,]+",
    r"[^\d]+",
    r"[\w-]+",
    r"[\W]",
    r"[\Wa]+",
    r"[^\W]+",
    r"[^\Wa]+",
    r"[\s\S]+",
    r"[.\-\]]+",
    r"[\W^]+",
    r"[^\W^]+",
    r"[a^]+",
    r"(?i)k[a-z]{2,3}s?",
    r"(?i)stra(ss|ß)e",
    r"(?:ab|cd)+?e{1,}f*?",
    r"\(\d{3}\) \d{4}\.",
    r"colou?r|grey",
];

const SUBSET_INPUTS: [&str; 37] = [
    "123",
    "٣٤",
    "１２",
    "abc",
    "é",
    "e\u{301}",
    "naïve",
    "a_b",
    "a-b",
    " ",
    "\u{a0}",
    "\u{2003}",
    "\u{85}",
    "\u{feff}",
    "\t",
    "a b",
    "a\nb",
    "a\rb",
    "acb",
    "aéb",
    "cat",
    "cat é",
    "écat",
    "ab",
    "x",
    "x!",
    "1,2",
    ".-]",
    "KEYS",
    "\u{212a}eys",
    "STRASSE",
    "straße",
    "(123) 4567.",
    "abcde",
    "^",
    "a^",
    "-^-",
];

fn subset_cases() -> Vec<Value> {
    SUBSET
        .iter()
        .enumerate()
        .map(|(n, p)| {
            assert!(offline_regex_ok(p), "{p} is outside the offline subset");
            let spec = json!({"type": "answer", "expected": p, "match": "regex", "hint": null});
            let cases: Vec<Value> = SUBSET_INPUTS
                .iter()
                .map(|a| {
                    let o = check_answer(p, MatchMode::Regex, None, Some(a));
                    json!({"given": a, "outcome": outcome_json(&o)})
                })
                .collect();
            json!({"module": "_regex_subset", "lesson": format!("p{n}"), "spec": spec, "cases": cases})
        })
        .collect()
}

/// The course modules, sorted by id, loaded once for every test here
/// (loading them is most of this file's run time).
fn modules() -> &'static [Module] {
    static MODULES: OnceLock<Vec<Module>> = OnceLock::new();
    MODULES.get_or_init(|| {
        let (mut modules, diags) = load_modules(Path::new("modules"));
        assert!(diags.is_empty(), "{diags:?}");
        modules.sort_by(|a, b| a.id.cmp(&b.id));
        modules
    })
}

/// Text answers outside the courses' own: case folding, quotes, spacing and
/// the `number` grammar, each with a hint so `unhinted` is exercised.
const TEXT_RULES: [(MatchMode, &str, &str); 9] = [
    (MatchMode::CaseInsensitive, "case_insensitive", "Straße"),
    (MatchMode::CaseInsensitive, "case_insensitive", "ΟΔΟΣ"),
    (
        MatchMode::CaseInsensitive,
        "case_insensitive",
        "\"Quoted.\"",
    ),
    (MatchMode::Exact, "exact", " padded "),
    (MatchMode::Number, "number", "1000"),
    (MatchMode::Number, "number", "-3.5"),
    (MatchMode::Number, "number", "752"),
    (MatchMode::Number, "number", "105"),
    (MatchMode::Number, "number", "0.75"),
];

const TEXT_INPUTS: [&str; 50] = [
    "STRASSE",
    "straße",
    "STRAẞE",
    "οδος",
    "οδοσ",
    "ΟΔΟΣ.",
    "quoted",
    "'Quoted'",
    "“quoted”",
    "\"quoted",
    " padded ",
    "padded",
    "1,000",
    "one thousand",
    "1,00",
    "10,5",
    "$1,000",
    "1,000.5",
    "-3.5",
    "minus 3.5",
    "-3.50%",
    "about 752",
    "about",
    "752 of the 3075",
    "752 of 3075 people",
    "752 and-a-half",
    "one hundred and five",
    "one hundred and",
    "a hundred",
    "105 give-ups",
    "5 or 6",
    "0.75",
    "75%",
    ".75",
    "$ 0.75",
    "$",
    "%",
    "1e3",
    "1E3",
    "+1000",
    "1000.",
    "inf",
    "nan",
    "1000h",
    "1000hundred",
    "1000 hours",
    "١٠٠٠",
    "1000 customers here now",
    "1000 customers here now ok",
    "seven hundred and fifty-two",
];

fn text_rule_cases() -> Vec<Value> {
    TEXT_RULES
        .iter()
        .enumerate()
        .map(|(n, (mode, name, expected))| {
            let spec = json!({"type": "answer", "expected": expected, "match": name, "hint": "a hint"});
            let cases: Vec<Value> = TEXT_INPUTS
                .iter()
                .map(|a| {
                    let o = check_answer(expected, *mode, Some("a hint"), Some(a));
                    json!({"given": a, "outcome": outcome_json(&o)})
                })
                .collect();
            json!({"module": "_text_rules", "lesson": format!("t{n}"), "spec": spec, "cases": cases})
        })
        .collect()
}

/// Answers for the `_criteria` group: every goal right, one wrong, the
/// stretch goal missed, all blank, and non-ASCII forms.
const CRITERIA_INPUTS: [&str; 22] = [
    "café",
    "cafés",
    "Café",
    "CAFÉS",
    "cafe",
    "café.",
    "\"café\"",
    "caf",
    "",
    "   ",
    "\u{a0}café\u{a0}",
    "café\r",
    "cafe\u{301}",
    "42",
    "42 cafés",
    "forty-two",
    "٤٢",
    "41",
    "42 é",
    "about 42 people",
    "42\r",
    "\u{a0}42",
];

/// Answer-only `criteria` lessons (the courses have none offline yet):
/// required, stretch, hinted and regex goals, through the real `run_check`.
fn criteria_cases() -> Vec<Value> {
    let m = trainer::module::load_module(Path::new("tests/fixtures_offline/criteria"))
        .unwrap_or_else(|d| panic!("{d:?}"));
    m.lessons()
        .map(|l| {
            let spec = offline_spec(l).expect("an offline criteria lesson");
            let cases: Vec<Value> = CRITERIA_INPUTS
                .iter()
                .map(|a| {
                    let g = Given::One(a.to_string());
                    json!({"given": a, "outcome": outcome(&m, l, &g)})
                })
                .collect();
            json!({"module": "_criteria", "lesson": l.key, "spec": spec, "cases": cases})
        })
        .collect()
}

fn lessons() -> Vec<Value> {
    let mut out = Vec::new();
    for m in modules() {
        for l in m.lessons() {
            let Some(spec) = offline_spec(l) else {
                continue;
            };
            let cases: Vec<Value> = inputs(m, l)
                .iter()
                .map(|g| json!({"given": g.json(), "outcome": outcome(m, l, g)}))
                .collect();
            out.push(json!({"module": m.id, "lesson": l.key, "spec": spec, "cases": cases}));
        }
    }
    out.extend(subset_cases());
    out.extend(text_rule_cases());
    out.extend(criteria_cases());
    out
}

/// One lesson per line, so a change shows as a readable diff.
fn render(lessons: &[Value]) -> String {
    let lines: Vec<String> = lessons.iter().map(Value::to_string).collect();
    format!("[\n{}\n]\n", lines.join(",\n"))
}

#[test]
fn parity_fixture_is_current() {
    let lessons = lessons();
    assert!(lessons.len() > 100, "only {} lessons", lessons.len());
    let text = render(&lessons);
    // Only `UPDATE_PARITY=1` rewrites: `UPDATE_PARITY=0` compares.
    if std::env::var("UPDATE_PARITY").as_deref() == Ok("1") {
        std::fs::create_dir_all(Path::new(FIXTURE).parent().unwrap()).unwrap();
        std::fs::write(FIXTURE, text).unwrap();
        return;
    }
    let committed = std::fs::read_to_string(FIXTURE)
        .unwrap_or_else(|e| panic!("{FIXTURE}: {e} (run with UPDATE_PARITY=1)"));
    assert!(
        committed == text,
        "{FIXTURE} is stale: run `UPDATE_PARITY=1 cargo test --test offline_parity` and commit it"
    );
}

#[test]
fn spec_and_solution_only_for_offline_lessons() {
    let mut offline = 0;
    for m in modules() {
        for l in m.lessons() {
            let on = phone_tier(l, false) == PhoneTier::Offline;
            assert_eq!(offline_spec(l).is_some(), on, "{} {}", m.id, l.key);
            if on {
                offline += 1;
                let sol = offline_solution(m, l);
                assert!(
                    sol.as_ref().is_some_and(|s| !s.is_empty()),
                    "{} {}: no solution",
                    m.id,
                    l.key
                );
            } else {
                assert!(offline_solution(m, l).is_none(), "{} {}", m.id, l.key);
            }
        }
    }
    assert!(offline > 0);
}

#[test]
fn spec_carries_what_judging_needs() {
    let m = trainer::module::load_module(Path::new("tests/fixtures_offline/tier")).unwrap();
    let spec = |k: &str| offline_spec(m.lesson(k).unwrap());
    assert_eq!(
        spec("exact"),
        Some(json!({"type": "answer", "expected": "red", "match": "exact", "hint": null}))
    );
    assert_eq!(
        spec("boxes"),
        Some(json!({"type": "answers", "items": [
            {"label": "One", "expected": "one", "match": "exact", "hint": null, "optional": false},
            {"label": "Code", "expected": "(?i)yes|yeah", "match": "regex", "hint": null, "optional": false},
        ]}))
    );
    assert_eq!(
        spec("pick"),
        Some(json!({"type": "choice", "items": [
            {"label": "Colour", "hint": null, "optional": false, "options": [
                {"text": "red", "correct": true, "why": null},
                {"text": "blue", "correct": false, "why": null},
            ]},
        ]}))
    );
    assert_eq!(
        spec("crit"),
        Some(json!({"type": "criteria", "items": [
            {"name": "First", "optional": false,
             "check": {"type": "answer", "expected": "a", "match": "exact", "hint": null}},
            {"name": "Second", "optional": false,
             "check": {"type": "answer", "expected": "colou?r\\b", "match": "regex", "hint": null}},
        ]}))
    );
    for k in ["tool", "regex_bad", "py", "term"] {
        assert_eq!(spec(k), None, "{k}");
    }
    assert_eq!(
        offline_solution(&m, m.lesson("pick").unwrap()),
        Some(vec!["a".to_string()])
    );
}
