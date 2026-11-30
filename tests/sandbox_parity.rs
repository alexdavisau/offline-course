//! Plan 2c Task 8: the parity oracle. Every bundled lesson whose check
//! involves `python` or `sql_rows` gives the same verdict in the server's
//! sandbox ([`SandboxExec`]) as in the local app ([`NativeExec`]): the same
//! `passed`, and for `criteria` the same pass or fail for each goal.
//!
//! The inputs, all as the server holds a learner's files (bytes):
//! - the starter and the solution (overlay plus `.removed`);
//! - the mistake variants of Q8 (`tests/support/mutants.rs`), made from the
//!   solution's first editable file;
//! - for the case lessons, the typical mistakes graded in
//!   `tests/casecheck_helper.rs` (`tests/support/case_mistakes.rs`).
//!
//! By default: every starter and solution, and one mistake variant per
//! lesson (a different kind lesson by lesson). `PARITY_FULL=1` runs every
//! variant and every case mistake.
//!
//! Messages are compared too, but not gated: Python 3.15 natively and the
//! sandbox's build, and SQLite 3.46 against 3.54, may word things
//! differently, and a checkkit message names the host's temp folder
//! natively and `/work` in the sandbox. Every difference is written to
//! `target/parity-report.txt`, with the counts.
//!
//! [`SandboxExec`]: trainer::sandbox::SandboxExec
//! [`NativeExec`]: trainer::check::exec::NativeExec
#![cfg(all(feature = "sandbox", feature = "local"))]

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::time::Instant;

use trainer::check::{runs_on_server, CheckOutcome};
use trainer::module::{Lesson, Module, WorkArea};

#[path = "support/runtime.rs"]
mod support;
use support::{require_sqlite, runtime};

#[path = "support/lessons.rs"]
mod lessons;
use lessons::{
    has_python, has_sql_rows, modules, native_check, par, python_args, sandbox_check, scripts,
    solution, starter, with_file, Files,
};

#[path = "support/mutants.rs"]
mod mutants;

#[path = "support/case_mistakes.rs"]
mod case_mistakes;

/// The lessons the oracle covers: a check that involves `python` or
/// `sql_rows`, criteria goals included. A Neovim lesson (the Vim module's
/// two projects) is left out: it is local-only, so no server verdict exists
/// to compare with.
fn parity_lessons(ms: &[Module]) -> Vec<(&Module, &Lesson)> {
    ms.iter()
        .flat_map(|m| m.lessons().map(move |l| (m, l)))
        .filter(|(_, l)| l.work_area != WorkArea::Neovim)
        .filter(|(_, l)| has_python(&l.check) || has_sql_rows(&l.check))
        .collect()
}

/// The bundled course's shape, from `modules/*`: 213
/// lessons the oracle covers, 162 with a `python` check (Regex chapter 1's
/// seven pattern lessons, chapter 2's eight, chapter 3's seven and chapter
/// 4's three, Security practitioner part 1's eight crypto lessons, part
/// 3's two sshd_config lessons, two function lessons and three identity
/// lessons, part 4's hash-the-evidence, and SQL's sqlcheck lessons among
/// them) and 51 with `sql_rows` (part 3's five among them; no lesson has
/// both).
#[test]
fn parity_covers_every_python_and_sql_lesson() {
    let ms = modules();
    let folders = fs::read_dir("modules")
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_dir())
        .count();
    assert_eq!(ms.len(), folders, "every course folder in modules/ loads");
    let ls = parity_lessons(&ms);
    // The lessons left out for being Neovim ones are exactly the Vim module's projects.
    let mut skipped: Vec<String> = ms
        .iter()
        .flat_map(|m| m.lessons().map(move |l| (m, l)))
        .filter(|(_, l)| l.work_area == WorkArea::Neovim)
        .filter(|(_, l)| has_python(&l.check) || has_sql_rows(&l.check))
        .map(|(m, l)| m.lesson_id(l))
        .collect();
    skipped.sort();
    assert_eq!(
        skipped,
        [
            "vim/csv-to-sql",
            "vim/move-the-section",
            "vim/packing-list",
            "vim/rename-the-variable",
            "vim/tidy-the-config",
            "vim/tidy-the-file",
            "vim/tidy-the-settings",
        ]
    );
    let python = ls.iter().filter(|(_, l)| has_python(&l.check)).count();
    let sql = ls.iter().filter(|(_, l)| has_sql_rows(&l.check)).count();
    assert_eq!((ls.len(), python, sql), (213, 162, 51));
    // Every one can be done on a server with the sandbox on, so every one
    // must give the local verdict there.
    let refused: Vec<String> = ls
        .iter()
        .filter(|(_, l)| runs_on_server(l, true).is_err())
        .map(|(m, l)| m.lesson_id(l))
        .collect();
    assert!(
        refused.is_empty(),
        "not runnable on the server: {refused:?}"
    );
}

