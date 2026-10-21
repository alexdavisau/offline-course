#![cfg(feature = "local")]

use std::fs;
use std::path::Path;
use tempfile::TempDir;
use trainer::check::{run_check, CheckContext, CheckSpec};

const SEED: &str = "CREATE TABLE t(id INTEGER, name TEXT, price REAL);\n\
INSERT INTO t VALUES (1,'bun',2.5),(2,'loaf',NULL),(3,'pie',4.0);\n";

struct Fx {
    _tmp: TempDir,
    module: std::path::PathBuf,
    lesson: std::path::PathBuf,
    work: std::path::PathBuf,
}

fn fx() -> Fx {
    let tmp = TempDir::new().unwrap();
    let module = tmp.path().join("mod");
    let lesson = module.join("lessons/one");
    let work = tmp.path().join("work");
    fs::create_dir_all(&lesson).unwrap();
    fs::create_dir_all(module.join("_shared")).unwrap();
    fs::create_dir_all(&work).unwrap();
    fs::write(module.join("_shared/bakery.sql"), SEED).unwrap();
    fs::write(tmp.path().join("outside.sql"), SEED).unwrap();
    Fx {
        _tmp: tmp,
        module,
        lesson,
        work,
    }
}

fn run(
    f: &Fx,
    seed: &str,
    sql: &str,
    expected: &str,
    ordered: bool,
) -> trainer::check::CheckOutcome {
    run_with(f, seed, sql, expected, ordered, "")
}

fn run_with(
    f: &Fx,
    seed: &str,
    sql: &str,
    expected: &str,
    ordered: bool,
    extra: &str,
) -> trainer::check::CheckOutcome {
    fs::write(f.work.join("query.sql"), sql).unwrap();
    let spec: CheckSpec = toml::from_str(&format!(
        "type = \"sql_rows\"\nseed = {seed:?}\nquery = \"query.sql\"\nexpected = {expected}\nordered = {ordered}\n{extra}\n"
    ))
    .unwrap();
    let ctx = CheckContext {
        module_dir: &f.module,
        lesson_dir: &f.lesson,
        work_dir: &f.work,
        answer: None,
        answers: None,
        nvim_lesson: false,
        exec: trainer::check::exec::default_exec(),
    };
    run_check(&spec, &ctx)
}

const SEED_REL: &str = "../../_shared/bakery.sql";

#[test]
fn unordered_match() {
    let f = fx();
    let o = run(
        &f,
        SEED_REL,
        "SELECT id, name FROM t ORDER BY id DESC",
        r#"[[1,"bun"],[2,"loaf"],[3,"pie"]]"#,
        false,
    );
    assert!(o.passed, "{:?}", o.failures);
    let o = run(
        &f,
        SEED_REL,
        "SELECT id, name FROM t",
        r#"[[1,"bun"],[2,"loaf"],[4,"cake"]]"#,
        false,
    );
    assert!(!o.passed);
    assert!(
        o.failures
            .contains(&"1 expected row is missing".to_string()),
        "{:?}",
        o.failures
    );
    assert!(
        o.failures.iter().all(|m| !m.contains("cake")),
        "an expected row leaked: {:?}",
        o.failures
    );
    assert!(
        o.failures.contains(&"unexpected row (3, pie)".to_string()),
        "{:?}",
        o.failures
    );
}

#[test]
fn ordered_mismatch_reports_row() {
    let f = fx();
    let o = run(
        &f,
        SEED_REL,
        "SELECT id FROM t ORDER BY id DESC",
        "[[1],[2],[3]]",
        true,
    );
    assert!(!o.passed);
    assert_eq!(
        o.failures,
        vec![
            "row 1 is (3), which isn't the row that belongs there — check the ORDER BY and the values"
                .to_string()
        ]
    );
    assert!(o.failures.iter().all(|m| !m.contains("(1)")));
}

#[test]
fn unordered_mismatch_counts_several_missing_rows() {
    let f = fx();
    let o = run(&f, SEED_REL, "SELECT id FROM t", "[[1],[7],[8]]", false);
    assert!(!o.passed);
    assert!(
        o.failures
            .contains(&"2 expected rows are missing".to_string()),
        "{:?}",
        o.failures
    );
    assert!(
        o.failures
            .iter()
            .all(|m| !m.contains('7') && !m.contains('8')),
        "{:?}",
        o.failures
    );
}

#[test]
fn single_wrong_value_never_shows_the_answer() {
    let f = fx();
    let o = run(&f, SEED_REL, "SELECT 21", "[[20]]", false);
    assert!(!o.passed);
    assert!(
        o.failures.iter().all(|m| !m.contains("20")),
        "the answer leaked: {:?}",
        o.failures
    );
    let o = run(&f, SEED_REL, "SELECT 21", "[[20]]", true);
    assert!(!o.passed);
    assert!(
        o.failures.iter().all(|m| !m.contains("20")),
        "the answer leaked (ordered): {:?}",
        o.failures
    );
}

