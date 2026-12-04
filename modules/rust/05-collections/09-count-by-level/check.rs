// Checks the count-by-level project (logtally), one goal per run (the goal's
// name is the check's first argument): count_levels, count_sources and table
// by hidden tests, then the sample log's report, and a copy whose main is
// swapped for one calling report with other logs, so a typed-in report fails.
use checkkit::*;

// The hidden tests' logs. BAD_LINES holds no good line at all.
const SHARED: &str = r#"
    const MIXED: &str = "10:00:00 ERROR web: crashed
10:00:01 ERROR web: crashed again
not a log line

10:00:02 DEBUG web: tracing on
10:00:03 INFO mailer: sent: 4 messages
10:00:04 ERROR mailer: queue stuck
10:00:05 WARN
10:00:06 warn web: lower case
10:00:07 INFO web no colon here";

    const BAD_LINES: &str = "10:00:00 DEBUG web: x
10:00:01 NOTICE db: y

just text";

    // The map's value for key, or None.
    fn count_of(counts: &HashMap<String, u32>, key: &str) -> Option<u32> {
        counts.get(key).copied()
    }

    // Every key of the map, sorted, to name in a message.
    fn keys_of(counts: &HashMap<String, u32>) -> Vec<String> {
        let mut keys: Vec<String> = counts.keys().cloned().collect();
        keys.sort();
        keys
    }

    fn expect_counts(counts: &HashMap<String, u32>, want: &[(&str, u32)], call: &str) -> bool {
        let mut names: Vec<String> = want.iter().map(|(k, _)| k.to_string()).collect();
        names.sort();
        if !check_eq(keys_of(counts), names, &format!("the keys of {call}")) {
            return false;
        }
        for (key, n) in want {
            if !check_eq(count_of(counts, key), Some(*n), &format!("{call}.get({key:?})")) {
                return false;
            }
        }
        true
    }
"#;

const LEVELS: &str = r#"
    #[test]
    fn levels() {
        let counts: HashMap<String, u32> = count_levels(MIXED);
        if !expect_counts(&counts, &[("ERROR", 3), ("INFO", 1)], "count_levels(log) for a log with bad lines") {
            return;
        }
        let counts: HashMap<String, u32> = count_levels(BAD_LINES);
        if !expect_counts(&counts, &[], "count_levels(log) for a log of bad lines only") {
            return;
        }
        let counts: HashMap<String, u32> = count_levels("");
        expect_counts(&counts, &[], "count_levels(\"\")");
    }
"#;

const SOURCES: &str = r#"
    #[test]
    fn sources() {
        let counts: HashMap<String, u32> = count_sources(MIXED);
        if !expect_counts(&counts, &[("mailer", 2), ("web", 2)], "count_sources(log) for a log with bad lines") {
            return;
        }
        let counts: HashMap<String, u32> = count_sources(BAD_LINES);
        if !expect_counts(&counts, &[], "count_sources(log) for a log of bad lines only") {
            return;
        }
        let counts: HashMap<String, u32> = count_sources("");
        expect_counts(&counts, &[], "count_sources(\"\")");
    }
"#;

const TABLE: &str = r#"
    #[test]
    fn rows() {
        let mut counts: HashMap<String, u32> = HashMap::new();
        counts.insert(String::from("zeta"), 1);
        counts.insert(String::from("mid"), 300);
        counts.insert(String::from("Alpha"), 12);
        counts.insert(String::from("postgresql"), 7);
        counts.insert(String::from("beta"), 1234);
        counts.insert(String::from("db"), 10000);
        let want: Vec<String> = vec![
            String::from("Alpha     12"),
            String::from("beta    1234"),
            String::from("db      10000"),
            String::from("mid      300"),
            String::from("postgresql   7"),
            String::from("zeta       1"),
        ];
        let got: Vec<String> = table(&counts);
        if !check_eq(got, want, "table(&counts) for six names") {
            return;
        }
        if !check_eq(counts.len(), 6, "the map's length after table(&counts)") {
            return;
        }
        let empty: HashMap<String, u32> = HashMap::new();
        check_eq(table(&empty), Vec::<String>::new(), "table(&counts) for an empty map");
    }
