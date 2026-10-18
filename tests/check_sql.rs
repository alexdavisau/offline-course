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
    fs::write(f.work.join("query.sql"), sql).unwrap();
    let spec: CheckSpec = toml::from_str(&format!(
        "type = \"sql_rows\"\nseed = {seed:?}\nquery = \"query.sql\"\nexpected = {expected}\nordered = {ordered}\n"
    ))
    .unwrap();
    let ctx = CheckContext {
        module_dir: &f.module,
        lesson_dir: &f.lesson,
        work_dir: &f.work,
        answer: None,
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
        o.failures.contains(&"missing row (4, cake)".to_string()),
        "{:?}",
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
        vec!["row 1 is (3) but expected (1)".to_string()]
    );
}

#[test]
fn too_many_rows_hint() {
    let f = fx();
    let o = run(&f, SEED_REL, "SELECT id FROM t", "[[1]]", false);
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
    let o = run(&f, SEED_REL, "  \n", "[[1]]", false);
    assert_eq!(o.failures, vec!["query.sql is empty".to_string()]);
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
