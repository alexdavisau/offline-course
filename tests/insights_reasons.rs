//! Plan 2g Task 3: failure reasons by allow-list, never raw text (spec §3.5
//! and acceptance example 8).
//!
//! The top level is pure (`bucket` and the fold), so the sandbox-only
//! build runs it too. `real_checks` drives the real check functions, some
//! of them native-only, so it is behind the `local` feature (ruling S16).

#[path = "support/zips.rs"]
mod zips;

#[path = "support/insights.rs"]
mod insights;

use std::collections::BTreeMap;

use insights::*;
use serde_json::{json, Value};
use trainer::insights::reasons::{bucket, KNOWN_SHAPES};
use trainer::insights::views::{courses_view, funnel_view, lesson_view, people_view};
use trainer::insights::{Facts, Filter, GoalLabel, Reason, SqlClass};
use trainer::progress::{Event, EventKind};

const ZEBRA: &str = "ZEBRA-7731";

fn reason_labels(f: &Facts, key: &str) -> Vec<(String, u32, usize)> {
    lesson_view(f, DEMO, key, &Filter::default())
        .expect("a demo lesson")
        .reasons
        .into_iter()
        .map(|r| (r.label, r.attempts, r.people))
        .collect()
}

/// A failed attempt on `key` whose `failures` are exactly `failures`.
fn failed(fx: &mut Fx, who: &str, key: &str, failures: Value, ago: i64) {
    fx.event(
        who,
        key,
        EventKind::Attempt,
        json!({"passed": false, "right": 0, "of": 1, "optional_met": 0,
               "blank": false, "fault": false, "failures": failures}),
        ago,
    );
}

/// Every pinned shape lands in its own bucket, with no goal.
#[test]
fn every_known_shape_is_bucketed() {
    assert!(KNOWN_SHAPES.len() >= 19, "one row per reason at least");
    for &(s, reason) in KNOWN_SHAPES {
        assert_eq!(bucket(s, &[]), (None, reason), "{s:?}");
    }
    // Every reason (every SQL class too) has a pinned example.
    let all = [
        Reason::WrongAnswer,
        Reason::NoAnswer,
        Reason::LineDiffers,
        Reason::LineCount,
        Reason::TextMissing,
        Reason::FileMissing,
        Reason::NotText,
        Reason::ExtraRows,
        Reason::RowsMissing,
        Reason::RowCount,
        Reason::RowOrder,
        Reason::ColumnOrder,
        Reason::ColumnCount,
        Reason::ColumnNames,
        Reason::TextNull,
        Reason::SqlError(SqlClass::NoSuchColumn),
        Reason::SqlError(SqlClass::NoSuchTable),
        Reason::SqlError(SqlClass::NoSuchFunction),
        Reason::SqlError(SqlClass::SyntaxError),
        Reason::SqlError(SqlClass::AmbiguousColumn),
        Reason::SqlError(SqlClass::AggregateInWhere),
        Reason::SqlError(SqlClass::IncompleteInput),
        Reason::SqlError(SqlClass::Other),
        Reason::Crashed,
        Reason::TimedOut,
        Reason::Other,
    ];
    for r in all {
        assert!(
            KNOWN_SHAPES.iter().any(|&(_, k)| k == r),
            "{r:?} has no pinned shape"
        );
    }
}