"#;

const SAMPLE: &[&str] = &[
    "By level",
    "ERROR      2",
    "INFO       4",
    "WARN       3",
    "",
    "By source",
    "cron       2",
    "db         3",
    "nginx      4",
];

const OTHER_MAIN: &str = "
fn main() {
    report(\"11:00:00 INFO web: started
11:00:01 ERROR web: crashed
not a log line
11:00:02 ERROR mailer: queue stuck: 40 waiting
11:00:03 TRACE web: x

11:00:04 INFO zookeeper-main: ok
11:00:05 INFO web: restarted\");
    report(\"\");
}
";

const OTHER: &[&str] = &[
    "By level",
    "ERROR      2",
    "INFO       3",
    "",
    "By source",
    "mailer     1",
    "web        3",
    "zookeeper-main   1",
    "By level",
    "",
    "By source",
];

/// Reports the first piece of the brief that isn't written yet.
fn missing(src: &str, pieces: &[(&str, &str)]) -> bool {
    for (code, msg) in pieces {
        if !has_code(src, code) {
            fail(msg);
            return true;
        }
    }
    false
}

const COUNT_LEVELS: (&str, &str) = ("fn count_levels", "write the function count_levels above report, starting with the line `fn count_levels(log: &str) -> HashMap<String, u32> {`");
const COUNT_SOURCES: (&str, &str) = ("fn count_sources", "write the function count_sources above report, starting with the line `fn count_sources(log: &str) -> HashMap<String, u32> {`");
const TABLE_FN: (&str, &str) = ("fn table", "write the function table above report, starting with the line `fn table(counts: &HashMap<String, u32>) -> Vec<String> {`");

const KEEP: &str = "keep the given code (Level, Entry, parse_line and `use std::collections::HashMap;`) and the first lines the lesson gives: `fn count_levels(log: &str) -> HashMap<String, u32>`, `fn count_sources(log: &str) -> HashMap<String, u32>` and `fn table(counts: &HashMap<String, u32>) -> Vec<String>`";

fn tests(body: &str) -> String {
    format!("{SHARED}\n{body}")
}

fn main() {
    let mut lesson = Lesson::open();
    let src = lesson.source.clone();
    lesson.keep_hint = KEEP.to_string();
    match goal().as_str() {
        "levels" => {
            if missing(&src, &[COUNT_LEVELS]) {
                return;
            }
            lesson.test(&src, &tests(LEVELS), "");
        }
        "sources" => {
            if missing(&src, &[COUNT_SOURCES]) {
                return;
            }
            lesson.test(&src, &tests(SOURCES), "");
        }
        "table" => {
            if missing(&src, &[TABLE_FN]) {
                return;
            }
            lesson.test(&src, &tests(TABLE), "");
        }
        "sample" => {
            let Some(ran) = lesson.run_main() else { return };
            expect_lines(&ran, SAMPLE, "");
        }
        "other" => {
            let Some(variant) = swap_main(&src, OTHER_MAIN) else {
                fail("keep the line `fn main() {` as the starting file has it");
                return;
            };
            lesson.keep_hint = "keep `fn report(log: &str)` as the starting file has it: the check calls it with other logs".to_string();
            let Some(ran) = lesson.run(&variant) else { return };
            if !expect_lines(&ran, OTHER, "when the check calls report with other logs") {
                // The sample's report again: it's typed in, or report reads
                // LOG instead of its own log.
                if ran.lines().iter().any(|l| l == "nginx      4") {
                    fail("work the report out from report's own `log`, with count_levels, count_sources and table: with another log it still printed the sample's numbers");
                }
            }
        }
        other => fail(&format!("the check doesn't know the goal `{other}`")),
    }
}
