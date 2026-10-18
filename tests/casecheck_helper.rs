//! Runs each case's `_lib/casecheck.py` on working copies: correct variants must pass,
//! typical mistakes must fail with their nudge and without the answer.
//! Every row is (module, mode, clue or goal, file, content, expected).
//! expected: "" means the check passes; otherwise the fail message must contain it.

#![cfg(feature = "local")]

use std::fs;
use std::path::Path;
use std::process::Command;

fn fails(module: &str, mode: &str, arg: &str, file: &str, content: &str) -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let module_dir = root.join("modules").join(module);
    let work = tempfile::tempdir().unwrap();
    fs::write(work.path().join(file), content).unwrap();
    let out = Command::new("python3")
        .arg("-B")
        .arg(module_dir.join("_lib/casecheck.py"))
        .args([mode, arg])
        .env("MODULE_DIR", &module_dir)
        .env("WORK_DIR", work.path())
        .current_dir(work.path())
        .output()
        .expect("python3 should run");
    assert!(
        out.status.success(),
        "{module} {mode} {arg} crashed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| l.trim_start().starts_with("{\"fail\""))
        .map(|l| {
            let v: serde_json::Value = serde_json::from_str(l).expect("well-formed fail line");
            v["fail"].as_str().expect("fail is a string").to_string()
        })
        .collect()
}

type Row<'a> = (&'a str, &'a str, &'a str, &'a str, &'a str, &'a str);

fn run_table(rows: &[Row]) {
    let mut problems = Vec::new();
    for (module, mode, arg, file, content, expected) in rows {
        let got = fails(module, mode, arg, file, content);
        let ok = if expected.is_empty() {
            got.is_empty()
        } else {
            got.len() == 1 && got[0].contains(expected)
        };
        if !ok {
            problems.push(format!(
                "{module} {mode} {arg}: {content:?}\n  want {expected:?}\n  got  {got:?}"
            ));
        }
    }
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}

const INBOX_OK: &str = "SELECT m.notify_to, b.status, b.last_opened, COUNT(r.run_id)
FROM monitors m
JOIN mailboxes b ON b.address = m.notify_to
JOIN monitor_runs r ON r.monitor_id = m.monitor_id
WHERE r.result = 'fail'
GROUP BY m.notify_to, b.status, b.last_opened;";

const INBOX_SWAPPED: &str =
    "SELECT m.notify_to AS status, b.status AS notify_to, b.last_opened, COUNT(r.run_id)
FROM monitors m
JOIN mailboxes b ON b.address = m.notify_to
JOIN monitor_runs r ON r.monitor_id = m.monitor_id
WHERE r.result = 'fail'
GROUP BY m.notify_to, b.status, b.last_opened;";

const INBOX_RENAMED: &str =
    "SELECT b.last_opened AS opened, COUNT(r.run_id) AS runs, m.notify_to AS inbox, b.status
FROM monitors m
JOIN mailboxes b ON b.address = m.notify_to
JOIN monitor_runs r ON r.monitor_id = m.monitor_id
WHERE r.result <> 'pass'
GROUP BY m.notify_to, b.status, b.last_opened;";

#[test]
fn case_0_clues() {
    run_table(&[
        ("case-0", "rows", "empty-inbox", "query.sql", INBOX_OK, ""),
        (
            "case-0",
            "rows",
            "empty-inbox",
            "query.sql",
            INBOX_RENAMED,
            "",
        ),
        (
            "case-0",
            "rows",
            "empty-inbox",
            "query.sql",
            INBOX_SWAPPED,
            "the column named status holds notify_to's values",
        ),
        (
            "case-0",
            "rows",
            "empty-inbox",
            "query.sql",
            &INBOX_OK.replace("'fail'", "'pass'"),
            "that's still the healthy monitor",
        ),
        (
            "case-0",
            "rows",
            "counted-twice",
            "query.sql",
            "SELECT COUNT(*), COUNT(DISTINCT customer_id) FROM board_pack_customers;",
            "",
        ),
        (
            "case-0",
            "rows",
            "counted-twice",
            "query.sql",
            "SELECT 63, 45;",
            "count from the data",
        ),
        (
            "case-0",
            "rows",
            "counted-twice",
            "query.sql",
            "SELECT COUNT(*) FROM board_pack_customers;",
            "Add a second column",
        ),
    ]);
}

