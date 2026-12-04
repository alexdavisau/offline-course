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

/// Content Wave 6 review: the loyalty project's goals hold as each step is
/// written, walk-ins loaded as NULL ids, an empty transaction and one that
/// leaves steps 2 to 5 outside it or splits them over two fail, and
/// the constraints lesson accepts constraints with the learner's own good
/// row left in.
#[test]
fn wave6_state_checks_follow_the_learner() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let module = root.join("modules/sql");
    let run = |lesson: &str, file: &str, text: &str, goal: &str| {
        let work = tempfile::tempdir().unwrap();
        std::fs::write(work.path().join(file), text).unwrap();
        let out = Command::new("python3")
            .args(["-I", "-B"])
            .arg(module.join(lesson).join("check.py"))
            .arg(goal)
            .env("MODULE_DIR", &module)
            .env("WORK_DIR", work.path())
            .output()
            .expect("python3 should run");
        assert!(out.status.success());
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let loyalty = "09-changing-data/09-loyalty-table";
    let sol = std::fs::read_to_string(
        module.join("solutions/09-changing-data/09-loyalty-table/loyalty.sql"),
    )
    .unwrap();
    // Checked after step 4, without the stretch goal's BEGIN: steps 1 to 4 pass.
    let before_5 = sol[..sol.find("-- Step 5").unwrap()].replace("BEGIN;", "");
    for goal in ["table", "loaded", "points", "tiers"] {
        assert_eq!(run(loyalty, "loyalty.sql", &before_5, goal), "", "{goal}");
    }
    assert!(run(loyalty, "loyalty.sql", &before_5, "removed").contains("still in loyalty"));
    for goal in [
        "table",
        "loaded",
        "points",
        "tiers",
        "removed",
        "transaction",
    ] {
        assert_eq!(run(loyalty, "loyalty.sql", &sol, goal), "", "{goal}");
    }
    // A key that allows NULL lets the walk-ins in as one NULL member.
    let null_ids = sol
        .replace(
            "customer_id INTEGER PRIMARY KEY",
            "customer_id INT PRIMARY KEY",
        )
        .replace(
            "FROM orders\nWHERE customer_id IS NOT NULL;",
            "FROM orders;",
        );
    assert!(
        run(loyalty, "loyalty.sql", &null_ids, "loaded").contains("walk-in"),
        "{}",
        run(loyalty, "loyalty.sql", &null_ids, "loaded")
    );
    // An empty transaction, away from the steps, isn't the stretch goal.
    let empty = sol.replace("BEGIN;", "").replace("COMMIT;", "") + "\nBEGIN;\nCOMMIT;\n";
    assert!(run(loyalty, "loyalty.sql", &empty, "transaction").contains("{\"fail\""));
    // Parked review minor: one change wrapped after step 5, with steps 2 to 5
    // left outside, isn't the stretch goal; nor are the steps split over two.
    let after_5 = sol.replace("BEGIN;", "").replace("COMMIT;", "")
        + "\nBEGIN;\nUPDATE loyalty SET tier = tier;\nCOMMIT;\n";
    assert!(
        run(loyalty, "loyalty.sql", &after_5, "transaction").contains("should hold steps 2 to 5")
    );
    let split = sol.replace("-- Step 4", "COMMIT;\nBEGIN;\n-- Step 4");
    assert!(run(loyalty, "loyalty.sql", &split, "transaction").contains("not several"));
    let step_2_outside = sol
        .replace("BEGIN;\n", "")
        .replace("-- Step 3", "BEGIN;\n-- Step 3");
    assert!(run(loyalty, "loyalty.sql", &step_2_outside, "transaction")
        .contains("should hold steps 2 to 5"));
    // REPLACE INTO for step 2 adds rows as INSERT does; a replace() in a
    // SELECT outside the transaction changes nothing.
    let replace = sol.replacen("INSERT INTO loyalty", "REPLACE INTO loyalty", 1)
        + "\nWITH x AS (SELECT 1) SELECT replace('a', 'a', 'b') FROM x;\n";
    assert_ne!(
        replace, sol,
        "the solution's step 2 is an INSERT INTO loyalty"
    );
    assert!(!run(loyalty, "loyalty.sql", &replace, "transaction").contains("{\"fail\""));

    let constraints = "09-changing-data/03-constraints";
    let sol = std::fs::read_to_string(
        module.join("solutions/09-changing-data/03-constraints/script.sql"),
    )
    .unwrap();
    let with_row = format!(
        "{sol}\nINSERT INTO staff (staff_id, name, email, hourly_rate) VALUES (1, 'Ben Ito', 'ben@example.com', 28.5);\n"
    );
    assert_eq!(run(constraints, "script.sql", &with_row, "q1"), "");
}