/// The mistake variants, on known text.
#[test]
fn mutants_are_what_q8_lists() {
    let sql = "-- top 2\nSELECT name, price FROM items\nWHERE price > 3 AND name <> 'x 9'\nORDER BY price DESC, name\nLIMIT 2;\n";
    let got: Vec<(String, String)> = mutants::mutants("query.sql", sql);
    let get = |k: &str| {
        got.iter()
            .find(|(n, _)| n == k)
            .unwrap_or_else(|| panic!("no {k} in {got:?}"))
            .1
            .clone()
    };
    let kinds: Vec<&str> = got.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(
        kinds,
        [
            "number1+1",
            "number1-1",
            "number2+1",
            "number2-1",
            "syntax",
            "emptied",
            "order-dropped",
            "order-reversed",
            "where-dropped",
            "columns-swapped"
        ]
    );
    // Comments and strings are left alone: `2` in the comment and `9` in
    // the string aren't numbers of the query.
    assert!(get("number1+1").contains("price > 4 AND"));
    assert!(get("number2-1").contains("LIMIT 1;"));
    // The first statement itself is broken: a `sql_rows` check runs only
    // the first statement, so a broken one after it would grade as the
    // solution.
    assert_eq!(get("syntax"), sql.replacen("SELECT", "SELEC", 1));
    assert_eq!(
        mutants::sql_syntax_error("-- SELECT in a note\nWITH t AS (SELECT 1) SELECT * FROM t;"),
        "-- SELECT in a note\nWITH t AS (SELEC 1) SELECT * FROM t;"
    );
    assert_eq!(
        mutants::sql_syntax_error("-- nothing yet\n"),
        "SELEC oops FROM;\n-- nothing yet\n"
    );
    assert_eq!(get("emptied"), "");
    assert_eq!(
        get("order-dropped"),
        "-- top 2\nSELECT name, price FROM items\nWHERE price > 3 AND name <> 'x 9'\nLIMIT 2;\n"
    );
    assert_eq!(
        get("order-reversed"),
        "-- top 2\nSELECT name, price FROM items\nWHERE price > 3 AND name <> 'x 9'\nORDER BY price, name DESC\nLIMIT 2;\n"
    );
    assert_eq!(
        get("where-dropped"),
        "-- top 2\nSELECT name, price FROM items\nORDER BY price DESC, name\nLIMIT 2;\n"
    );
    assert_eq!(
        get("columns-swapped"),
        "-- top 2\nSELECT price, name FROM items\nWHERE price > 3 AND name <> 'x 9'\nORDER BY price DESC, name\nLIMIT 2;\n"
    );

    // The outermost clause, never one inside parentheses; a subquery's
    // parentheses stay balanced.
    let nested = "SELECT a, (SELECT MAX(b) FROM t WHERE b < 5) AS m FROM u WHERE a IN (SELECT a FROM v ORDER BY a) ORDER BY m;";
    assert_eq!(
        mutants::where_dropped(nested).unwrap(),
        "SELECT a, (SELECT MAX(b) FROM t WHERE b < 5) AS m FROM u ORDER BY m;"
    );
    assert_eq!(
        mutants::order_dropped(nested).unwrap(),
        "SELECT a, (SELECT MAX(b) FROM t WHERE b < 5) AS m FROM u WHERE a IN (SELECT a FROM v ORDER BY a);"
    );

    // Python: three numbers at most, a decimal is one number, a leading
    // zero keeps its width, and names with digits aren't numbers.
    let py = "# 1 2 3\nv2 = 1.5\nd = '07'\nx = [05, 10, 20, 30]\n";
    let kinds: Vec<(String, String)> = mutants::mutants("main.py", py);
    let numbers: Vec<&str> = kinds
        .iter()
        .filter(|(n, _)| n.starts_with("number"))
        .map(|(_, t)| t.as_str())
        .collect();
    assert_eq!(
        numbers,
        [
            "# 1 2 3\nv2 = 2.5\nd = '07'\nx = [05, 10, 20, 30]\n",
            "# 1 2 3\nv2 = 0.5\nd = '07'\nx = [05, 10, 20, 30]\n",
            "# 1 2 3\nv2 = 1.5\nd = '07'\nx = [06, 10, 20, 30]\n",
            "# 1 2 3\nv2 = 1.5\nd = '07'\nx = [04, 10, 20, 30]\n",
            "# 1 2 3\nv2 = 1.5\nd = '07'\nx = [05, 11, 20, 30]\n",
            "# 1 2 3\nv2 = 1.5\nd = '07'\nx = [05, 9, 20, 30]\n",
        ]
    );
}