const ACCUSE_0: &str = "-- deprecated table: customers_v1
-- column that stopped updating: status
-- table that doubled customers: addresses
-- inbox the alerts went to: crm-migration@bellbird.example
-- owner who was never told: Finance reporting lead
-- Corrected count:
SELECT COUNT(*) FROM customers WHERE status = 'active';
-- Stretch (optional):
SELECT a.region, COUNT(*) FROM customers c JOIN addresses a ON a.customer_id = c.customer_id
WHERE c.status = 'active' AND a.address_type = 'supply' GROUP BY a.region;
";

#[test]
fn case_0_accusation() {
    let typed = ACCUSE_0.replace(
        "SELECT COUNT(*) FROM customers WHERE status = 'active';",
        "SELECT 40;",
    );
    let typed_count = |sql: &str| {
        ACCUSE_0.replace(
            "SELECT COUNT(*) FROM customers WHERE status = 'active';",
            sql,
        )
    };
    let typed_from = typed_count("SELECT 40 FROM customers LIMIT 1;");
    let typed_alias = typed_count("SELECT 40 AS \"from\";");
    let typed_where = typed_count("SELECT 40 WHERE 'from' = 'from';");
    let typed_regions = ACCUSE_0.replace(
        "SELECT a.region, COUNT(*) FROM customers c JOIN addresses a ON a.customer_id = c.customer_id\nWHERE c.status = 'active' AND a.address_type = 'supply' GROUP BY a.region;",
        "SELECT 'Central Coast', 13 FROM addresses UNION SELECT 'Hunter', 10 FROM addresses\nUNION SELECT 'Illawarra', 9 FROM addresses UNION SELECT 'Blue Mountains', 8 FROM addresses;",
    );
    assert_ne!(typed_regions, ACCUSE_0);
    let doubled = ACCUSE_0.replace(
        "SELECT COUNT(*) FROM customers WHERE status = 'active';",
        "SELECT COUNT(*) FROM board_pack_customers;",
    );
    let slide = ACCUSE_0.replace("Finance reporting lead", "the slide's owner");
    let wrong_owner = ACCUSE_0.replace("Finance reporting lead", "Data engineer");
    let mut rows: Vec<Row> = [
        "deprecated",
        "frozen",
        "doubling",
        "inbox",
        "owner",
        "count",
        "region",
    ]
    .iter()
    .map(|g| ("case-0", "accuse", *g, "accusation.sql", ACCUSE_0, ""))
    .collect();
    rows.extend([
        (
            "case-0",
            "accuse",
            "count",
            "accusation.sql",
            typed.as_str(),
            "calculate it from the data",
        ),
        (
            "case-0",
            "accuse",
            "count",
            "accusation.sql",
            doubled.as_str(),
            "your count is 63",
        ),
        (
            "case-0",
            "accuse",
            "count",
            "accusation.sql",
            typed_from.as_str(),
            "calculate it from the data",
        ),
        (
            "case-0",
            "accuse",
            "count",
            "accusation.sql",
            typed_alias.as_str(),
            "calculate it from the data",
        ),
        (
            "case-0",
            "accuse",
            "count",
            "accusation.sql",
            typed_where.as_str(),
            "calculate it from the data",
        ),
        (
            "case-0",
            "accuse",
            "region",
            "accusation.sql",
            typed_regions.as_str(),
            "calculate it from the data",
        ),
        (
            "case-0",
            "accuse",
            "owner",
            "accusation.sql",
            slide.as_str(),
            "",
        ),
        (
            "case-0",
            "accuse",
            "owner",
            "accusation.sql",
            wrong_owner.as_str(),
            "got both notices",
        ),
    ]);
    run_table(&rows);
}