/// Ruling M8's shapes, the constants the checks share, and the shapes
/// that stay Other (author and server faults, malformed lines).
#[test]
fn m8_and_constant_shapes() {
    use trainer::check::command::timeout_message;
    use trainer::check::sql::{BAD_EXPECTED, TEXT_NULL_NUDGE, TOO_LONG, TOO_MANY_ROWS};
    let cases: &[(&str, Reason)] = &[
        (TOO_MANY_ROWS, Reason::RowCount),
        ("write a query first", Reason::NoAnswer),
        ("query.sql doesn't exist yet", Reason::FileMissing),
        (TEXT_NULL_NUDGE, Reason::TextNull),
        (TOO_LONG, Reason::TimedOut),
        (&timeout_message(30), Reason::TimedOut),
        (&timeout_message(5), Reason::TimedOut),
        (
            "the check script printed a malformed fail line: {\"fail\" x is missing: y",
            Reason::Other,
        ),
        ("the check script's output couldn't be read", Reason::Other),
        (
            "the check didn't finish — does your init.lua quit or exit?",
            Reason::Other,
        ),
        ("seed bakery.sql failed to load: oops", Reason::Other),
        ("practice.txt couldn't be read: denied", Reason::Other),
        ("Do this in the local app", Reason::Other),
        ("", Reason::Other),
        ("type an answer first ", Reason::Other),
        ("your query returned more than 10,000 rows", Reason::Other),
        // Author, path and server faults stay Other (review fix round 1).
        (
            "this lesson's check has an invalid pattern: unclosed group",
            Reason::Other,
        ),
        (
            "answers.toml:2: write `answers = [\"…\", \"…\"]`, one string per box (invalid string)",
            Reason::Other,
        ),
        ("cannot read answers.toml: denied", Reason::Other),
        ("../x.txt is outside the working folder", Reason::Other),
        ("/etc/passwd must be a relative path", Reason::Other),
        ("link/x.txt passes through a symbolic link", Reason::Other),
        ("x.txt could not be checked: denied", Reason::Other),
        (
            "the check script printed more than 1 MiB, so its output was cut short — does it print in a loop?",
            Reason::Other,
        ),
        (BAD_EXPECTED, Reason::Other),
        (
            "this lesson's check lists 2 column names for 3 result columns; the author needs to fix `columns`",
            Reason::Other,
        ),
        ("couldn't open the SQL engine: out of memory", Reason::Other),
        // A nested aggregate (no WHERE, so no nudge) isn't "aggregate in WHERE".
        (
            "your query failed: misuse of aggregate function COUNT()",
            Reason::SqlError(SqlClass::Other),
        ),
        (
            "your query failed: misuse of aggregate: COUNT() — aggregates go in HAVING, not WHERE",
            Reason::SqlError(SqlClass::AggregateInWhere),
        ),
        (
            "practice.txt couldn't be read: stream did not contain valid UTF-8",
            Reason::NotText,
        ),
    ];
    for &(s, reason) in cases {
        assert_eq!(bucket(s, &[]), (None, reason), "{s:?}");
    }
}

/// The choice check's messages (Phase 11): no pick is NoAnswer; a wrong
/// set, with or without its hint, and a pick that isn't an option are
/// WrongAnswer, never Other.
#[test]
fn choice_shapes() {
    let cases: &[(&str, Reason)] = &[
        ("pick an answer first", Reason::NoAnswer),
        ("that isn't right", Reason::WrongAnswer),
        ("that isn't right — x", Reason::WrongAnswer),
        ("that isn't one of the options", Reason::WrongAnswer),
    ];
    for &(s, reason) in cases {
        assert_eq!(bucket(s, &[]), (None, reason), "{s:?}");
    }
    let goals = ["Item 1"];
    assert_eq!(
        bucket("Item 1: that isn't right — x", &goals),
        (Some(GoalLabel(0)), Reason::WrongAnswer)
    );
}

/// Learner text of any shape inside a known message never changes the
/// bucket's anchor: the prefix decides, then the suffix.
#[test]
fn learner_text_cannot_move_a_bucket() {
    let tricky = [
        (
            "you answered \"x line 1 should be \"a\" but is \"b\"\", which isn't right",
            Reason::WrongAnswer,
        ),
        (
            "you answered \"a\nb\", which isn't right — the hint",
            Reason::WrongAnswer,
        ),
        (
            "the check script crashed: query returned 1 rows, expected 2",
            Reason::Crashed,
        ),
        ("unexpected row (1, '); DROP')", Reason::ExtraRows),
        (
            "practice.txt line 2 should be \"a\" but is \"\" but is \"z\"",
            Reason::LineDiffers,
        ),
        // An SQL class comes from SQLite's fixed words, not the quote.
        (
            "your query failed: unrecognized token: \"'x: syntax error\"",
            Reason::SqlError(SqlClass::Other),
        ),
        (
            "your query failed: near \"no such table: \": syntax error",
            Reason::SqlError(SqlClass::SyntaxError),
        ),
        // A shape with something after it is not that shape.
        ("you answered \"a\", which isn't right!", Reason::Other),
        ("1 expected row is missing — and more", Reason::Other),
    ];
    for (s, reason) in tricky {
        assert_eq!(bucket(s, &[]), (None, reason), "{s:?}");
    }
}

