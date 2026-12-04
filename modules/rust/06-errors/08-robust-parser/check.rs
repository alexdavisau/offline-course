// Checks the robust-parser project (logtally), one goal per run (the goal's
// name is the check's first argument): parse_time, parse_line's errors by
// variant (matches!), good lines with their hour, ParseError::describe, the
// report with its skipped part (the sample, then a copy whose main is
// swapped for one calling report with other logs, so typed-in output
// fails), and that parse_line, count_levels, count_sources and skipped_lines never
// panic on odd text (each call wrapped in catch_unwind), nor parse_time on
// each odd line's first word.
use checkkit::*;

const TIME: &str = r#"
    #[test]
    fn times() {
        for (text, hour) in [("09:15:02", 9), ("23:59:59", 23), ("00:00:00", 0), ("12:30:45", 12)] {
            match parse_time(text) {
                Ok(h) => {
                    if !check_eq(h, hour, &format!("parse_time({text:?}) gives Ok of the hour, so it")) {
                        return;
                    }
                }
                Err(e) => {
                    fail(&format!("parse_time({text:?}) should give Ok({hour}), but gives Err({e:?})"));
                    return;
                }
            }
        }
        let bad = [
            ("99:00:00", "the hour is over 23"),
            ("24:00:00", "the hour is over 23"),
            ("12:60:00", "the minutes are over 59"),
            ("12:00:60", "the seconds are over 59"),
            ("9:15", "it has two parts, not three"),
            ("ab:cd:ef", "those aren't digits"),
            ("", "it's empty"),
            ("12:00:00:00", "it has four parts"),
            ("12-00-00", "it has no colons"),
            ("9:15:02", "the hour has one digit, not two"),
            ("09:5:02", "the minutes have one digit, not two"),
            ("+9:15:02", "+9 isn't two digits"),
            ("09:5:002", "the minutes have one digit and the seconds three"),
        ];
        for (text, why) in bad {
            let ok = match parse_time(text) {
                Err(ParseError::BadTime(t)) => t.as_str() == text,
                _ => false,
            };
            if !ok {
                let got = match parse_time(text) {
                    Ok(h) => format!("Ok({h})"),
                    Err(e) => format!("Err({e:?})"),
                };
                fail(&format!("parse_time({text:?}) should give Err(BadTime({text:?})), because {why}, but gives {got}"));
                return;
            }
        }
    }
"#;

const ERRORS: &str = r#"
    fn got(line: &str) -> String {
        match parse_line(line) {
            Ok(_) => String::from("Ok(an entry)"),
            Err(e) => format!("Err({e:?})"),
        }
    }

    #[test]
    fn errors() {
        for line in ["", "09:15:02", "09:15:02 WARN"] {
            if !matches!(parse_line(line), Err(ParseError::TooFewParts)) {
                fail(&format!("parse_line({line:?}) should give Err(TooFewParts), but gives {}", got(line)));
                return;
            }
        }
        for (line, time) in [("25:00:00 INFO cron: x", "25:00:00"), ("9:15 WARN db: slow", "9:15"), ("ab:cd:ef ERROR db: x", "ab:cd:ef"), ("25:00:00 DEBUG x: y", "25:00:00")] {
            let ok = match parse_line(line) {
                Err(ParseError::BadTime(t)) => t.as_str() == time,
                _ => false,
            };
            if !ok {
                fail(&format!("parse_line({line:?}) should give Err(BadTime({time:?})), but gives {}", got(line)));
                return;
            }
        }
        for (line, word) in [("09:15:02 DEBUG app: x", "DEBUG"), ("09:15:02 warn app: x", "warn"), ("10:00:00 NOTICE a: b", "NOTICE")] {
            let ok = match parse_line(line) {
                Err(ParseError::UnknownLevel(w)) => w.as_str() == word,
                _ => false,
            };
            if !ok {
                fail(&format!("parse_line({line:?}) should give Err(UnknownLevel({word:?})), but gives {}", got(line)));
                return;
            }
        }
        for line in ["09:15:02 WARN nginx upstream timed out", "09:15:02 WARN nginx:upstream", "09:15:02 WARN nginx"] {
            if !matches!(parse_line(line), Err(ParseError::NoMessage)) {
                fail(&format!("parse_line({line:?}) should give Err(NoMessage), but gives {}", got(line)));
                return;
            }
        }
    }
"#;