#[test]
fn too_many_rows_hint_only_when_opted_in() {
    let f = fx();
    let o = run(&f, SEED_REL, "SELECT id FROM t", "[[1]]", false);
    assert_eq!(
        o.failures,
        vec!["query returned 3 rows, expected 1".to_string()]
    );
    let o = run_with(
        &f,
        SEED_REL,
        "SELECT id FROM t",
        "[[1]]",
        false,
        "where_hint = true",
    );
    assert_eq!(
        o.failures,
        vec!["query returned 3 rows, expected 1 — did you forget the WHERE clause?".to_string()]
    );
    let o = run(
        &f,
        SEED_REL,
        "SELECT id FROM t WHERE id = 1",
        "[[1],[2]]",
        false,
    );
    assert_eq!(
        o.failures,
        vec!["query returned 1 rows, expected 2".to_string()]
    );
}

#[test]
fn null_handling() {
    let f = fx();
    let o = run(
        &f,
        SEED_REL,
        "SELECT name, price FROM t ORDER BY id",
        r#"[["bun",2.5],["loaf","NULL"],["pie",4.0]]"#,
        true,
    );
    // 4.0 renders as "4" from SQLite and "4" from TOML, so they agree.
    assert!(o.passed, "{:?}", o.failures);
}

#[test]
fn sql_error_is_one_line() {
    let f = fx();
    let o = run(&f, SEED_REL, "SELEKT 1", "[[1]]", false);
    assert!(!o.passed);
    assert_eq!(o.failures.len(), 1);
    assert!(
        o.failures[0].starts_with("your query failed: "),
        "{:?}",
        o.failures
    );
    assert!(!o.failures[0].contains('\n'));
}

#[test]
fn sql_error_does_not_echo_the_query() {
    let f = fx();
    let sql = "SELECT name\nFROM t\nWHERE nosuch = 1";
    let o = run(&f, SEED_REL, sql, "[[1]]", false);
    assert_eq!(
        o.failures,
        vec!["your query failed: no such column: nosuch"]
    );
}

#[test]
fn aggregate_in_where_says_use_having() {
    let f = fx();
    let o = run(
        &f,
        SEED_REL,
        "SELECT name, COUNT(*) FROM t WHERE COUNT(*) > 1 GROUP BY name",
        "[[1]]",
        false,
    );
    assert_eq!(
        o.failures,
        vec![
            "your query failed: misuse of aggregate: COUNT() — aggregates go in HAVING, not WHERE"
        ]
    );
}

/// SQLite says "misuse of aggregate" for a nested aggregate too; with no
/// WHERE in the query, the HAVING nudge would be wrong.
#[test]
fn nested_aggregate_gets_no_having_nudge() {
    let f = fx();
    for sql in [
        "SELECT SUM(COUNT(*)) FROM t GROUP BY name",
        "-- where does this go?\nSELECT SUM(COUNT(*)) FROM t GROUP BY name",
    ] {
        let o = run(&f, SEED_REL, sql, "[[1]]", false);
        assert_eq!(o.failures.len(), 1, "{sql}");
        let msg = &o.failures[0];
        assert!(
            msg.starts_with("your query failed: misuse of aggregate"),
            "{msg}"
        );
        assert!(!msg.contains("HAVING"), "{sql}: {msg}");
    }
}

#[test]
fn empty_or_comment_only_query_says_write_one() {
    let f = fx();
    for q in [
        "  \n",
        "",
        "-- your query here\n",
        "/* nothing\n yet */",
        "-- a\n/* b */ ;\n",
        "-- it's not a query\n",
    ] {
        let o = run(&f, SEED_REL, q, "[[1]]", false);
        assert_eq!(o.failures, vec!["write a query first".to_string()], "{q:?}");
    }
    // A real query after a comment still runs.
    let o = run(&f, SEED_REL, "-- go\nSELECT 1", "[[1]]", false);
    assert!(o.passed, "{:?}", o.failures);
}

#[test]
fn column_order_any_matches_permutations() {
    let f = fx();
    let want = r#"[["bun",1],["loaf",2],["pie",3]]"#;
    let q = "SELECT id, name FROM t";
    // Default is exact: swapped columns fail.
    let o = run(&f, SEED_REL, q, want, false);
    assert!(!o.passed);
    let o = run_with(&f, SEED_REL, q, want, false, "column_order = \"any\"");
    assert!(o.passed, "{:?}", o.failures);
    // Ordered still applies after permuting.
    let o = run_with(
        &f,
        SEED_REL,
        "SELECT id, name FROM t ORDER BY id",
        want,
        true,
        "column_order = \"any\"",
    );
    assert!(o.passed, "{:?}", o.failures);
    let o = run_with(
        &f,
        SEED_REL,
        "SELECT id, name FROM t ORDER BY id DESC",
        want,
        true,
        "column_order = \"any\"",
    );
    assert!(!o.passed);
    // Wrong values are still wrong, even permuted.
    let o = run_with(
        &f,
        SEED_REL,
        "SELECT id, name FROM t WHERE id < 3",
        want,
        false,
        "column_order = \"any\"",
    );
    assert!(!o.passed);
}