/// One input to grade both ways.
struct Input<'a> {
    module: &'a Module,
    lesson: &'a Lesson,
    name: String,
    files: Files,
}

/// The file the mistake variants change: the first editable file the
/// solution has.
fn target(l: &Lesson, sol: &[(String, Vec<u8>)]) -> Option<(String, String)> {
    l.editable.iter().find_map(|n| {
        sol.iter()
            .find(|(f, _)| f == n)
            .map(|(_, b)| (n.clone(), String::from_utf8_lossy(b).into_owned()))
    })
}

/// The case mistakes that grade this lesson: rows of its module whose mode
/// and clue (or goal) its `casecheck.py` checks name, on one of its files.
/// Each distinct text once.
fn case_inputs(m: &Module, l: &Lesson, rows: &[case_mistakes::Row]) -> Vec<(String, String)> {
    let uses_casecheck = scripts(&l.check)
        .iter()
        .any(|s| s.ends_with("casecheck.py"));
    if !uses_casecheck {
        return Vec::new();
    }
    let args: BTreeSet<(String, String)> = python_args(&l.check)
        .iter()
        .filter(|a| a.len() == 2)
        .map(|a| (a[0].clone(), a[1].clone()))
        .collect();
    let mut seen = BTreeSet::new();
    rows.iter()
        .filter(|(module, mode, arg, file, _, _)| {
            *module == m.id
                && args.contains(&(mode.to_string(), arg.to_string()))
                && l.editable.iter().any(|e| e == file)
        })
        .filter(|(_, _, _, file, content, _)| seen.insert((file.to_string(), content.clone())))
        .map(|(_, _, _, file, content, _)| (file.to_string(), content.clone()))
        .collect()
}

/// Wrong answers that must fail both ways: (lesson key, input name, file,
/// text in the solution, what replaces it). Content Wave 5's review: the
/// sandbox once wrote only an error's last line, so a check looking for
/// "Traceback" passed a crash there that it failed natively.
const KNOWN_MISTAKES: [(&str, &str, &str, &str, &str); 2] = [
    (
        "exit-codes",
        "known:int-without-try",
        "main.py",
        "try:\n    people = int(args[0])\nexcept ValueError:\n    sys.exit(\"people must be a whole number, 1 or more\")\n",
        "people = int(args[0])\n",
    ),
    (
        "splitbill-cli",
        "known:no-file-not-found-catch",
        "main.py",
        "    try:\n        with open(args.orders, encoding=\"utf-8\", newline=\"\") as f:\n            rows = list(csv.reader(f))\n    except FileNotFoundError:\n        sys.exit(f\"splitbill: can't find {args.orders}\")\n",
        "    with open(args.orders, encoding=\"utf-8\", newline=\"\") as f:\n        rows = list(csv.reader(f))\n",
    ),
];