/// A goal prefix is split off only when it is one of the lesson's goals;
/// the longest matching goal wins; anything else is no goal (fail closed).
#[test]
fn goal_prefix_is_split_only_when_verified() {
    let goals = ["Totals", "Totals: by day"];
    assert_eq!(
        bucket("Totals: unexpected row (1)", &goals),
        (Some(GoalLabel(0)), Reason::ExtraRows)
    );
    assert_eq!(
        bucket("Totals: by day: 1 expected row is missing", &goals),
        (Some(GoalLabel(1)), Reason::RowsMissing)
    );
    assert_eq!(
        bucket("Goal X: unexpected row (1)", &goals),
        (None, Reason::Other)
    );
    assert_eq!(
        bucket("Goal X: unexpected row (1)", &[]),
        (None, Reason::Other)
    );
    assert_eq!(
        bucket("totals: unexpected row (1)", &goals),
        (None, Reason::Other)
    );
    assert_eq!(
        bucket("Totals: your query failed: no such table: zebra", &goals),
        (Some(GoalLabel(0)), Reason::SqlError(SqlClass::NoSuchTable))
    );
    // A verified goal with an unknown rest: the goal, then Other.
    assert_eq!(
        bucket("Totals: ZEBRA", &goals),
        (Some(GoalLabel(0)), Reason::Other)
    );
}

/// With a lesson goal `First`, `First: unexpected row (1)` is labelled
/// under that goal, using the lesson's own text.
#[test]
fn verified_goal_prefix_is_kept() {
    let mut fx = Fx::new();
    fx.learner("ana");
    failed(
        &mut fx,
        "ana",
        "L3",
        json!(["First: unexpected row (1)"]),
        DAY,
    );
    let f = fx.facts();
    assert_eq!(
        reason_labels(&f, "L3"),
        [("First: Extra or wrong rows".to_string(), 1, 1)]
    );
}

/// The SQL error's class is kept; its quoted part is not.
#[test]
fn sql_errors_keep_the_class_only() {
    let mut fx = Fx::new();
    fx.learner("ana");
    failed(
        &mut fx,
        "ana",
        "L1",
        json!(["your query failed: no such column: zebra"]),
        2 * DAY,
    );
    failed(
        &mut fx,
        "ana",
        "L1",
        json!([
            "your query failed: misuse of aggregate: COUNT() — aggregates go in HAVING, not WHERE"
        ]),
        DAY,
    );
    let f = fx.facts();
    assert_eq!(
        reason_labels(&f, "L1"),
        [
            ("SQL error: no such column".to_string(), 1, 1),
            ("SQL: aggregate in WHERE".to_string(), 1, 1),
        ]
    );
    let all = serde_json::to_string(&f).unwrap()
        + &serde_json::to_string(&lesson_view(&f, DEMO, "L1", &Filter::default())).unwrap();
    assert!(!all.contains("zebra"), "{all}");
    assert!(!all.contains("COUNT"), "{all}");
}

/// Ruling S2: one count per failed attempt per (goal, reason), however
/// many of its strings land there; `people` is distinct people.
#[test]
fn each_attempt_counts_once_per_bucket() {
    let mut fx = Fx::new();
    fx.learner("ana");
    fx.learner("bo");
    failed(
        &mut fx,
        "ana",
        "L1",
        json!([
            "unexpected row (1)",
            "unexpected row (2)",
            "unexpected row (3)",
            "2 expected rows are missing"
        ]),
        3 * DAY,
    );
    failed(&mut fx, "ana", "L1", json!(["unexpected row (4)"]), 2 * DAY);
    failed(&mut fx, "bo", "L1", json!(["unexpected row (5)"]), DAY);
    let f = fx.facts();
    let ana = &f
        .people
        .iter()
        .find(|p| p.username == "ana")
        .unwrap()
        .courses[DEMO]
        .lessons["L1"];
    let want: BTreeMap<(Option<GoalLabel>, Reason), u32> = [
        ((None, Reason::ExtraRows), 2),
        ((None, Reason::RowsMissing), 1),
    ]
    .into_iter()
    .collect();
    assert_eq!(ana.reasons, want);
    assert_eq!(
        reason_labels(&f, "L1"),
        [
            ("Extra or wrong rows".to_string(), 3, 2),
            ("Rows missing".to_string(), 1, 1),
        ]
    );
}