#[test]
fn column_count_mismatch_is_one_readable_message() {
    let f = fx();
    for extra in ["", "column_order = \"any\""] {
        let o = run_with(
            &f,
            SEED_REL,
            "SELECT id, name, price AS cost FROM t",
            r#"[["bun",1],["loaf",2],["pie",3]]"#,
            false,
            extra,
        );
        assert_eq!(
            o.failures,
            vec!["your query returns 3 columns (id, name, cost); the answer has 2 columns. Check which columns you chose".to_string()],
            "{extra}"
        );
    }
    let o = run(
        &f,
        SEED_REL,
        "SELECT id FROM t",
        "[[1,2],[2,3],[3,4]]",
        false,
    );
    assert_eq!(
        o.failures,
        vec!["your query returns 1 column (id); the answer has 2 columns. Check which columns you chose".to_string()]
    );
}

#[test]
fn new_keys_are_validated() {
    let bad = "type = \"sql_rows\"\nseed = \"s.sql\"\nquery = \"q.sql\"\nexpected = []\n";
    assert!(toml::from_str::<CheckSpec>(&format!(
        "{bad}column_order = \"any\"\nwhere_hint = true\n"
    ))
    .is_ok());
    assert!(toml::from_str::<CheckSpec>(&format!("{bad}column_ordr = \"any\"\n")).is_err());
    assert!(toml::from_str::<CheckSpec>(&format!("{bad}column_order = \"sideways\"\n")).is_err());
}

#[test]
fn seed_outside_module_rejected() {
    let f = fx();
    let o = run(&f, "../../../outside.sql", "SELECT 1", "[[1]]", false);
    assert!(!o.passed);
    assert_eq!(o.failures.len(), 1);
    let o = run(&f, "/etc/passwd", "SELECT 1", "[[1]]", false);
    assert!(!o.passed);
}

#[test]
fn seed_never_modified() {
    let f = fx();
    let o = run(&f, SEED_REL, "DROP TABLE t", "[]", false);
    assert!(o.passed, "{:?}", o.failures);
    let o = run(&f, SEED_REL, "SELECT COUNT(*) FROM t", "[[3]]", false);
    assert!(o.passed, "{:?}", o.failures);
    assert_eq!(
        fs::read_to_string(f.module.join("_shared/bakery.sql")).unwrap(),
        SEED
    );
    let _ = Path::new("");
}

#[test]
fn columns_check_header_names() {
    let f = fx();
    let want = r#"[["bun",1],["loaf",2],["pie",3]]"#;
    let cols = "columns = [\"name\", \"ID\"]";
    // Right names, right order, case-insensitive.
    let o = run_with(&f, SEED_REL, "SELECT name, id FROM t", want, false, cols);
    assert!(o.passed, "{:?}", o.failures);
    // Right values but unaliased header names fail with the alias message.
    let o = run_with(
        &f,
        SEED_REL,
        "SELECT name, id AS num FROM t",
        want,
        false,
        cols,
    );
    assert_eq!(
        o.failures,
        vec!["your columns are named (name, num); the question asks for (name, ID). Check your aliases (AS ...)".to_string()]
    );
    // Swapped order fails when exact, passes with any.
    let o = run_with(&f, SEED_REL, "SELECT id, name FROM t", want, false, cols);
    assert!(!o.passed);
    let any = format!("{cols}\ncolumn_order = \"any\"");
    let o = run_with(&f, SEED_REL, "SELECT id, name FROM t", want, false, &any);
    assert!(o.passed, "{:?}", o.failures);
    // Wrong count names the answer's columns.
    let o = run_with(&f, SEED_REL, "SELECT id FROM t", want, false, cols);
    assert_eq!(
        o.failures,
        vec!["your query returns 1 column (id); the answer has 2 columns (name, ID). Check which columns you chose".to_string()]
    );
    // Unset: headers are ignored.
    let o = run(
        &f,
        SEED_REL,
        "SELECT name AS x, id AS y FROM t",
        want,
        false,
    );
    assert!(o.passed, "{:?}", o.failures);
}

