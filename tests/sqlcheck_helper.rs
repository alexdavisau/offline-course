//! Runs the stdlib unittest suite that sits next to `sqlcheck.py`.

#![cfg(feature = "local")]

use std::process::Command;

#[test]
fn sqlcheck_unit_tests_pass() {
    let root = env!("CARGO_MANIFEST_DIR");
    let out = Command::new("python3")
        .args([
            "-I",
            "-B",
            "-m",
            "unittest",
            "discover",
            "-s",
            "modules/sql/_lib",
            "-p",
            "test_*.py",
        ])
        .current_dir(root)
        .output()
        .expect("python3 should run");
    assert!(
        out.status.success(),
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

/// R4 review fix round 1: the bundled checks with a nullable column give
/// the right advice for a NULL spelt as text.
#[test]
fn text_null_reaches_the_row_advice_in_bundled_checks() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let module = root.join("modules/sql");
    let run = |lesson: &str, file: &str, text: &str| {
        let work = tempfile::tempdir().unwrap();
        std::fs::write(work.path().join(file), text).unwrap();
        let out = Command::new("python3")
            .args(["-I", "-B"])
            .arg(module.join(lesson).join("check.py"))
            .arg("q1")
            .env("MODULE_DIR", &module)
            .env("WORK_DIR", work.path())
            .output()
            .expect("python3 should run");
        assert!(out.status.success());
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let rules = "-- Question 1\nSELECT address_id, COALESCE(postcode,'NULL') AS postcode FROM addresses WHERE postcode IS NULL OR postcode NOT GLOB '[0-9][0-9][0-9][0-9]' OR postcode NOT BETWEEN '2000' AND '2999';\n";
    let got = run("06-data-quality-rules/09-address-rules", "rules.sql", rules);
    assert!(
        got.contains("shows the row (14, 'NULL'), which isn't part of the answer: that's the text 'NULL', not a missing value"),
        "{got}"
    );
    for name in ["c.name", "COALESCE(c.name,'NULL')"] {
        let spend = format!("-- Question 1\nSELECT {name} AS name, SUM(o.quantity * i.price) AS spend FROM orders AS o LEFT JOIN customers AS c ON o.customer_id = c.customer_id JOIN items AS i ON o.item_id = i.item_id GROUP BY c.name;\n-- Question 2\nSELECT 1;\n-- Question 3\nSELECT 1;\n");
        let got = run("05-joins/10-customer-spend", "spend.sql", &spend);
        assert!(
            got.contains("182.5), which isn't part of the answer: walk-in orders have no customer"),
            "{name}: {got}"
        );
    }
}