/// Every input of the run: starters, solutions, then the variants.
fn inputs<'a>(ls: &[(&'a Module, &'a Lesson)], full: bool) -> Vec<Input<'a>> {
    let rows = case_mistakes::all();
    let mut out = Vec::new();
    for (i, &(m, l)) in ls.iter().enumerate() {
        let sol = solution(m, l);
        let mut add = |name: String, files: Files| {
            out.push(Input {
                module: m,
                lesson: l,
                name,
                files,
            })
        };
        add("starter".into(), starter(l));
        add("solution".into(), sol.clone());
        let target = target(l, &sol);
        // The learner's file missing, for a `python` check: the one input
        // whose messages name a path (the host's temp folder natively,
        // `/work` in the sandbox).
        if let (true, Some((file, _))) = (has_python(&l.check), &target) {
            let files = sol.iter().filter(|(n, _)| n != file).cloned().collect();
            add(format!("missing:{file}"), files);
        }
        let variants: Vec<(String, Files)> = match target {
            Some((file, text)) => mutants::mutants(&file, &text)
                .into_iter()
                .map(|(kind, t)| (format!("mutant:{kind}"), with_file(&sol, &file, &t)))
                .collect(),
            None => Vec::new(),
        };
        if full {
            for (name, files) in variants {
                add(name, files);
            }
            for (k, (file, text)) in case_inputs(m, l, &rows).into_iter().enumerate() {
                add(format!("case:{}", k + 1), with_file(&sol, &file, &text));
            }
        } else if !variants.is_empty() {
            let (name, files) = variants[i % variants.len()].clone();
            add(name, files);
        }
        for (key, name, file, was, now) in KNOWN_MISTAKES {
            if m.id == "python" && l.key == key {
                let text = sol
                    .iter()
                    .find(|(n, _)| n == file)
                    .map(|(_, b)| String::from_utf8_lossy(b).into_owned())
                    .expect("the solution has the file");
                assert!(text.contains(was), "{key}: the solution changed");
                add(name.into(), with_file(&sol, file, &text.replace(was, now)));
            }
        }
    }
    out
}

/// A check's verdict: `passed`, and each goal's name and `passed`.
fn verdict(o: &CheckOutcome) -> (bool, Option<Vec<(String, bool)>>) {
    (
        o.passed,
        o.criteria
            .as_ref()
            .map(|cs| cs.iter().map(|c| (c.name.clone(), c.passed)).collect()),
    )
}

/// A check's messages: each goal's (stretch goals included), once, or the
/// top-level ones when the check has no goals. A `criteria` check's
/// top-level failures only repeat its required goals' messages.
fn messages(o: &CheckOutcome) -> Vec<String> {
    match &o.criteria {
        Some(goals) => goals
            .iter()
            .flat_map(|c| c.failures.iter().map(|f| format!("[{}] {f}", c.name)))
            .collect(),
        None => o.failures.clone(),
    }
}