#[test]
fn columns_key_is_known() {
    let base = "type = \"sql_rows\"\nseed = \"s.sql\"\nquery = \"q.sql\"\nexpected = []\n";
    assert!(toml::from_str::<CheckSpec>(&format!("{base}columns = [\"a\", \"b\"]\n")).is_ok());
    assert!(toml::from_str::<CheckSpec>(&format!("{base}colums = [\"a\"]\n")).is_err());
}

#[test]
fn wide_any_match_is_fast_and_uncapped() {
    // 200 rows x 10 columns, learner columns reversed; also checks no column cap.
    let f = fx();
    let mut seed = String::from("CREATE TABLE w(");
    seed.push_str(
        &(0..10)
            .map(|c| format!("c{c} INTEGER"))
            .collect::<Vec<_>>()
            .join(","),
    );
    seed.push_str(");\n");
    let mut exp = Vec::new();
    for r in 0..200 {
        let vals: Vec<String> = (0..10).map(|c| ((r * 7 + c) % 5).to_string()).collect();
        seed.push_str(&format!("INSERT INTO w VALUES ({});\n", vals.join(",")));
        exp.push(format!("[{}]", vals.join(",")));
    }
    fs::write(f.module.join("_shared/w.sql"), seed).unwrap();
    let expected = format!("[{}]", exp.join(","));
    let rev = (0..10)
        .rev()
        .map(|c| format!("c{c}"))
        .collect::<Vec<_>>()
        .join(", ");
    let t = std::time::Instant::now();
    let o = run_with(
        &f,
        "../../_shared/w.sql",
        &format!("SELECT {rev} FROM w"),
        &expected,
        false,
        "column_order = \"any\"",
    );
    assert!(o.passed, "{:?}", o.failures);
    assert!(t.elapsed().as_secs() < 5, "took {:?}", t.elapsed());
}

#[test]
fn wrong_order_in_exact_mode_is_named() {
    let f = fx();
    let o = run(
        &f,
        SEED_REL,
        "SELECT id, name FROM t",
        r#"[["bun",1],["loaf",2],["pie",3]]"#,
        false,
    );
    assert_eq!(
        o.failures,
        vec![
            "right values, columns in the wrong order — check the order in your SELECT".to_string()
        ]
    );
}

#[test]
fn columns_longer_than_result_does_not_panic() {
    let f = fx();
    let o = run_with(
        &f,
        SEED_REL,
        "SELECT id, name FROM t",
        r#"[[1,"bun"]]"#,
        false,
        "columns = [\"id\", \"name\", \"extra\"]",
    );
    assert!(!o.passed);
    let spec: CheckSpec = toml::from_str(
        "type = \"sql_rows\"\nseed = \"s\"\nquery = \"q\"\nexpected = [[1,2]]\ncolumns = [\"a\"]\n",
    )
    .unwrap();
    assert_eq!(spec.problems().len(), 1, "{:?}", spec.problems());
}

// ---- adversarial column matching (bounded search) ----

fn wide(
    cols: usize,
    rows: usize,
    mk: &dyn Fn(usize, usize) -> i64,
    mk_exp: &dyn Fn(usize, usize) -> i64,
    extra: &str,
    ordered: bool,
) -> (trainer::check::CheckOutcome, std::time::Duration) {
    let f = fx();
    let names = |c: usize| format!("c{c} INTEGER");
    let mut seed = format!(
        "CREATE TABLE w({});\n",
        (0..cols).map(names).collect::<Vec<_>>().join(",")
    );
    for r in 0..rows {
        let v: Vec<String> = (0..cols).map(|c| mk(r, c).to_string()).collect();
        seed.push_str(&format!("INSERT INTO w VALUES ({});\n", v.join(",")));
    }
    fs::write(f.module.join("_shared/w.sql"), seed).unwrap();
    let exp: Vec<String> = (0..rows)
        .map(|r| {
            let v: Vec<String> = (0..cols).map(|c| mk_exp(r, c).to_string()).collect();
            format!("[{}]", v.join(","))
        })
        .collect();
    let t = std::time::Instant::now();
    let o = run_with(
        &f,
        "../../_shared/w.sql",
        "SELECT * FROM w",
        &format!("[{}]", exp.join(",")),
        ordered,
        extra,
    );
    (o, t.elapsed())
}

fn base(r: usize, _c: usize) -> i64 {
    ((r * 7) % 13) as i64
}