/// Blank, fault and passing attempts carry no reasons even with messages;
/// a failure that isn't a string is Other; one at another revision isn't
/// counted.
#[test]
fn only_counted_failed_attempts_are_bucketed() {
    let mut fx = Fx::new();
    fx.learner("ana");
    let base = |blank: bool, fault: bool, passed: bool| {
        json!({"passed": passed, "right": 0, "of": 1, "optional_met": 0,
               "blank": blank, "fault": fault,
               "failures": ["unexpected row (1)"]})
    };
    fx.event(
        "ana",
        "L1",
        EventKind::Attempt,
        base(true, false, false),
        5 * DAY,
    );
    fx.event(
        "ana",
        "L1",
        EventKind::Attempt,
        base(false, true, false),
        4 * DAY,
    );
    fx.event(
        "ana",
        "L1",
        EventKind::Attempt,
        base(false, false, true),
        3 * DAY,
    );
    let mut other_rev = base(false, false, false);
    other_rev["revision"] = json!(9);
    fx.event("ana", "L1", EventKind::Attempt, other_rev, 2 * DAY);
    failed(&mut fx, "ana", "L1", json!([7, {"x": ZEBRA}]), DAY);
    // The fixture's own failed attempt elsewhere doesn't reach L1.
    fx.attempt("ana", "L2", Fail, DAY);
    let f = fx.facts();
    assert_eq!(
        reason_labels(&f, "L1"),
        [("Other (check message)".to_string(), 1, 1)]
    );
    assert!(!serde_json::to_string(&f).unwrap().contains("ZEBRA"));
}

/// Example 8, the pure half: the sentinel learner text reaches no Facts
/// and no view, and the reasons are exactly the five labels.
#[test]
fn ex8_no_answer_leaks() {
    let mut fx = Fx::new();
    fx.learner("ana");
    fx.learner("bo");
    let z = ZEBRA;
    // As the checks word them (see `real_checks` below), with the
    // sentinel where the learner's text goes.
    failed(
        &mut fx,
        "ana",
        "L1",
        json!([format!("you answered \"{z}\", which isn't right")]),
        9 * DAY,
    );
    failed(
        &mut fx,
        "ana",
        "L1",
        json!([format!(
            "practice.txt line 1 should be \"red\" but is \"{z}\""
        )]),
        8 * DAY,
    );
    failed(
        &mut fx,
        "ana",
        "L1",
        json!([format!("unexpected row (1, '{z}')")]),
        7 * DAY,
    );
    failed(
        &mut fx,
        "bo",
        "L1",
        json!([format!("the check script crashed: ValueError: {z}")]),
        6 * DAY,
    );
    // Synced events: free text, and an invented goal.
    failed(&mut fx, "bo", "L1", json!([z]), 5 * DAY);
    failed(
        &mut fx,
        "bo",
        "L1",
        json!([format!("Goal X: {z}")]),
        4 * DAY,
    );
    // S19: the sentinel in a synced event's ids, version and device.
    let id = fx.id_of("bo");
    for (module_id, lesson_id) in [
        (z.to_string(), format!("{z}/L1")),
        (DEMO.into(), format!("{DEMO}/L1")),
    ] {
        fx.events.push(Event {
            event_id: format!("{z}-ev-{module_id}"),
            learner_id: id.clone(),
            device_id: z.into(),
            module_id,
            module_version: z.into(),
            lesson_id,
            kind: EventKind::Attempt,
            detail: json!({"passed": false, "right": 0, "of": 1, "optional_met": 0,
                           "blank": false, "fault": false, "failures": [z]}),
            at: NOW - 3 * DAY,
        });
    }
    let f = fx.facts();
    let filter = Filter::default();
    let course = Filter {
        course: Some(DEMO.into()),
        ..Filter::default()
    };
    let out = [
        serde_json::to_string(&f).unwrap(),
        serde_json::to_string(&courses_view(&f, &filter)).unwrap(),
        serde_json::to_string(&funnel_view(&f, DEMO, &filter)).unwrap(),
        serde_json::to_string(&lesson_view(&f, DEMO, "L1", &filter)).unwrap(),
        serde_json::to_string(&people_view(&f, &filter)).unwrap(),
        serde_json::to_string(&people_view(&f, &course)).unwrap(),
    ];
    for s in &out {
        assert!(!s.contains("ZEBRA"), "{s}");
        assert!(!s.contains("Goal X"), "{s}");
    }
    let mut labels: Vec<String> = reason_labels(&f, "L1").into_iter().map(|r| r.0).collect();
    labels.sort();
    assert_eq!(
        labels,
        [
            "A line differs from the expected file",
            "Code crashed",
            "Extra or wrong rows",
            "Other (check message)",
            "Wrong answer",
        ]
    );
}

