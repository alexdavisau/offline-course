// Checks the parse-a-log-line project (logtally), one goal per run (the
// goal's name is the check's first argument): parse_level, parse_line on
// good and bad lines, and Entry::summary by hidden tests (levels compared
// with matches!, so Level needs no derived traits), then the sample log's
// output, and a copy whose main is swapped for one calling report with
// other lines, so typed-in output fails.
use checkkit::*;

const LEVELS: &str = r#"
    #[test]
    fn levels() {
        if !matches!(parse_level("INFO"), Some(Level::Info)) {
            fail("parse_level(\"INFO\") should give Some(Level::Info)");
            return;
        }
        if !matches!(parse_level("WARN"), Some(Level::Warn)) {
            fail("parse_level(\"WARN\") should give Some(Level::Warn)");
            return;
        }
        if !matches!(parse_level("ERROR"), Some(Level::Error)) {
            fail("parse_level(\"ERROR\") should give Some(Level::Error)");
            return;
        }
        for word in ["Warn", "DEBUG", "NOTICE", ""] {
            if !matches!(parse_level(word), None) {
                fail(&format!("parse_level({word:?}) should give None: only INFO, WARN and ERROR, in capitals, are levels"));
                return;
            }
        }
    }
"#;

const FIELDS: &str = r#"
    #[test]
    fn fields() {
        let cases = [
            ("09:15:02 WARN nginx: upstream timed out", "09:15:02", "WARN", "nginx", "upstream timed out"),
            ("23:59:59 INFO backup: done", "23:59:59", "INFO", "backup", "done"),
            ("00:00:01 ERROR db: disk: full", "00:00:01", "ERROR", "db", "disk: full"),
        ];
        for (line, time, level, source, message) in cases {
            let Some(entry) = parse_line(line) else {
                fail(&format!("parse_line({line:?}) should give Some(Entry …), but gives None"));
                return;
            };
            let call = format!("parse_line({line:?})");
            if !check_eq(entry.time.as_str(), time, &format!("the time of {call}")) {
                return;
            }
            let level_ok = match level {
                "INFO" => matches!(entry.level, Level::Info),
                "WARN" => matches!(entry.level, Level::Warn),
                _ => matches!(entry.level, Level::Error),
            };
            if !level_ok {
                fail(&format!("the level of {call} should be the {level} variant of Level"));
                return;
            }
            if !check_eq(entry.source.as_str(), source, &format!("the source of {call}")) {
                return;
            }
            if !check_eq(entry.message.as_str(), message, &format!("the message of {call}")) {
                return;
            }
        }
    }
"#;

const BAD: &str = r#"
    #[test]
    fn bad_lines() {
        let cases = [
            ("", "it's empty"),
            ("09:15:02", "it has too few parts"),
            ("09:15:02 WARN", "it has too few parts"),
            ("09:15:02 NOTICE nginx: x", "NOTICE isn't a level"),
            ("09:15:02 warn nginx: x", "levels are in capitals"),
            ("09:15:02 WARN nginx upstream timed out", "it has no \": \""),
            ("09:15:02 WARN nginx:upstream", "it has no \": \", only a colon"),
        ];
        for (line, why) in cases {
            if parse_line(line).is_some() {
                fail(&format!("parse_line({line:?}) should give None, because {why}"));
                return;
            }
        }
    }
"#;

const SUMMARY: &str = r#"
    #[test]
    fn summary_works() {
        let cases = [
            (Level::Info, "23:59:59", "backup", "done", "[INFO] backup at 23:59:59: done"),
            (Level::Warn, "08:00:00", "disk", "91% full", "[WARN] disk at 08:00:00: 91% full"),
            (Level::Error, "12:30:45", "mail", "queue stuck", "[ERROR] mail at 12:30:45: queue stuck"),
        ];
        for (level, time, source, message, want) in cases {
            let entry = Entry {
                time: String::from(time),
                level: level,
                source: String::from(source),
                message: String::from(message),
            };
            let got: String = entry.summary();
            if !check_eq(got.as_str(), want, &format!("summary() of the entry for {want:?}")) {
                return;
            }
            check_eq(entry.source.as_str(), source, "the entry's source after summary()");
        }
    }
"#;

const SAMPLE: [&str; 6] = [
    "[WARN] nginx at 09:15:02: upstream timed out",
    "[INFO] cron at 09:15:07: nightly backup started",
    "[ERROR] db at 09:16:30: connection refused",
    "skipped: 09:17:00 DEBUG app: cache warmed",
    "skipped: 09:18:12 INFO",
    "skipped: 09:19:45 WARN disk almost full",
];

