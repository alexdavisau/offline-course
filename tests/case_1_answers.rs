//! Case 1's answer and answers lessons (the briefing, the no-SQL route and the reveal):
//! natural phrasings pass, typical mistakes fail. Kept with the case so a later edit to a
//! pattern can't quietly fail correct work.

use std::path::Path;
use trainer::check::{run_check, CheckContext};
use trainer::module::load_module;

fn module() -> trainer::module::Module {
    load_module(Path::new("modules/case-1")).unwrap()
}

fn passes(key: &str, answer: &str) -> bool {
    let m = module();
    let l = m.lesson(key).unwrap_or_else(|| panic!("no lesson {key}"));
    let d = tempfile::tempdir().unwrap();
    let ctx = CheckContext {
        module_dir: d.path(),
        lesson_dir: d.path(),
        work_dir: d.path(),
        answer: Some(answer),
        answers: None,
    };
    run_check(&l.check, &ctx).passed
}

/// Whether box `i` of an answers lesson passes when it holds `answer` (other boxes empty).
fn box_passes(key: &str, i: usize, answer: &str) -> bool {
    let m = module();
    let l = m.lesson(key).unwrap();
    let d = tempfile::tempdir().unwrap();
    let n = 7;
    let mut boxes = vec![String::new(); n];
    boxes[i] = answer.to_string();
    let ctx = CheckContext {
        module_dir: d.path(),
        lesson_dir: d.path(),
        work_dir: d.path(),
        answer: None,
        answers: Some(&boxes),
    };
    let o = run_check(&l.check, &ctx);
    o.criteria.expect("answers report goals")[i].passed
}

fn table(key: &str, good: &[&str], bad: &[&str]) {
    let wrong: Vec<String> = good
        .iter()
        .filter(|a| !passes(key, a))
        .map(|a| format!("{key}: {a:?} should pass"))
        .chain(
            bad.iter()
                .filter(|a| passes(key, a))
                .map(|a| format!("{key}: {a:?} should fail")),
        )
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

fn boxes(key: &str, i: usize, good: &[&str], bad: &[&str]) {
    let wrong: Vec<String> = good
        .iter()
        .filter(|a| !box_passes(key, i, a))
        .map(|a| format!("{key} box {i}: {a:?} should pass"))
        .chain(
            bad.iter()
                .filter(|a| box_passes(key, i, a))
                .map(|a| format!("{key} box {i}: {a:?} should fail")),
        )
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn briefing() {
    table(
        "stale-travels",
        &["36", "36 hours", "thirty-six", "Thirty six hours.", " 36 "],
        &["1", "12", "24", "35", "37", "36 or 37"],
    );
}

#[test]
fn no_sql_clues() {
    table(
        "as-of-no-sql",
        &[
            "2026-10-19",
            "19 Oct",
            "19 October 2026",
            "Monday",
            "monday 19 october",
            "Mon",
            "19/10",
            "October 19th",
            "The 19th.",
            "Monday's",
        ],
        &[
            "2026-10-22",
            "Thursday",
            "today",
            "2026-10-15",
            "15 Oct",
            "2026-10-20",
            "Tuesday",
            "99.1",
        ],
    );
    table(
        "gave-up-no-sql",
        &[
            "16",
            "16 runs",
            "16 give-ups",
            "sixteen",
            "Sixteen runs gave up.",
            "16.0",
        ],
        &["22", "6", "4", "15", "17", "16 or 17", "160", "116"],
    );
    table(
        "wrong-clock-no-sql",
        &["3", "3 days", "three", "Three days."],
        &["0.5", "0", "4", "7", "2", "72"],
    );
    table(
        "the-threshold-no-sql",
        &[
            "12",
            "12 give-ups",
            "twelve",
            "Twelve.",
            "12 give-ups in a row",
        ],
        &[
            "11",
            "16",
            "5",
            "13",
            "1",
            "12 or 13",
            "112",
            "12.5 give-ups",
        ],
    );
    table(
        "the-mute-no-sql",
        &["15", "15 minutes", "fifteen", "Fifteen minutes."],
        &["72", "4", "30", "16", "0"],
    );
}

#[test]
fn no_sql_accusation() {
    let key = "accusation-no-sql";
    boxes(
        key,
        0,
        &["2026-10-19", "Monday 19 Oct", "19/10", "mon", "Monday."],
        &["Thursday", "2026-10-22", "2026-10-15", "Tuesday 20 Oct"],
    );
    boxes(
        key,
        1,
        &[
            "deliveries_load",
            "Deliveries load",
            "the load job",
            "`deliveries_load`",
        ],
        &["build_ontime_daily", "depot_api", "ontime_daily"],
    );
    boxes(
        key,
        2,
        &[
            "built_at",
            "built at",
            "the rebuild time",
            "load time",
            "when the job last ran",
        ],
        &["day", "loaded_at", "age_hours"],
    );
    boxes(
        key,
        3,
        &[
            "12",
            "threshold",
            "threshold raised to 12",
            "twelve in a row",
            "The alert threshold.",
        ],
        &["mute", "1", "3 retries", "112"],
    );
    boxes(
        key,
        4,
        &[
            "mute",
            "muted",
            "Muted for 72 hours.",
            "suppressed",
            "snoozed",
        ],
        &["threshold", "12", "nothing"],
    );
    boxes(
        key,
        5,
        &[
            "752",
            "752 late deliveries",
            "seven hundred and fifty-two",
            "Seven hundred fifty two.",
            "752.0",
        ],
        &["763", "787", "2323", "3075", "75.5", "752 or 763"],
    );
    boxes(
        key,
        6,
        &[
            "75.5",
            "75.5%",
            "75.54",
            "75.5 per cent",
            "75.5% on time",
            "0.755",
            "75.5447",
        ],
        &["75", "24.5", "99", "82.1", "76"],
    );
}

#[test]
fn five_decisions() {
    let key = "five-decisions";
    for (i, letter) in ["c", "e", "a", "d", "b"].iter().enumerate() {
        let up = letter.to_uppercase();
        let good = [
            letter.to_string(),
            up.clone(),
            format!("{up}."),
            format!("({up})"),
            format!("Control {up}"),
            format!("{up} - make it visible"),
        ];
        let good: Vec<&str> = good.iter().map(|s| s.as_str()).collect();
        let other = if *letter == "a" { "B" } else { "A" };
        let bad = [
            format!("{up}{other}"),
            format!("{up} or {other}"),
            format!("decision {up}"),
            other.to_string(),
        ];
        let bad: Vec<&str> = bad.iter().map(|s| s.as_str()).collect();
        boxes(key, i, &good, &bad);
    }
}