/// The real check functions' messages, each in its named bucket: the
/// drift alarm. Every known shape is pinned here, so a reworded message
/// fails this test instead of falling silently into Other.
#[cfg(feature = "local")]
mod real_checks {
    use std::fs;
    use std::path::PathBuf;

    use tempfile::TempDir;
    use trainer::check::answer::check_answer;
    use trainer::check::command::{interpret, ProcessOutput};
    use trainer::check::files::{check_file_contains, check_file_equals};
    use trainer::check::{run_check, CheckContext, CheckOutcome, CheckSpec, MatchMode};
    use trainer::insights::reasons::bucket;
    use trainer::insights::{GoalLabel, Reason, SqlClass};

    const SEED: &str = "CREATE TABLE t(id INTEGER, name TEXT, price REAL);\n\
        INSERT INTO t VALUES (1,'bun',2.5),(2,'loaf',NULL),(3,'pie',4.0);\n";

    struct Dirs {
        _tmp: TempDir,
        module: PathBuf,
        lesson: PathBuf,
        work: PathBuf,
    }

    fn dirs() -> Dirs {
        let tmp = TempDir::new().unwrap();
        let module = tmp.path().join("mod");
        let lesson = module.join("lessons/one");
        let work = tmp.path().join("work");
        fs::create_dir_all(&lesson).unwrap();
        fs::create_dir_all(&work).unwrap();
        fs::write(lesson.join("seed.sql"), SEED).unwrap();
        Dirs {
            _tmp: tmp,
            module,
            lesson,
            work,
        }
    }