/// The SQL syntax-error variant reaches a SQLite error in every `sql_rows`
/// lesson, natively (the oracle compares it with the sandbox under
/// `PARITY_FULL=1`): it isn't graded as the solution.
#[test]
fn sql_syntax_mutant_reaches_sqlite_error() {
    let ms = modules();
    let ls: Vec<(&Module, &Lesson)> = parity_lessons(&ms)
        .into_iter()
        .filter(|(_, l)| has_sql_rows(&l.check))
        .collect();
    assert_eq!(ls.len(), 51);
    let problems: Vec<String> = par(&ls, |&(m, l)| {
        let sol = solution(m, l);
        let (file, text) = target(l, &sol).expect("a SQL file");
        let (_, broken) = mutants::mutants(&file, &text)
            .into_iter()
            .find(|(k, _)| k == "syntax")
            .expect("a syntax variant");
        let o = native_check(m, l, &with_file(&sol, &file, &broken));
        let ok = !o.passed
            && messages(&o)
                .iter()
                .any(|f| f.contains("your query failed:"));
        (!ok).then(|| format!("{}: {:?}", m.lesson_id(l), messages(&o)))
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn sandbox_parity() {
    require_sqlite("sandbox_parity");
    let full = std::env::var("PARITY_FULL").is_ok_and(|v| v == "1");
    let ms = modules();
    let ls = parity_lessons(&ms);
    let inputs = inputs(&ls, full);
    let started = Instant::now();
    let results: Vec<(CheckOutcome, CheckOutcome)> = par(&inputs, |i| {
        (
            native_check(i.module, i.lesson, &i.files),
            sandbox_check(i.module, i.lesson, i.files.clone()),
        )
    });
    let took = started.elapsed();

    let count = |p: &dyn Fn(&str) -> bool| inputs.iter().filter(|i| p(&i.name)).count();
    let mutant_count = count(&|n| n.starts_with("mutant:"));
    let case_count = count(&|n| n.starts_with("case:"));
    let missing_count = count(&|n| n.starts_with("missing:"));
    let known_count = count(&|n| n.starts_with("known:"));
    let passed = results.iter().filter(|(n, _)| n.passed).count();
    let mut mismatches = String::new();
    let mut differences = String::new();
    let (mut n_mismatch, mut n_diff) = (0, 0);
    for (i, (native, sandbox)) in inputs.iter().zip(&results) {
        let id = i.module.lesson_id(i.lesson);
        if verdict(native) != verdict(sandbox) {
            n_mismatch += 1;
            writeln!(
                mismatches,
                "{id} {}\n  native  {:?}\n  sandbox {:?}\n  native  {:?}\n  sandbox {:?}",
                i.name,
                verdict(native),
                verdict(sandbox),
                messages(native),
                messages(sandbox)
            )
            .unwrap();
        } else if messages(native) != messages(sandbox) {
            n_diff += 1;
            writeln!(
                differences,
                "{id} {}\n  native  {:?}\n  sandbox {:?}",
                i.name,
                messages(native),
                messages(sandbox)
            )
            .unwrap();
        }
    }
    let summary = format!(
        "parity oracle ({mode}, runtime {rt:?}, {secs:.0} s)\n\
         lessons: {lessons} ({python} python, {sql} sql_rows)\n\
         inputs: {total} ({lessons} starters, {lessons} solutions, {mutant_count} mutants, {case_count} case mistakes, {missing_count} missing files)\n\
         native verdicts: {passed} passed, {failed} failed\n\
         verdict mismatches: {n_mismatch}\n\
         message differences: {n_diff}\n",
        mode = if full { "PARITY_FULL=1" } else { "default" },
        rt = runtime(),
        secs = took.as_secs_f64(),
        lessons = ls.len(),
        python = ls.iter().filter(|(_, l)| has_python(&l.check)).count(),
        sql = ls.iter().filter(|(_, l)| has_sql_rows(&l.check)).count(),
        total = inputs.len(),
        failed = inputs.len() - passed,
    );
    let report = format!(
        "{summary}\n== verdict mismatches\n{mismatches}\n== message differences\n{differences}"
    );
    let target_dir = std::env::var_os("CARGO_TARGET_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("target"));
    let path = target_dir.join("parity-report.txt");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, &report).unwrap();
    eprintln!("{summary}report: {}", path.display());
    assert_eq!(n_mismatch, 0, "verdicts differ:\n{mismatches}");
    // The known mistakes fail, natively and (no mismatch above) in the sandbox.
    for (i, (native, _)) in inputs.iter().zip(&results) {
        if i.name.starts_with("known:") {
            assert!(!native.passed, "{} {} passed", i.lesson.key, i.name);
        }
    }

    // The inputs, derived from `modules/*` and pinned, so the oracle can't
    // quietly shrink to starters and solutions. Every lesson has a starter
    // and a solution, every `python` lesson a missing-file input (162).
    // Default: one variant per lesson (213). PARITY_FULL=1: every variant
    // (818) and every distinct case mistake (156), 1380 inputs in all. Both
    // modes add the known mistakes.
    let lessons = ls.len();
    assert_eq!(count(&|n| n == "starter"), lessons);
    assert_eq!(count(&|n| n == "solution"), lessons);
    assert_eq!(missing_count, 162, "missing-file inputs");
    assert_eq!(known_count, KNOWN_MISTAKES.len(), "known mistakes");
    if full {
        assert_eq!(
            (mutant_count, case_count),
            (818, 156),
            "variants, case mistakes"
        );
        assert_eq!(inputs.len(), 1380 + KNOWN_MISTAKES.len());
    } else {
        assert_eq!(
            (mutant_count, case_count),
            (lessons, 0),
            "variants, case mistakes"
        );
        assert_eq!(inputs.len(), 3 * lessons + 162 + KNOWN_MISTAKES.len());
    }
}