#[test]
fn adversarial_columns_never_hang() {
    let any = "column_order = \"any\"";
    let limit = std::time::Duration::from_secs(1);
    for n in [8usize, 10, 11] {
        // Interchangeable columns; the mismatch shows only in the last one.
        let rot = move |r: usize, c: usize| {
            if c == n - 1 {
                (((r + 1) * 7) % 13) as i64
            } else {
                base(r, c)
            }
        };
        for (extra, ordered) in [(any, false), ("", false), (any, true), ("", true)] {
            let (o, t) = wide(n, 200, &rot, &base, extra, ordered);
            assert!(!o.passed, "n={n} {extra} {ordered}");
            assert!(t < limit, "n={n} {extra} {ordered}: {t:?}");
        }
        let cw = move |r: usize, c: usize| (c == n - 1 && r == 0) as i64;
        for extra in [any, ""] {
            let (o, t) = wide(n, 200, &cw, &|_, _| 0, extra, false);
            assert!(!o.passed && t < limit, "const n={n} {extra}: {t:?}");
        }
    }
}

#[test]
fn duplicate_columns_in_any_order_still_pass() {
    let any = "column_order = \"any\"";
    // Learner columns reversed, with repeated and near-repeated columns.
    let col = |r: usize, c: usize| match c % 3 {
        0 => base(r, c),
        1 => (r % 4) as i64,
        _ => base(r, c),
    };
    let rev = |r: usize, c: usize| col(r, 9 - c);
    let (o, t) = wide(10, 200, &rev, &col, any, false);
    assert!(o.passed, "{:?}", o.failures);
    assert!(t < std::time::Duration::from_secs(1), "{t:?}");
    let (o, _) = wide(10, 200, &rev, &col, any, true);
    assert!(o.passed, "{:?}", o.failures);
}

#[test]
fn exhausted_budget_gives_the_stated_message() {
    let f = fx();
    fs::write(f.work.join("query.sql"), "SELECT id, name FROM t").unwrap();
    let expected: Vec<Vec<toml::Value>> = vec![
        vec!["bun".into(), 1.into()],
        vec!["loaf".into(), 2.into()],
        vec!["pie".into(), 3.into()],
    ];
    let ctx = CheckContext {
        module_dir: &f.module,
        lesson_dir: &f.lesson,
        work_dir: &f.work,
        answer: None,
        answers: None,
        nvim_lesson: false,
        exec: trainer::check::exec::default_exec(),
    };
    let spec = |order| trainer::check::sql::RowsSpec {
        seed: SEED_REL,
        query: "query.sql",
        expected: &expected,
        ordered: false,
        column_order: order,
        where_hint: false,
        columns: None,
    };
    use trainer::check::ColumnOrder;
    let o = trainer::check::sql::run_sql_rows_budget(spec(ColumnOrder::Any), &ctx, 1);
    assert_eq!(
        o.failures,
        vec![
            "couldn't match your columns automatically — list them in the order the question gives"
                .to_string()
        ]
    );
    // Exact-mode probe skips the "wrong order" message and shows the row failures.
    let o = trainer::check::sql::run_sql_rows_budget(spec(ColumnOrder::Exact), &ctx, 1);
    assert!(!o.passed);
    assert!(
        o.failures
            .iter()
            .all(|m| m.starts_with("unexpected row") || m.ends_with("missing")),
        "{:?}",
        o.failures
    );
}