const GOOD: &str = r#"
    #[test]
    fn good_lines() {
        let cases = [
            ("09:15:02 WARN nginx: upstream timed out", "09:15:02", 9, "WARN", "nginx", "upstream timed out"),
            ("23:59:59 INFO backup: done", "23:59:59", 23, "INFO", "backup", "done"),
            ("00:00:01 ERROR db: disk: full", "00:00:01", 0, "ERROR", "db", "disk: full"),
        ];
        for (line, time, hour, level, source, message) in cases {
            let entry = match parse_line(line) {
                Ok(entry) => entry,
                Err(e) => {
                    fail(&format!("parse_line({line:?}) should give Ok(Entry …), but gives Err({e:?})"));
                    return;
                }
            };
            let call = format!("parse_line({line:?})");
            if !check_eq(entry.time.as_str(), time, &format!("the time of {call}")) {
                return;
            }
            if !check_eq(entry.hour, hour, &format!("the hour of {call}")) {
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

const DESCRIBE: &str = r#"
    #[test]
    fn describe_works() {
        let cases = [
            (ParseError::TooFewParts, "too few parts"),
            (ParseError::BadTime(String::from("7:5")), "bad time 7:5"),
            (ParseError::UnknownLevel(String::from("TRACE")), "unknown level TRACE"),
            (ParseError::NoMessage, "no \": \" before the message"),
        ];
        for (error, want) in cases {
            let call = format!("{error:?}.describe()");
            let got: String = error.describe();
            if !check_eq(got.as_str(), want, &call) {
                return;
            }
        }
    }
"#;

const PANIC: &str = r#"
    const ODD: [&str; 18] = [
        "",
        "   ",
        "\t",
        "é",
        "09:15",
        ":",
        "::",
        "09:15:02 WARN",
        "09:15:02 WARN nginx",
        "09:15:02  WARN nginx: x",
        "ééééééééé WARN x: y",
        "09:1é:00 INFO a: b",
        "09:15:02 WARN ü: ö",
        "日本語のログ 行",
        "09:15:02 WARN nginx: ",
        " 09:15:02 INFO a: b",
        "0é:5:02 INFO a: b",
        "09:1é:0 INFO a: b",
    ];

    #[test]
    fn never_panics() {
        std::panic::set_hook(Box::new(|_| {}));
        for line in ODD {
            if std::panic::catch_unwind(|| {
                let _ = parse_line(line);
            })
            .is_err()
            {
                fail(&format!("parse_line({line:?}) stopped with a panic: it must give an Err (or an entry) for any text"));
                return;
            }
        }
        for line in ODD {
            let first = match line.split_once(' ') {
                Some((word, _)) => word,
                None => line,
            };
            if std::panic::catch_unwind(|| {
                let _ = parse_time(first);
            })
            .is_err()
            {
                fail(&format!("parse_time({first:?}) stopped with a panic: it must give an Err for any text"));
                return;
            }
        }
        let mut log = String::new();
        for line in ODD {
            log.push_str(line);
            log.push('\n');
        }
        let log = log.as_str();
        if std::panic::catch_unwind(|| {
            let _ = count_levels(log);
            let _ = count_sources(log);
        })
        .is_err()
        {
            fail("count_levels or count_sources stopped with a panic on a log of odd lines");
            return;
        }
        if std::panic::catch_unwind(|| {
            let _ = skipped_lines(log);
        })
        .is_err()
        {
            fail("skipped_lines stopped with a panic on a log of odd lines");
        }
    }
"#;

const SAMPLE: [&str; 14] = [
    "By level",
    "ERROR      2",
    "INFO       4",
    "WARN       3",
    "",
    "By source",
    "cron       2",
    "db         3",
    "nginx      4",
    "",
    "Skipped lines: 3",
    "line 4: unknown level DEBUG",
    "line 8: no \": \" before the message",
    "line 13: too few parts",
];

const OTHER_MAIN: &str = r#"
fn main() {
    report("23:59:59 ERROR mail: queue stuck
   
24:00:00 INFO mail: late
00:00:01 INFO dns: lookup ok: 10.0.0.1
12:00:00 TRACE x: y
12:00:01 ERROR
12:00:02 WARN dns lookup slow
9:15 INFO dns: short time

00:30:00 INFO mail: sent");
    println!("=====");
    report("08:00:00 WARN disk: 91% full");
}
"#;

const OTHER: [&str; 22] = [
    "By level",
    "ERROR      1",
    "INFO       2",
    "",
    "By source",
    "dns        1",
    "mail       2",
    "",
    "Skipped lines: 5",
    "line 3: bad time 24:00:00",
    "line 5: unknown level TRACE",
    "line 6: too few parts",
    "line 7: no \": \" before the message",
    "line 8: bad time 9:15",
    "=====",
    "By level",
    "WARN       1",
    "",
    "By source",
    "disk       1",
    "",
    "Skipped lines: 0",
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

const ENUM: (&str, &str) = ("enum ParseError", "define enum ParseError above report, with #[derive(Debug)] and the variants TooFewParts, BadTime(String), UnknownLevel(String) and NoMessage");
const PARSE_TIME: (&str, &str) = ("fn parse_time", "write the function parse_time above report, starting with the line `fn parse_time(text: &str) -> Result<u32, ParseError> {`");
const DESCRIBE_FN: (&str, &str) = ("fn describe", "write the method describe in impl ParseError, starting with the line `fn describe(&self) -> String {`");
const SKIPPED: (&str, &str) = ("fn skipped_lines", "write the function skipped_lines above report, starting with the line `fn skipped_lines(log: &str) -> Vec<String> {`");
const RESULT: (&str, &str) = ("Result<Entry, ParseError>", "change parse_line's first line to `fn parse_line(line: &str) -> Result<Entry, ParseError> {`, then follow the compiler's messages to each place that calls it");
const OK_OR: (&str, &str) = (".ok_or", "in parse_line, turn each split_once's Option into a Result with .ok_or and pass the error on with ?");

const KEEP_TIME: &str = "keep the names the lesson gives: `#[derive(Debug)] enum ParseError` with `TooFewParts`, `BadTime(String)`, `UnknownLevel(String)` and `NoMessage`, and the first line `fn parse_time(text: &str) -> Result<u32, ParseError>`";
const KEEP_LINE: &str = "keep the names the lesson gives: `#[derive(Debug)] enum ParseError` with `TooFewParts`, `BadTime(String)`, `UnknownLevel(String)` and `NoMessage`; `struct Entry` with the fields `time: String`, `hour: u32`, `level: Level`, `source: String` and `message: String`; `enum Level` with `Info`, `Warn` and `Error`; and the first line `fn parse_line(line: &str) -> Result<Entry, ParseError>`";
const KEEP_DESCRIBE: &str = "keep the names the lesson gives: `#[derive(Debug)] enum ParseError` with `TooFewParts`, `BadTime(String)`, `UnknownLevel(String)` and `NoMessage`, and the first line `fn describe(&self) -> String` inside `impl ParseError`";
const KEEP_ALL: &str = "keep the first lines `fn parse_line(line: &str) -> Result<Entry, ParseError>`, `fn count_levels(log: &str) -> HashMap<String, u32>`, `fn count_sources(log: &str) -> HashMap<String, u32>` and `fn skipped_lines(log: &str) -> Vec<String>`";

fn main() {
    let mut lesson = Lesson::open();
    let src = lesson.source.clone();
    match goal().as_str() {
        "time" => {
            if missing(&src, &[ENUM, PARSE_TIME]) {
                return;
            }
            lesson.keep_hint = KEEP_TIME.to_string();
            lesson.test(&src, TIME, "");
        }
        "errors" | "good" => {
            if missing(&src, &[ENUM, PARSE_TIME, RESULT, OK_OR]) {
                return;
            }
            lesson.keep_hint = KEEP_LINE.to_string();
            let tests = if goal() == "errors" { ERRORS } else { GOOD };
            lesson.test(&src, tests, "");
        }
        "describe" => {
            if missing(&src, &[ENUM, DESCRIBE_FN]) {
                return;
            }
            lesson.keep_hint = KEEP_DESCRIBE.to_string();
            lesson.test(&src, DESCRIBE, "");
        }
        "report" => {
            if missing(&src, &[ENUM, RESULT, SKIPPED]) {
                return;
            }
            let Some(ran) = lesson.run_main() else { return };
            if !expect_lines(&ran, &SAMPLE, "") {
                return;
            }
            let Some(variant) = swap_main(&src, OTHER_MAIN) else {
                fail("keep the line `fn main() {` as the starting file has it");
                return;
            };
            lesson.keep_hint = "keep `fn report(log: &str)` as the starting file has it: the check calls it with other logs".to_string();
            let Some(ran) = lesson.run(&variant) else { return };
            if !expect_lines(&ran, &OTHER, "when the check calls report with other logs") {
                // report printed nothing, or the sample again: the output
                // was typed in.
                let lines = ran.lines();
                if lines.first().map(String::as_str) == Some("=====")
                    || lines.get(1).map(String::as_str) == Some(SAMPLE[1])
                {
                    fail("work the report out in report, from the log it's given: don't type the output in");
                }
            }
        }
        "panic" => {
            if missing(&src, &[ENUM, RESULT, SKIPPED]) {
                return;
            }
            lesson.keep_hint = KEEP_ALL.to_string();
            lesson.test(&src, PANIC, "");
        }
        other => fail(&format!("the check doesn't know the goal `{other}`")),
    }
}