    fn ctx(d: &Dirs) -> CheckContext<'_> {
        CheckContext {
            module_dir: &d.module,
            lesson_dir: &d.lesson,
            work_dir: &d.work,
            answer: None,
            answers: None,
            nvim_lesson: false,
            exec: trainer::check::exec::default_exec(),
        }
    }

    fn spec(toml_text: &str) -> CheckSpec {
        toml::from_str(toml_text).unwrap()
    }

    /// `sql_rows` on `query` against `expected` (TOML), plus `extra` keys.
    fn sql(d: &Dirs, query: &str, expected: &str, extra: &str) -> CheckOutcome {
        fs::write(d.work.join("query.sql"), query).unwrap();
        run_check(
            &spec(&format!(
                "type = \"sql_rows\"\nseed = \"seed.sql\"\nquery = \"query.sql\"\n\
                 expected = {expected}\n{extra}\n"
            )),
            &ctx(d),
        )
    }

    /// `sql_rows` on the query file as it stands.
    fn sql_file(d: &Dirs, expected: &str) -> CheckOutcome {
        run_check(
            &spec(&format!(
                "type = \"sql_rows\"\nseed = \"seed.sql\"\nquery = \"query.sql\"\nexpected = {expected}\n"
            )),
            &ctx(d),
        )
    }

    /// Asserts `o` failed and that its failures bucket exactly as `want`.
    fn lands(what: &str, o: &CheckOutcome, want: &[Reason]) {
        assert!(!o.passed, "{what} should fail");
        let got: Vec<Reason> = o.failures.iter().map(|f| bucket(f, &[]).1).collect();
        assert_eq!(got, want, "{what}: {:?}", o.failures);
    }

    fn process(stdout: &str, stderr: &str, exit: Option<i32>, timed_out: bool) -> ProcessOutput {
        ProcessOutput {
            stdout: stdout.into(),
            stderr: stderr.into(),
            exit_code: exit,
            timed_out,
            truncated: false,
            output_lost: false,
        }
    }

    #[test]
    fn shapes_come_from_the_real_checks() {
        use Reason::*;
        // Answers.
        let e = MatchMode::Exact;
        lands(
            "wrong",
            &check_answer("red", e, None, Some("ZEBRA")),
            &[WrongAnswer],
        );
        lands(
            "wrong + hint",
            &check_answer("red", e, Some("a colour"), Some("ZEBRA")),
            &[WrongAnswer],
        );
        lands(
            "empty",
            &check_answer("red", e, None, Some("  ")),
            &[NoAnswer],
        );

        // A setup lesson's tool check, on pasted output.
        let tool = spec(
            "type = \"tool\"\nname = \"Neovim\"\ncommand = [\"nvim\", \"--version\"]\nversion = 'NVIM v(\\d+\\.\\d+\\.\\d+)'\nmin_version = \"0.10\"\n",
        );
        lands(
            "tool too old",
            &trainer::check::tool::check_tool_output(&tool, "NVIM v0.9.5 ZEBRA"),
            &[WrongAnswer],
        );
        lands(
            "tool no version",
            &trainer::check::tool::check_tool_output(&tool, "ZEBRA: command not found"),
            &[NoAnswer],
        );

        // Files.
        let d = dirs();
        let c = ctx(&d);
        lands(
            "missing file",
            &check_file_equals(&c, "practice.txt", "a\n"),
            &[FileMissing],
        );
        fs::write(d.work.join("practice.txt"), "a\nZEBRA\n").unwrap();
        lands(
            "changed line",
            &check_file_equals(&c, "practice.txt", "a\nb\n"),
            &[LineDiffers],
        );
        lands(
            "extra line",
            &check_file_equals(&c, "practice.txt", "a\n"),
            &[LineCount],
        );
        lands(
            "contains",
            &check_file_contains(&c, "practice.txt", &["needle".into(), "other".into()]),
            &[TextMissing, TextMissing],
        );
        fs::write(d.work.join("practice.txt"), [0xff, 0xfe, 0x00]).unwrap();
        lands(
            "not text",
            &check_file_equals(&c, "practice.txt", "a\n"),
            &[NotText],
        );

        // sql_rows, natively.
        let rows = r#"[[1,"bun"],[2,"loaf"],[3,"pie"]]"#;
        let q = "SELECT id, name FROM t";
        lands(
            "unexpected + missing",
            &sql(&d, "SELECT id, 'ZEBRA' FROM t WHERE id = 1 UNION ALL SELECT id, name FROM t WHERE id > 1", rows, ""),
            &[ExtraRows, RowsMissing],
        );
        lands(
            "fewer rows",
            &sql(&d, "SELECT id, name FROM t WHERE id < 3", rows, ""),
            &[RowCount],
        );
        lands(
            "ordered",
            &sql(
                &d,
                "SELECT id, name FROM t ORDER BY id DESC",
                rows,
                "ordered = true",
            ),
            &[RowOrder],
        );
        lands(
            "column order",
            &sql(&d, "SELECT name, id FROM t", rows, ""),
            &[ColumnOrder],
        );
        lands(
            "column count",
            &sql(&d, "SELECT id AS ZEBRA FROM t", rows, ""),
            &[ColumnCount],
        );
        lands(
            "column count, one column wanted",
            &sql(&d, q, "[[1],[2],[3]]", "columns = [\"id\"]"),
            &[ColumnCount],
        );
        lands(
            "column names",
            &sql(
                &d,
                "SELECT id AS ZEBRA, name FROM t",
                rows,
                "columns = [\"id\", \"name\"]",
            ),
            &[ColumnNames],
        );
        lands(
            "row count + WHERE",
            &sql(&d, q, r#"[[1,"bun"]]"#, "where_hint = true"),
            &[RowCount],
        );
        lands(
            "row count, fewer",
            &sql(
                &d,
                "SELECT id, name FROM t WHERE id = 1",
                r#"[[1,"bun"],[2,"loaf"]]"#,
                "where_hint = true",
            ),
            &[RowCount],
        );
        lands(
            "text NULL",
            &sql(
                &d,
                "SELECT id, COALESCE(price, 'NULL') FROM t",
                r#"[[1,2.5],[2,{null = true}],[3,4.0]]"#,
                "",
            ),
            &[ExtraRows, RowsMissing, TextNull],
        );
        lands("blank query", &sql(&d, "  \n", rows, ""), &[NoAnswer]);
        lands(
            "too many rows",
            &sql(
                &d,
                "WITH RECURSIVE n(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM n WHERE x < 10001) SELECT x, x FROM n",
                rows,
                "",
            ),
            &[RowCount],
        );
        let classes = [
            ("SELECT ZEBRA FROM t", SqlClass::NoSuchColumn),
            ("SELECT * FROM ZEBRA", SqlClass::NoSuchTable),
            ("SELECT ZEBRA(id), name FROM t", SqlClass::NoSuchFunction),
            ("SELEC ZEBRA", SqlClass::SyntaxError),
            (
                "SELECT id, name FROM t a JOIN t b",
                SqlClass::AmbiguousColumn,
            ),
            (
                "SELECT id, name FROM t WHERE COUNT(*) > 1",
                SqlClass::AggregateInWhere,
            ),
            ("SELECT SUM(COUNT(*)), 1 FROM t", SqlClass::Other),
            ("SELECT id, name FROM t WHERE (", SqlClass::IncompleteInput),
            (
                "SELECT id, name FROM t WHERE name = 'ZEBRA",
                SqlClass::Other,
            ),
        ];
        for (query, class) in classes {
            lands(query, &sql(&d, query, rows, ""), &[SqlError(class)]);
        }
        fs::remove_file(d.work.join("query.sql")).unwrap();
        let o = run_check(
            &spec(&format!(
                "type = \"sql_rows\"\nseed = \"seed.sql\"\nquery = \"query.sql\"\nexpected = {rows}\n"
            )),
            &c,
        );
        lands("no query file", &o, &[FileMissing]);
        fs::write(d.work.join("query.sql"), [0xff, 0xfe, 0x00]).unwrap();
        lands("query not UTF-8", &sql_file(&d, rows), &[NotText]);

        // interpret: a crash, a timeout, author fail lines.
        lands(
            "crash",
            &interpret(
                &process("", "Traceback\nValueError: ZEBRA\n", Some(1), false),
                5,
                &c,
            ),
            &[Crashed],
        );
        lands(
            "timeout",
            &interpret(&process("", "", None, true), 5, &c),
            &[TimedOut],
        );
        lands(
            "author fail lines",
            &interpret(
                &process(
                    "{\"fail\": \"ZEBRA is wrong\"}\n{\"fail\" ZEBRA\n",
                    "",
                    Some(0),
                    false,
                ),
                5,
                &c,
            ),
            &[Other, Other],
        );
    }

    /// A criteria check prefixes its required goals' names; the prefix is
    /// verified against the goals and the rest bucketed.
    #[test]
    fn goal_prefixes_come_from_goals_outcome() {
        let d = dirs();
        fs::write(
            d.work.join("query.sql"),
            "SELECT id, 'ZEBRA' FROM t WHERE id = 1",
        )
        .unwrap();
        fs::write(d.work.join("practice.txt"), "ZEBRA\n").unwrap();
        let o = run_check(
            &spec(
                "type = \"criteria\"\n\n\
                 [[items]]\nname = \"Totals\"\n[items.check]\ntype = \"sql_rows\"\nseed = \"seed.sql\"\n\
                 query = \"query.sql\"\nexpected = [[1, \"bun\"]]\n\n\
                 [[items]]\nname = \"Notes\"\n[items.check]\ntype = \"file_equals\"\n\
                 file = \"practice.txt\"\nexpected = \"done\\n\"\n",
            ),
            &ctx(&d),
        );
        assert!(!o.passed);
        let goals = ["Totals", "Notes"];
        let got: Vec<_> = o.failures.iter().map(|f| bucket(f, &goals)).collect();
        assert_eq!(
            got,
            [
                (Some(GoalLabel(0)), Reason::ExtraRows),
                (Some(GoalLabel(0)), Reason::RowsMissing),
                (Some(GoalLabel(1)), Reason::LineDiffers),
            ],
            "{:?}",
            o.failures
        );
        // Unverified, the same strings have no goal and no known shape.
        for f in &o.failures {
            assert_eq!(bucket(f, &[]), (None, Reason::Other), "{f}");
        }
    }
}