const OTHER_MAIN: &str = "
fn main() {
    report(\"12:00:00 ERROR mail: queue stuck\");
    report(\"12:00:01 WARN mail queue stuck\");
    report(\"12:00:02 TRACE x: y\");
    report(\"12:00:03 INFO dns: lookup ok: 10.0.0.1\");
}
";

const OTHER: [&str; 4] = [
    "[ERROR] mail at 12:00:00: queue stuck",
    "skipped: 12:00:01 WARN mail queue stuck",
    "skipped: 12:00:02 TRACE x: y",
    "[INFO] dns at 12:00:03: lookup ok: 10.0.0.1",
];

/// The learner's file with its `fn main()` renamed (on the same line, so
/// line numbers stay) and a main calling report with other lines added at
/// the end. None when there is no `fn main()`.
fn other_main(src: &str) -> Option<String> {
    // `fn main`, then `(` and `)`, with any spaces between (on one line).
    let code = code_only(src);
    let mut from = 0;
    let (at, end) = loop {
        let at = from + code[from..].find("fn main")?;
        from = at + 7;
        let rest = &code[from..];
        let open = rest.len() - rest.trim_start_matches([' ', '\t']).len();
        if !rest[open..].starts_with('(') {
            continue;
        }
        let inner = &rest[open + 1..];
        let close = inner.len() - inner.trim_start_matches([' ', '\t']).len();
        if inner[close..].starts_with(')') {
            break (at, from + open + 1 + close + 1);
        }
    };
    let mut out = String::with_capacity(src.len() + OTHER_MAIN.len() + 40);
    out.push_str(&src[..at]);
    out.push_str("#[allow(dead_code)] fn sample_main()");
    out.push_str(&src[end..]);
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(OTHER_MAIN);
    Some(out)
}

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

const ENUM: (&str, &str) = ("enum Level", "define enum Level above report, with the variants Info, Warn and Error");
const PARSE_LEVEL: (&str, &str) = ("fn parse_level", "write the function parse_level above report, starting with the line `fn parse_level(word: &str) -> Option<Level> {`");
const STRUCT: (&str, &str) = ("struct Entry", "define struct Entry above report, with the fields time, level, source and message");
const PARSE_LINE: (&str, &str) = ("fn parse_line", "write the function parse_line above report, starting with the line `fn parse_line(line: &str) -> Option<Entry> {`");
const SUMMARY_FN: (&str, &str) = ("fn summary", "write the method summary in impl Entry, starting with the line `fn summary(&self) -> String {`");

const KEEP_LEVEL: &str = "keep the names the lesson gives: `enum Level` with the variants `Info`, `Warn` and `Error`, and the first line `fn parse_level(word: &str) -> Option<Level>`";
const KEEP_ENTRY: &str = "keep the names the lesson gives: `enum Level` with `Info`, `Warn` and `Error`; `struct Entry` with the fields `time: String`, `level: Level`, `source: String` and `message: String`; and the first line `fn parse_line(line: &str) -> Option<Entry>`";
const KEEP_SUMMARY: &str = "keep the names the lesson gives: `struct Entry` with the fields `time: String`, `level: Level`, `source: String` and `message: String`, `enum Level` with `Info`, `Warn` and `Error`, and the first line `fn summary(&self) -> String` inside `impl Entry`";

fn main() {
    let mut lesson = Lesson::open();
    let src = lesson.source.clone();
    match goal().as_str() {
        "levels" => {
            if missing(&src, &[ENUM, PARSE_LEVEL]) {
                return;
            }
            lesson.keep_hint = KEEP_LEVEL.to_string();
            lesson.test(&src, LEVELS, "");
        }
        "fields" | "bad" => {
            if missing(&src, &[ENUM, STRUCT, PARSE_LEVEL, PARSE_LINE]) {
                return;
            }
            lesson.keep_hint = KEEP_ENTRY.to_string();
            let tests = if goal() == "fields" { FIELDS } else { BAD };
            lesson.test(&src, tests, "");
        }
        "summary" => {
            if missing(&src, &[ENUM, STRUCT, SUMMARY_FN]) {
                return;
            }
            lesson.keep_hint = KEEP_SUMMARY.to_string();
            lesson.test(&src, SUMMARY, "");
        }
        "output" => {
            let Some(ran) = lesson.run_main() else { return };
            if !expect_lines(&ran, &SAMPLE, "") {
                return;
            }
            let Some(variant) = other_main(&src) else {
                fail("keep the line `fn main() {` as the starting file has it");
                return;
            };
            lesson.keep_hint = "keep `fn report(line: &str)` as the starting file has it: the check calls it with other lines".to_string();
            let Some(ran) = lesson.run(&variant) else { return };
            if !expect_lines(&ran, &OTHER, "when the check calls report with other lines") {
                // main printed the sample, but report prints nothing or the
                // sample again: the output was typed in.
                let first = ran.lines().first().cloned();
                if first.is_none() || first.as_deref() == Some(SAMPLE[0]) {
                    fail("work each line out in report, with parse_line and summary: don't type the output into main");
                }
            }
        }
        other => fail(&format!("the check doesn't know the goal `{other}`")),
    }
}