#[test]
fn decimal_text_compares_as_a_number() {
    let f = fx();
    let pass = |sql: &str, expected: &str| {
        let o = run(&f, SEED_REL, sql, expected, false);
        assert!(o.passed, "{sql} vs {expected}: {:?}", o.failures);
    };
    pass("SELECT printf('%.1f', 20)", "[[20]]");
    pass("SELECT '20.50'", "[[20.5]]");
    pass("SELECT 20.5", r#"[["20.50"]]"#);
    pass("SELECT '0800'", r#"[["0800"]]"#);
    pass("SELECT 'abc'", r#"[["abc"]]"#);
    // Text without a decimal point stays text: a postcode keeps its leading zero.
    let o = run(&f, SEED_REL, "SELECT '0800'", "[[800]]", false);
    assert!(!o.passed);
    // Only a plain decimal: these stay text.
    for sql in [
        "SELECT '20.'",
        "SELECT '.5'",
        "SELECT '1.2.3'",
        "SELECT '+1.5'",
    ] {
        let o = run(&f, SEED_REL, sql, "[[1.5]]", false);
        assert!(!o.passed, "{sql}");
    }
}

/// No seed or query reaches a file on disk: `ATTACH` and `VACUUM INTO`
/// both fail, and nothing is created (design §3.12, "ATTACH denied").
#[test]
fn attach_and_vacuum_into_are_refused() {
    let f = fx();
    let target = f.work.parent().unwrap().join("x.db");
    let hostile = format!(
        "ATTACH '{}' AS x;\nCREATE TABLE x.t(a);\n",
        target.display()
    );
    fs::write(f.module.join("_shared/hostile.sql"), &hostile).unwrap();
    let o = run(&f, "../../_shared/hostile.sql", "SELECT 1", "[[1]]", false);
    assert!(!o.passed, "{o:?}");
    assert!(o.failures[0].contains("seed"), "{o:?}");
    assert!(!target.exists(), "the seed attached a file");

    let o = run(
        &f,
        SEED_REL,
        &hostile.replace(";\n", "; ").to_string(),
        "[[1]]",
        false,
    );
    assert!(!o.passed, "{o:?}");
    assert!(!target.exists(), "the query attached a file");

    let vacuum = format!("VACUUM INTO '{}'", target.display());
    fs::write(
        f.module.join("_shared/vacuum.sql"),
        format!("{SEED}{vacuum};\n"),
    )
    .unwrap();
    let o = run(&f, "../../_shared/vacuum.sql", "SELECT 1", "[[1]]", false);
    assert!(!o.passed, "{o:?}");
    assert!(!target.exists(), "VACUUM INTO wrote a file");

    // The ordinary path still works.
    let o = run(
        &f,
        SEED_REL,
        "SELECT id FROM t WHERE id = 1",
        "[[1]]",
        false,
    );
    assert!(o.passed, "{o:?}");
}

/// Plan 2c, Q2: the native SQL engine's hardening, shared by every `sql_rows`
/// check and SQL Run.
#[test]
fn native_sql_limits() {
    let f = fx();
    // A recursive CTE without an end stops at the deadline.
    let t = std::time::Instant::now();
    let o = run(
        &f,
        SEED_REL,
        "WITH RECURSIVE c(x) AS (SELECT 1 UNION ALL SELECT x+1 FROM c) SELECT count(*) FROM c",
        "[[1]]",
        false,
    );
    let took = t.elapsed();
    assert!(
        took >= trainer::check::sql::SQL_DEADLINE && took < trainer::check::sql::SQL_DEADLINE * 2,
        "{took:?}"
    );
    assert_eq!(o.failures.len(), 1, "{:?}", o.failures);
    assert!(
        o.failures[0].starts_with("your query took too long"),
        "{:?}",
        o.failures
    );

    // 10,001 rows hit the cap.
    let o = run(
        &f,
        SEED_REL,
        "WITH RECURSIVE c(x) AS (SELECT 1 UNION ALL SELECT x+1 FROM c LIMIT 10001) SELECT x FROM c",
        "[[1]]",
        false,
    );
    assert_eq!(
        o.failures,
        ["your query returned more than 10,000 rows — is a join missing its ON?"]
    );
    // 10,000 rows are fine (the count is then simply wrong).
    let o = run(
        &f,
        SEED_REL,
        "WITH RECURSIVE c(x) AS (SELECT 1 UNION ALL SELECT x+1 FROM c LIMIT 10000) SELECT x FROM c",
        "[[1]]",
        false,
    );
    assert_eq!(o.failures, ["query returned 10000 rows, expected 1"]);

    // A value over 1 MiB is too big.
    let o = run(
        &f,
        SEED_REL,
        "WITH RECURSIVE c(x) AS (SELECT 1 UNION ALL SELECT x+1 FROM c LIMIT 2000) SELECT group_concat(printf('%.1000c', 'x'), '') FROM c",
        "[[1]]",
        false,
    );
    assert_eq!(o.failures.len(), 1, "{:?}", o.failures);
    assert!(o.failures[0].contains("too big"), "{:?}", o.failures);

    // ATTACH still fails, so nothing reaches a file.
    let o = run(&f, SEED_REL, "ATTACH 'x.db' AS x", "[[1]]", false);
    assert_eq!(o.failures.len(), 1, "{:?}", o.failures);
    assert!(
        o.failures[0].contains("too many attached databases"),
        "{:?}",
        o.failures
    );
    assert!(!f.work.join("x.db").exists());
}

// ---------------------------------------------------------------------------
// R4: typed comparison. NULL and blobs are told apart from text; numbers and
// text keep their documented tolerances.

#[path = "support/r4_cases.rs"]
mod r4_cases;

use trainer::check::exec::SqlValue;
use trainer::check::sql::{expected_value, show_value, BAD_EXPECTED, TEXT_NULL_NUDGE};

/// The real-run repro (`verify-r4r5/zz_r4_null.rs`): the bundled
/// `02-is-null` lesson's queries, through `validate`'s own path.
const IS_NULL_SOLUTION: &str =
    "SELECT name, suburb\nFROM customers\nWHERE suburb <> 'Newtown' OR suburb IS NULL;\n";
const IS_NULL_COALESCE: &str =
    "SELECT name, COALESCE(suburb,'NULL') FROM customers WHERE suburb <> 'Newtown' OR suburb IS NULL;";
const IS_NULL_IFNULL: &str =
    "SELECT name, IFNULL(suburb, 'NULL') FROM customers WHERE IFNULL(suburb, '') <> 'Newtown';";

fn is_null_check(query: &str) -> trainer::check::CheckOutcome {
    let m = trainer::module::load_module(Path::new("modules/sql")).unwrap();
    let l = m.lessons().find(|l| l.lesson_dir == "02-is-null").unwrap();
    let d = TempDir::new().unwrap();
    fs::write(d.path().join("query.sql"), query).unwrap();
    trainer::validate::run_in_with(
        &m,
        l,
        d.path(),
        None,
        Some(&[]),
        &trainer::check::exec::NativeExec,
    )
}

#[test]
fn text_null_no_longer_matches_null() {
    let o = is_null_check(IS_NULL_SOLUTION);
    assert!(o.passed, "{:?}", o.failures);
    for q in [IS_NULL_COALESCE, IS_NULL_IFNULL] {
        let o = is_null_check(q);
        assert!(!o.passed, "{q}");
        assert_eq!(
            o.failures.iter().filter(|f| *f == TEXT_NULL_NUDGE).count(),
            1,
            "{q}: {:?}",
            o.failures
        );
        assert_eq!(o.failures.last().map(String::as_str), Some(TEXT_NULL_NUDGE));
        assert!(
            o.failures
                .iter()
                .any(|f| f == "unexpected row (Grace Kim, 'NULL')"),
            "{:?}",
            o.failures
        );
    }
    // A wrong answer with no text 'NULL' gets no nudge.
    let o = is_null_check("SELECT name, suburb FROM customers WHERE suburb <> 'Newtown';");
    assert_eq!(o.failures, vec!["query returned 14 rows, expected 16"]);
}

#[test]
fn blobs_compare_by_bytes() {
    let f = fx();
    let pass = |sql: &str, expected: &str| run(&f, SEED_REL, sql, expected, false).passed;
    assert!(pass("SELECT x'01'", r#"[[{blob = "01"}]]"#));
    assert!(!pass("SELECT x'01'", r#"[[{blob = "02"}]]"#));
    assert!(!pass("SELECT x'01'", r#"[["<blob>"]]"#));
    assert!(!pass("SELECT '<blob>'", r#"[[{blob = "01"}]]"#));
    // Two different blobs are two rows, not one row twice.
    assert!(pass(
        "SELECT x'01' UNION ALL SELECT x'02'",
        r#"[[{blob = "02"}], [{blob = "01"}]]"#
    ));
    assert!(!pass(
        "SELECT x'01' UNION ALL SELECT x'01'",
        r#"[[{blob = "02"}], [{blob = "01"}]]"#
    ));
}

#[test]
fn expected_forms() {
    let f = fx();
    let pass = |sql: &str, expected: &str| run(&f, SEED_REL, sql, expected, false).passed;
    assert!(pass("SELECT 'NULL'", r#"[[{text = "NULL"}]]"#));
    assert!(!pass("SELECT NULL", r#"[[{text = "NULL"}]]"#));
    assert!(pass("SELECT NULL", "[[{null = true}]]"));
    assert!(!pass("SELECT 'NULL'", "[[{null = true}]]"));
    assert!(pass("SELECT NULL", r#"[["NULL"]]"#));
    assert!(!pass("SELECT 'NULL'", r#"[["NULL"]]"#));
    assert_eq!(
        expected_value(&r4_cases::toml_cell("\"NULL\"")),
        Ok(SqlValue::Null)
    );
    assert_eq!(
        expected_value(&r4_cases::toml_cell("{text = \"NULL\"}")),
        Ok(SqlValue::Scalar("NULL".into()))
    );
    assert_eq!(
        expected_value(&r4_cases::toml_cell("{blob = \"00fF\"}")),
        Ok(SqlValue::Blob(vec![0, 255]))
    );
}

/// Review Focus 5, natively. The same table runs in the sandbox
/// (`tests/sandbox_sql.rs`, `typed_cells_match_native`).
#[test]
fn number_and_text_tolerances_unchanged() {
    let f = fx();
    let mut wrong = Vec::new();
    for (sql, cell, want) in r4_cases::TOLERANCES {
        let o = run(&f, SEED_REL, sql, &format!("[[{cell}]]"), false);
        if o.passed != *want {
            wrong.push(format!(
                "{sql} vs {cell}: passed={} {:?}",
                o.passed, o.failures
            ));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    // `-0.0` = `0` once SQLite has stored it: a REAL column keeps an
    // integral real as an integer, so the sign of zero is gone.
    fs::write(
        f.module.join("_shared/zero.sql"),
        "CREATE TABLE z(r REAL); INSERT INTO z VALUES (-0.0);",
    )
    .unwrap();
    let o = run(
        &f,
        "../../_shared/zero.sql",
        "SELECT r FROM z",
        "[[0]]",
        false,
    );
    assert!(o.passed, "{:?}", o.failures);
}

#[test]
fn failure_text_shows_types() {
    let f = fx();
    let o = run(
        &f,
        SEED_REL,
        "SELECT 'Ann', 'NULL'",
        r#"[["Ann", "Bob"]]"#,
        false,
    );
    assert_eq!(
        o.failures,
        vec!["unexpected row (Ann, 'NULL')", "1 expected row is missing"],
        "no NULL in the answer, so no nudge"
    );
    let o = run(&f, SEED_REL, "SELECT x'0102'", "[[1]]", false);
    assert_eq!(
        o.failures,
        vec!["unexpected row (x'0102')", "1 expected row is missing"]
    );
    let o = run(&f, SEED_REL, "SELECT 'Ann', NULL", "[[1, 2]]", true);
    assert_eq!(
        o.failures,
        vec!["row 1 is (Ann, NULL), which isn't the row that belongs there — check the ORDER BY and the values"]
    );
    assert_eq!(show_value(&SqlValue::Null), "NULL");
    assert_eq!(show_value(&SqlValue::Scalar("NULL".into())), "'NULL'");
    assert_eq!(show_value(&SqlValue::Scalar("<blob>".into())), "<blob>");
    assert_eq!(show_value(&SqlValue::Blob(Vec::new())), "x''");
    assert_eq!(
        show_value(&SqlValue::Blob((0..20).collect())),
        "x'000102030405060708090a0b0c0d0e0f…'"
    );
}

/// The nudge comes once, with whatever else is wrong, and only when the
/// answer has a real NULL.
#[test]
fn text_null_nudge_rides_on_any_failure() {
    let f = fx();
    let o = run(
        &f,
        SEED_REL,
        "SELECT name, COALESCE(price, 'NULL') FROM t",
        r#"[["bun", 2.5], ["loaf", "NULL"]]"#,
        false,
    );
    assert_eq!(
        o.failures,
        vec!["query returned 3 rows, expected 2", TEXT_NULL_NUDGE]
    );
    let o = run(
        &f,
        SEED_REL,
        "SELECT name, COALESCE(price, 'NULL') FROM t ORDER BY id",
        r#"[["bun", 2.5], ["loaf", "NULL"], ["pie", 4]]"#,
        true,
    );
    assert_eq!(
        o.failures,
        vec![
            "row 2 is (loaf, 'NULL'), which isn't the row that belongs there — check the ORDER BY and the values",
            TEXT_NULL_NUDGE
        ]
    );
}

#[test]
fn bad_expected_fails_at_check_time() {
    let f = fx();
    for cell in ["true", r#"{blob = "abc"}"#, "{text = 1}", "1979-05-27"] {
        let o = run(&f, SEED_REL, "SELECT 1", &format!("[[{cell}]]"), false);
        assert_eq!(o.failures, vec![BAD_EXPECTED], "{cell}");
    }
}

/// Review M6: the author's messages say what each form takes, a long bad
/// hex string is cut short, and a text 'NULL' the answer asks for brings
/// no nudge.
#[test]
fn expected_messages_and_text_null_answers() {
    let cell = |c: &str| expected_value(&r4_cases::toml_cell(c)).unwrap_err();
    assert_eq!(
        cell("{text = 1}"),
        "{text = …} takes a string, such as {text = \"NULL\"}: quote the value"
    );
    assert_eq!(
        cell("{null = false}"),
        "{null = …} takes only true: write {null = true}"
    );
    assert_eq!(
        cell("{blob = 1}"),
        "{blob = …} takes a string of hex digits, such as {blob = \"00ff\"}"
    );
    assert_eq!(
        cell(&format!("{{blob = \"{}\"}}", "z".repeat(40))),
        "{blob = \"zzzzzzzzzzzzzzzz…\"} isn't hex bytes: write an even number of hex digits, such as {blob = \"00ff\"}"
    );
    assert!(cell("{text = \"a\", blob = \"00\"}")
        .starts_with("a value takes one of text, null or blob, not blob and text: "));
    assert!(cell("{other = 1}").starts_with("a table isn't a SQL value: "));

    let f = fx();
    // The learner's 'NULL' is the one the answer asks for; the error is elsewhere.
    let o = run(
        &f,
        SEED_REL,
        "SELECT 'NULL', 1",
        r#"[[{text = "NULL"}, "NULL"]]"#,
        false,
    );
    assert_eq!(
        o.failures,
        vec!["unexpected row ('NULL', 1)", "1 expected row is missing"]
    );
    // One 'NULL' more than the answer asks for does bring it.
    let o = run(
        &f,
        SEED_REL,
        "SELECT 'NULL', 'NULL'",
        r#"[[{text = "NULL"}, "NULL"]]"#,
        false,
    );
    assert_eq!(o.failures.last().map(String::as_str), Some(TEXT_NULL_NUDGE));
}