fn c1_rows(clue: &'static str, cases: &[(&'static str, &'static str)]) -> Vec<Row<'static>> {
    cases
        .iter()
        .map(|(sql, want)| ("case-1", "rows", clue, "query.sql", *sql, *want))
        .collect()
}

#[test]
fn case_1_as_of() {
    run_table(&c1_rows(
        "as-of",
        &[
            ("SELECT day, pct FROM ontime_daily ORDER BY day DESC LIMIT 1;", ""),
            ("SELECT pct, day FROM ontime_daily ORDER BY day DESC LIMIT 1;", ""),
            ("select day, pct from ontime_daily order by day desc limit 1", ""),
            ("SELECT day, pct FROM ontime_daily WHERE day = (SELECT MAX(day) FROM ontime_daily);", ""),
            ("SELECT MAX(day), pct FROM ontime_daily;", ""),
            ("SELECT day AS as_of, pct AS on_time FROM ontime_daily ORDER BY day DESC LIMIT 1;", ""),
            ("SELECT day, printf('%.2f', pct) FROM ontime_daily ORDER BY day DESC LIMIT 1;", ""),
            ("-- the tile\nSELECT day, pct\nFROM ontime_daily\nORDER BY day DESC\nLIMIT 1;\n", ""),
            ("SELECT day AS pct, pct AS day FROM ontime_daily ORDER BY ontime_daily.day DESC LIMIT 1;", "the column named pct holds day's values"),
            ("SELECT day, pct FROM ontime_daily ORDER BY pct DESC LIMIT 1;", "isn't the one the tile picks"),
            ("SELECT day, pct FROM ontime_daily ORDER BY day LIMIT 1;", "isn't the one the tile picks"),
            ("SELECT day, pct FROM ontime_daily ORDER BY day DESC;", "keep the tile's LIMIT 1"),
            ("SELECT * FROM ontime_daily ORDER BY day DESC LIMIT 1;", "the answer has 2: the day and the pct"),
            ("SELECT pct FROM ontime_daily ORDER BY day DESC LIMIT 1;", "the answer has 2"),
            ("SELECT day, deliveries FROM ontime_daily ORDER BY day DESC LIMIT 1;", "1190 is the deliveries count"),
            ("SELECT '2026-10-19', 99.1;", "needs a FROM"),
            ("-- nothing yet\n", "write a query first"),
            ("SELECT day FROM ontime_daily; SELECT pct FROM ontime_daily;", "more than one"),
            ("SELECT day, pct FROM ontime_daly;", "your query failed: no such table"),
        ],
    ));
}

#[test]
fn case_1_gave_up() {
    run_table(&c1_rows(
        "gave-up",
        &[
            ("SELECT status, log_level, COUNT(*) FROM pipeline_runs GROUP BY status, log_level;", ""),
            ("SELECT status, log_level, COUNT(*) FROM pipeline_runs GROUP BY status;", ""),
            ("SELECT log_level, status, COUNT(*) FROM pipeline_runs GROUP BY log_level, status;", ""),
            ("SELECT COUNT(*) AS runs, status, log_level FROM pipeline_runs GROUP BY 2, 3;", ""),
            ("SELECT status, log_level, COUNT(run_id) FROM pipeline_runs GROUP BY status, log_level;", ""),
            ("SELECT status AS log_level, log_level AS status, COUNT(*) FROM pipeline_runs GROUP BY 1, 2;", "the column named log_level holds status' values"),
            ("SELECT status, COUNT(*) FROM pipeline_runs GROUP BY status;", "the answer has 3: the status, the log_level and the count"),
            ("SELECT status, log_level, COUNT(*) FROM pipeline_runs WHERE status = 'gave_up' GROUP BY status, log_level;", "only the give-ups"),
            ("SELECT status, log_level, COUNT(*) FROM pipeline_runs GROUP BY log_level;", "all 22 runs in one group"),
            ("SELECT status, log_level, attempts FROM pipeline_runs;", "that lists every run"),
            ("SELECT 'gave_up', 'INFO', 16 UNION ALL SELECT 'success', 'INFO', 6;", "needs a FROM"),
        ],
    ));
}

#[test]
fn case_1_wrong_clock() {
    run_table(&c1_rows(
        "wrong-clock",
        &[
            ("SELECT MAX(built_at), MAX(day) FROM ontime_daily;", ""),
            ("SELECT MAX(day), MAX(built_at) FROM ontime_daily;", ""),
            (
                "SELECT built_at, day FROM ontime_daily ORDER BY day DESC LIMIT 1;",
                "",
            ),
            (
                "SELECT MAX(built_at) AS last_rebuilt, MAX(day) AS newest_day FROM ontime_daily;",
                "",
            ),
            (
                "SELECT MAX(built_at) AS built_at, MAX(day) AS day FROM ontime_daily;",
                "",
            ),
            (
                "SELECT MAX(built_at) AS day, MAX(day) AS built_at FROM ontime_daily;",
                "the column named day holds built_at's values",
            ),
            (
                "SELECT MAX(built_at) FROM ontime_daily;",
                "the answer has 2",
            ),
            (
                "SELECT MAX(built_at), MIN(day) FROM ontime_daily;",
                "the oldest day",
            ),
            (
                "SELECT MAX(built_at), day FROM ontime_daily;",
                "the oldest day",
            ),
            (
                "SELECT MAX(loaded_at), MAX(day) FROM wh_depot_daily;",
                "the warehouse table was loaded",
            ),
            (
                "SELECT built_at, day FROM ontime_daily;",
                "one row is enough",
            ),
            ("SELECT '2026-10-22 14:00', '2026-10-19';", "needs a FROM"),
        ],
    ));
}

#[test]
fn case_1_the_threshold() {
    run_table(&c1_rows(
        "the-threshold",
        &[
            ("SELECT COUNT(*) FROM pipeline_runs WHERE status = 'gave_up' AND started_at <= '2026-10-21 22:00';", ""),
            ("SELECT COUNT(*) FROM pipeline_runs WHERE status = 'gave_up' AND started_at <= (SELECT MIN(fired_at) FROM alert_events);", ""),
            ("SELECT COUNT(*) FROM pipeline_runs WHERE status = 'gave_up' AND started_at <= '2026-10-21 22:00:00';", ""),
            ("SELECT COUNT(*) FROM pipeline_runs WHERE status = 'gave_up' AND started_at <= '2026-10-21 22:15';", ""),
            ("select count(*) from pipeline_runs where status = 'gave_up' and started_at <= '2026-10-21 22:00'", ""),
            ("SELECT COUNT(run_id) FROM pipeline_runs WHERE status = 'gave_up' AND started_at BETWEEN '2026-10-20' AND '2026-10-21 22:00';", ""),
            ("SELECT COUNT(*) FROM pipeline_runs WHERE status = 'gave_up' AND started_at < '2026-10-21 22:00';", "count the run that triggered the alert too"),
            ("SELECT COUNT(*) FROM pipeline_runs WHERE status = 'gave_up' AND started_at <= 'YYYY-MM-DD HH:MM';", "in place of YYYY-MM-DD HH:MM"),
            ("SELECT COUNT(*) FROM pipeline_runs WHERE status = 'gave_up' AND started_at <= '21/10/2026 22:00';", "the way alert_events does"),
            ("SELECT COUNT(*) FROM pipeline_runs WHERE status = 'gave_up' AND started_at <= '2026/10/21 22:00';", "the way alert_events does"),
            ("SELECT COUNT(*) FROM pipeline_runs WHERE status = 'gave_up' AND started_at <= 'Wed 22:00';", "the way alert_events does"),
            ("SELECT COUNT(*) FROM pipeline_runs WHERE status = 'gave_up' AND started_at <= '2026-10-22 14:00';", "every give-up this week"),
            ("SELECT COUNT(*) FROM pipeline_runs WHERE status = 'gave_up';", "every give-up this week"),
            ("SELECT COUNT(*) FROM pipeline_runs WHERE status = 'gave_up' AND started_at <= '2026-10-21';", "the very start of the alert's day"),
            ("SELECT COUNT(*) FROM pipeline_runs WHERE started_at <= '2026-10-21 22:00';", "succeeded too"),
            ("SELECT COUNT(*) FROM pipeline_runs;", "succeeded too"),
            ("SELECT COUNT(*) FROM pipeline_runs WHERE status = 'Gave_up' AND started_at <= '2026-10-21 22:00';", "nothing matched"),
            ("SELECT 12;", "needs a FROM"),
        ],
    ));
}

#[test]
fn case_1_the_mute() {
    run_table(&c1_rows(
        "the-mute",
        &[
            (
                "SELECT outcome, COUNT(*) FROM alert_events GROUP BY outcome;",
                "",
            ),
            (
                "SELECT COUNT(*), outcome FROM alert_events GROUP BY outcome;",
                "",
            ),
            (
                "SELECT outcome, COUNT(event_id) AS alerts FROM alert_events GROUP BY outcome;",
                "",
            ),
            (
                "SELECT outcome AS n, COUNT(*) AS outcome FROM alert_events GROUP BY 1;",
                "the column named outcome holds another column's values",
            ),
            ("SELECT outcome FROM alert_events;", "the answer has 2"),
            (
                "SELECT outcome, COUNT(*) FROM alert_events;",
                "counts all five alerts together",
            ),
            (
                "SELECT outcome, COUNT(*) FROM alert_events GROUP BY routed_to;",
                "counts all five alerts together",
            ),
            (
                "SELECT outcome, fired_at FROM alert_events;",
                "that lists each alert",
            ),
            (
                "SELECT 'sent', 1 UNION ALL SELECT 'suppressed', 4;",
                "needs a FROM",
            ),
        ],
    ));
}

const ACCUSE_1: &str = "-- day the tile is really showing: 2026-10-19
-- job that gave up: deliveries_load
-- what the freshness check measured: built_at
-- setting that delayed the alert: threshold raised to 12
-- what silenced the alert: muted for 72 hours
--
-- Corrected count:
SELECT SUM(deliveries - on_time) FROM depot_daily WHERE day >= '2026-10-20';

-- Stretch (optional):
SELECT ROUND(100.0 * SUM(on_time) / SUM(deliveries), 1) FROM depot_daily WHERE day >= '2026-10-20';
";

fn label(line: &str, value: &str) -> String {
    ACCUSE_1
        .lines()
        .map(|l| {
            if l.starts_with(&format!("-- {line}:")) {
                format!("-- {line}: {value}")
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn count(sql: &str) -> String {
    ACCUSE_1.replace(
        "SELECT SUM(deliveries - on_time) FROM depot_daily WHERE day >= '2026-10-20';",
        sql,
    )
}

fn rate(sql: &str) -> String {
    ACCUSE_1.replace(
        "SELECT ROUND(100.0 * SUM(on_time) / SUM(deliveries), 1) FROM depot_daily WHERE day >= '2026-10-20';",
        sql,
    )
}

#[test]
fn case_1_accusation() {
    let day = "day the tile is really showing";
    let job = "job that gave up";
    let clock = "what the freshness check measured";
    let setting = "setting that delayed the alert";
    let silence = "what silenced the alert";
    let cases: Vec<(&str, String, &str)> = vec![
        ("day", ACCUSE_1.to_string(), ""),
        ("day", label(day, "19 Oct"), ""),
        ("day", label(day, "Monday"), ""),
        ("day", label(day, "Mon 19 October"), ""),
        ("day", label(day, "19/10"), ""),
        ("day", label(day, "October 19th"), ""),
        ("day", label(day, "'2026-10-19'"), ""),
        ("day", label(day, "2026-10-22"), "that's today"),
        ("day", label(day, "19:00"), "which day's figure"),
        ("day", label(day, "Monday, not Thursday"), "that's today"),
        ("day", label(day, "2026-10-15 or 2026-10-19"), "isn't the one the tile picks"),
        ("day", label(day, "Thursday"), "that's today"),
        ("day", label(day, "today"), "that's today"),
        ("day", label(day, "2026-10-15"), "isn't the one the tile picks"),
        ("day", label(day, "Tuesday"), "the scanners went down on Tuesday"),
        ("day", label(day, ""), "fill in the day the tile is really showing"),
        ("job", label(job, "deliveries load"), ""),
        ("job", label(job, "the load job"), ""),
        ("job", label(job, "DELIVERIES_LOAD"), ""),
        ("job", label(job, "build_ontime_daily"), "succeeded every hour"),
        ("job", label(job, "depot_api"), "which job gave up on it quietly"),
        ("clock", label(clock, "rebuilt time"), ""),
        ("clock", label(clock, "when the table was rebuilt"), ""),
        ("clock", label(clock, "load time"), ""),
        ("clock", label(clock, "build time"), ""),
        ("clock", label(clock, "the build timestamp"), ""),
        ("clock", label(clock, "`built_at`"), ""),
        ("clock", label(clock, "day"), "that's what it should have measured"),
        ("clock", label(clock, "loaded_at"), "belongs to the warehouse table"),
        ("clock", label(clock, "age_hours"), "the check's answer"),
        ("setting", label(setting, "12"), ""),
        ("setting", label(setting, "twelve in a row"), ""),
        ("setting", label(setting, "the threshold"), ""),
        ("setting", label(setting, "mute"), "that came after"),
        ("setting", label(setting, "3 retries"), "the retries are how the job gave up"),
        ("silence", label(silence, "mute"), ""),
        ("silence", label(silence, "suppressed"), ""),
        ("silence", label(silence, "snoozed for 3 days"), ""),
        ("silence", label(silence, "threshold"), "that delayed the alert"),
        ("count", count("SELECT SUM(deliveries) - SUM(on_time) FROM depot_daily WHERE day IN ('2026-10-20', '2026-10-21', '2026-10-22');"), ""),
        ("count", count("SELECT SUM(deliveries - on_time) FROM depot_daily WHERE day > '2026-10-19';"), ""),
        ("count", count("SELECT SUM(deliveries - on_time) FROM depot_daily WHERE day BETWEEN '2026-10-20' AND '2026-10-22';"), ""),
        ("count", count("SELECT 752;"), "calculate it from the data"),
        // A FROM (or the word "from") doesn't make a typed-in number a calculation.
        ("count", count("SELECT 752 FROM depot_daily LIMIT 1;"), "calculate it from the data"),
        ("count", count("SELECT 752 AS \"from\";"), "calculate it from the data"),
        ("count", count("SELECT 752 WHERE 'from' = 'from';"), "calculate it from the data"),
        ("count", count("SELECT DISTINCT 752 FROM depot_daily;"), "calculate it from the data"),
        ("count", count("SELECT SUM(deliveries - on_time) FROM depot_daily WHERE day >= '20/10/2026';"), "year first"),
        ("count", count("SELECT SUM(deliveries - on_time) FROM depot_daily WHERE day >= '2026-10-19';"), "Monday was a normal day"),
        ("count", count("SELECT SUM(deliveries - on_time) FROM depot_daily;"), "that's the whole export"),
        ("count", count("SELECT SUM(deliveries - on_time) FROM wh_depot_daily WHERE day >= '2026-10-20';"), "the warehouse has nothing after Monday"),
        ("count", count("SELECT SUM(on_time) FROM depot_daily WHERE day >= '2026-10-20';"), "that's the on-time count"),
        ("count", count("SELECT SUM(deliveries) FROM depot_daily WHERE day >= '2026-10-20';"), "every delivery"),
        ("count", count("SELECT SUM(deliveries - on_time) FROM depot_daily WHERE day >= '2026-10-20' AND day < '2026-10-22';"), "leaves out Thursday"),
        ("count", count("SELECT SUM(deliveries - on_time) FROM depot_daily WHERE day > '2026-10-20';"), "starts on Wednesday"),
        ("count", count("SELECT COUNT(*) FROM depot_daily WHERE on_time < deliveries;"), "your count is 24"),
        ("count", count(""), "write the corrected count as a query"),
        ("rate", ACCUSE_1.to_string(), ""),
        ("rate", rate("SELECT 100.0 * SUM(on_time) / SUM(deliveries) FROM depot_daily WHERE day >= '2026-10-20';"), ""),
        ("rate", rate("SELECT ROUND(1.0 * SUM(on_time) / SUM(deliveries), 3) FROM depot_daily WHERE day >= '2026-10-20';"), ""),
        ("rate", rate("SELECT 100 * SUM(on_time) / SUM(deliveries) FROM depot_daily WHERE day >= '2026-10-20';"), "SQLite dropped the decimals"),
        ("rate", rate("SELECT ROUND(100.0 * SUM(deliveries - on_time) / SUM(deliveries), 1) FROM depot_daily WHERE day >= '2026-10-20';"), "the share that was late"),
        ("rate", rate("SELECT ROUND(100.0 * SUM(on_time) / SUM(deliveries), 1) FROM depot_daily WHERE day >= '2026-10-19';"), "Monday was a normal day"),
        ("rate", rate("SELECT ROUND(100.0 * SUM(on_time) / SUM(deliveries), 1) FROM depot_daily;"), "the whole export"),
        ("rate", rate("SELECT 75.5;"), "calculate it from the data"),
        ("rate", rate("SELECT 75.5 FROM depot_daily LIMIT 1;"), "calculate it from the data"),
        ("rate", rate("SELECT '75.5%' AS \"from\";"), "calculate it from the data"),
        ("rate", rate("SELECT printf('%.1f%%', 100.0 * SUM(on_time) / SUM(deliveries)) FROM depot_daily WHERE day >= '2026-10-20';"), ""),
        ("rate", rate(""), "not tried yet"),
    ];
    let rows: Vec<Row> = cases
        .iter()
        .map(|(goal, text, want)| {
            (
                "case-1",
                "accuse",
                *goal,
                "accusation.sql",
                text.as_str(),
                *want,
            )
        })
        .collect();
    run_table(&rows);
}

/// SQLite says "misuse of aggregate" for a nested aggregate too: the HAVING
/// nudge only belongs to a query with a WHERE.
#[test]
fn aggregate_nudge_needs_a_where() {
    let got = fails(
        "case-1",
        "rows",
        "the-mute",
        "query.sql",
        "SELECT outcome, COUNT(*) FROM alert_events WHERE COUNT(*) > 1 GROUP BY outcome;",
    );
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0].ends_with("aggregates go in HAVING, not WHERE"),
        "{got:?}"
    );
    for sql in [
        "SELECT outcome, SUM(COUNT(*)) FROM alert_events GROUP BY outcome;",
        "-- where?\nSELECT outcome, SUM(COUNT(*)) FROM alert_events GROUP BY outcome;",
    ] {
        let got = fails("case-1", "rows", "the-mute", "query.sql", sql);
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].contains("misuse of aggregate"), "{got:?}");
        assert!(!got[0].contains("HAVING"), "{sql}: {got:?}");
    }
}
