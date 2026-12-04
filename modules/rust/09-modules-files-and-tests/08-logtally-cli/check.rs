// Checks the logtally-cli project, one goal per run (the goal's name is the
// check's first argument):
// - modules: hidden tests (filter "trainer_check", so the learner's own
//   tests don't run with them) call parse::parse_line and report::render by
//   their paths, from outside both modules;
// - tests: the learner's own tests (at least three) pass, and fail on three
//   broken parsers swapped in for theirs (`fn parse_line(` renamed on its
//   own line, so line numbers stay): one getting a good line's fields wrong,
//   one accepting an unknown level, one accepting too few parts;
// - text, csv: the report for a log file the check writes, named on the
//   command line, as text and with --csv;
// - usage, option, missing: no file and an unknown option give the usage
//   line on stderr and exit code 2; a missing file gives
//   "logtally: can't read <file>: <error>" on stderr and exit code 1;
// - sample: the report of the working copy's sample.log, exactly.
use checkkit::*;

const USAGE: &str = "usage: logtally <file> [--csv]";

/// Another log: two levels, two sources, a blank line, and one bad line of
/// each kind.
const OTHER_LOG: &str = "08:00:01 INFO auth: login ok
08:00:05 ERROR auth: token expired

08:01:00 INFO mail: queue empty
08:02:10 TRACE mail: polling
8:05:00 INFO auth: login ok
08:06:00 WARN mail queue full
08:07:30 INFO auth: logout
08:09:00 ERROR
";

const OTHER_TEXT: [&str; 13] = [
    "By level",
    "ERROR      1",
    "INFO       3",
    "",
    "By source",
    "auth       3",
    "mail       1",
    "",
    "Skipped lines: 4",
    "line 5: unknown level TRACE",
    "line 6: bad time 8:05:00",
    "line 7: no \": \" before the message",
    "line 9: too few parts",
];

const OTHER_CSV: [&str; 5] = [
    "section,name,count",
    "level,ERROR,1",
    "level,INFO,3",
    "source,auth,3",
    "source,mail,1",
];

const SAMPLE_TEXT: [&str; 15] = [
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
    "Skipped lines: 4",
    "line 4: unknown level DEBUG",
    "line 8: bad time 25:00:00",
    "line 12: too few parts",
    "line 13: no \": \" before the message",
];
/// The hidden tests of the modules goal. `TRAINER_LOG` (OTHER_LOG) and the
/// expected lines are put in front of them by `module_tests`.
const MODULE_TESTS: &str = r#"
    fn trainer_lines(got: Vec<String>, want: &[&str], call: &str) -> bool {
        for (i, w) in want.iter().enumerate() {
            match got.get(i) {
                None => {
                    fail(&format!("{call} gives {} lines, but should give {}: line {} should be {:?}", got.len(), want.len(), i + 1, w));
                    return false;
                }
                Some(g) if g.trim_end() != *w => {
                    fail(&format!("line {} of {call} should be {:?} but is {:?}", i + 1, w, g));
                    return false;
                }
                _ => {}
            }
        }
        if got.len() > want.len() {
            fail(&format!("{call} gives {} lines, but should give only {}: line {} is extra ({:?})", got.len(), want.len(), want.len() + 1, got[want.len()]));
            return false;
        }
        true
    }

    #[test]
    fn trainer_check_parse_line_by_its_path() {
        let line = "23:59:58 ERROR backup: disk: full";
        let call = format!("parse::parse_line({line:?})");
        let entry = match parse::parse_line(line) {
            Ok(entry) => entry,
            Err(error) => {
                fail(&format!("{call} should give Ok(Entry …), but gives the error {error}"));
                return;
            }
        };
        if !check_eq(entry.time.as_str(), "23:59:58", &format!("the time of {call}")) {
            return;
        }
        if !check_eq(entry.hour, 23, &format!("the hour of {call}")) {
            return;
        }
        if !matches!(entry.level, parse::Level::Error) {
            fail(&format!("the level of {call} should be Level::Error"));
            return;
        }
        if !check_eq(entry.source.as_str(), "backup", &format!("the source of {call}")) {
            return;
        }
        if !check_eq(entry.message.as_str(), "disk: full", &format!("the message of {call}")) {
            return;
        }
        let bad = [
            ("09:15:02", "TooFewParts"),
            ("09:15:02 NOTICE app: x", "UnknownLevel"),
            ("24:00:00 INFO app: x", "BadTime"),
            ("09:15:02 INFO app x", "NoMessage"),
        ];
        for (line, variant) in bad {
            let got = parse::parse_line(line);
            let ok = match variant {
                "TooFewParts" => matches!(got, Err(parse::ParseError::TooFewParts)),
                "UnknownLevel" => matches!(got, Err(parse::ParseError::UnknownLevel(_))),
                "BadTime" => matches!(got, Err(parse::ParseError::BadTime(_))),
                _ => matches!(got, Err(parse::ParseError::NoMessage)),
            };
            if !ok {
                fail(&format!("parse::parse_line({line:?}) should give Err(ParseError::{variant} …)"));
                return;
            }
        }
    }

    #[test]
    fn trainer_check_render_by_its_path() {
        let got: Vec<String> = report::render(&report::Text, TRAINER_LOG);
        if !trainer_lines(got, &TRAINER_TEXT, "report::render(&report::Text, log) for another log") {
            return;
        }
        let got: Vec<String> = report::render(&report::Csv, TRAINER_LOG);
        trainer_lines(got, &TRAINER_CSV, "report::render(&report::Csv, log) for another log");
    }
"#;

fn module_tests() -> String {
    format!(
        "    const TRAINER_LOG: &str = {:?};\n    const TRAINER_TEXT: [&str; {}] = {:?};\n    const TRAINER_CSV: [&str; {}] = {:?};\n{}",
        OTHER_LOG,
        OTHER_TEXT.len(),
        OTHER_TEXT,
        OTHER_CSV.len(),
        OTHER_CSV,
        MODULE_TESTS
    )
}

/// The broken parsers, each with what the learner's tests should notice.
const BROKEN: [(&str, &str); 3] = [
    (
        "match trainer_real_parse_line(line) { Ok(e) => Ok(Entry { time: format!(\"{}x\", e.time), hour: e.hour + 1, level: match e.level { Level::Info => Level::Warn, Level::Warn => Level::Error, Level::Error => Level::Info }, source: format!(\"{}x\", e.source), message: format!(\"{}x\", e.message) }), Err(x) => Err(x) }",
        "your tests didn't notice a parse_line that gets a good line's fields wrong: in your test of a good line, check what parse_line gives (its level, source or message) with assert_eq!, not only that it works",
    ),
    (
        "match trainer_real_parse_line(line) { Err(ParseError::UnknownLevel(_)) => Ok(Entry { time: String::from(\"09:00:00\"), hour: 9, level: Level::Info, source: String::from(\"app\"), message: String::from(\"ok\") }), other => other }",
        "your tests didn't notice a parse_line that accepts an unknown level: test that a line with a good time and a level such as DEBUG gives an error",
    ),
    (
        "match trainer_real_parse_line(line) { Err(ParseError::TooFewParts) => Ok(Entry { time: String::from(\"09:00:00\"), hour: 9, level: Level::Info, source: String::from(\"app\"), message: String::from(\"ok\") }), other => other }",
        "your tests didn't notice a parse_line that accepts a line with too few parts: test that a line such as `09:15:02` gives an error",
    ),
];

/// The source with the learner's `fn parse_line(` (outside comments and
/// strings) turned into a broken parser followed by the learner's own,
/// renamed, on the same line. None when there is no `fn parse_line(`.
fn with_broken_parser(src: &str, body: &str) -> Option<String> {
    let code = code_only(src);
    let mut from = 0;
    loop {
        let at = from + code[from..].find("fn parse_line(")?;
        from = at + 14;
        if code[..at].chars().next_back().is_some_and(|c| c.is_alphanumeric() || c == '_') {
            continue;
        }
        return Some(format!(
            "{}fn parse_line(line: &str) -> Result<Entry, ParseError> {{ {body} }} #[allow(dead_code)] fn trainer_real_parse_line({}",
            &src[..at],
            &src[at + 14..]
        ));
    }
}

/// Says what's wrong with a run that should fail: nothing on standard
/// output, `err` on standard error, and exit code `code`. `what` names the
/// run. With `path` given, `err` is only the start of the line (ending in
/// `:`, as lines are compared with their ends trimmed), which must be
/// followed by a space and the error; the path is shown as `<file>` in
/// messages, as a scratch path can be long.
fn judge_error(ran: &Ran, what: &str, code: i32, err: &str, path: Option<&str>) -> bool {
    if ran.timed_out || ran.overflowed {
        fail(&format!("{what}, your program didn't end by itself: is there a loop that never ends?"));
        return false;
    }
    if let Some((msg, _)) = panic_message(&ran.stderr) {
        fail(&format!("{what}, your program panicked ({}): print a message with eprintln! and end it with std::process::exit instead", short(&msg, 80)));
        return false;
    }
    let hide = |l: &str| match path {
        Some(p) => l.replace(p, "<file>"),
        None => l.to_string(),
    };
    let stderr: Vec<String> = ran.stderr.lines().map(|l| l.trim_end().to_string()).filter(|l| !l.is_empty()).collect();
    let fits = |l: &str| match path {
        Some(_) => l.strip_prefix(err).is_some_and(|rest| rest.starts_with(' ') && !rest.trim().is_empty()),
        None => l == err,
    };
    let shown = match path {
        Some(_) => format!("{} <the error>", hide(err)),
        None => err.to_string(),
    };
    if !stderr.iter().any(|l| fits(l)) {
        let started = stderr.iter().find(|l| path.is_some() && l.starts_with(err));
        if ran.lines().iter().any(|l| fits(l)) {
            fail(&format!("{what}, `{shown}` should go to standard error: print it with eprintln!, not println!"));
        } else if let Some(line) = started {
            let rest = &line[err.len()..];
            if rest.trim().is_empty() {
                fail(&format!("{what}, your program printed `{}` with no error after it: add the error, shown with {{}}", short(&hide(line), 100)));
            } else {
                fail(&format!("{what}, your program should print `{shown}`, with a space after the colon, but printed `{}`", short(&hide(line), 100)));
            }
        } else if let Some(first) = stderr.first() {
            fail(&format!("{what}, your program should print `{shown}` on standard error, but printed `{}`", short(&hide(first), 100)));
        } else {
            fail(&format!("{what}, your program should print `{shown}` on standard error, with eprintln!, but printed nothing there"));
        }
        return false;
    }
    if let Some(first) = ran.lines().first() {
        fail(&format!("{what}, your program should print nothing on standard output (only its message, on standard error), but printed `{}`", short(first, 80)));
        return false;
    }
    if ran.code != Some(code) {
        let got = match ran.code {
            Some(c) => format!("exit code {c}"),
            None => "no exit code (it was stopped)".to_string(),
        };
        fail(&format!("{what}, your program should end with exit code {code}, but it ended with {got}: end it with std::process::exit({code})"));
        return false;
    }
    true
}

/// Reports a report that came out as the sample's whatever file was named.
fn sample_regardless(ran: &Ran) {
    let first = ran.lines();
    if first.len() >= 4 && first[3] == SAMPLE_TEXT[3] {
        fail("read the file named on the command line, args[1], not sample.log itself");
    }
}

const KEEP_MODULES: &str = "keep the names the starting file has, in mod parse: `pub fn parse_line(line: &str) -> Result<Entry, ParseError>`, `Level`, `ParseError` and `Entry` with its fields, all pub; and in mod report: `pub fn render<O: Output>(out: &O, log: &str) -> Vec<String>`, `Text` and `Csv`, all pub";

fn main() {
    let mut lesson = Lesson::open();
    let src = lesson.source.clone();
    lesson.keep_hint = KEEP_MODULES.to_string();
    match goal().as_str() {
        "modules" => {
            if !has_code(&src, "mod parse") || !has_code(&src, "mod report") {
                fail("sort the code into two modules: `mod parse { … }` for Level, Entry, ParseError and the parse functions, and `mod report { … }` for the counting, the tables, Output, Text, Csv and render");
                return;
            }
            lesson.test(&src, &module_tests(), "trainer_check");
        }
        "tests" => {
            let written = count_code(&src, "#[test]");
            if written < 3 {
                fail(&format!("write at least three tests of parse::parse_line in a #[cfg(test)] mod tests, each marked #[test]: there {} {written} so far", if written == 1 { "is" } else { "are" }));
                return;
            }
            let Some(ran) = lesson.run_tests(&src, &[]) else { return };
            let results = test_results(&ran.stdout);
            if results.len() < 3 {
                fail(&format!("cargo test ran {} of your tests: write at least three, each marked #[test], inside #[cfg(test)] mod tests", results.len()));
                return;
            }
            for (name, passed) in &results {
                if !passed {
                    let why = match test_panic(&ran.stdout, name) {
                        Some((msg, line)) if line > 0 => format!(" (line {line}: {})", short(&msg, 100)),
                        Some((msg, _)) => format!(" ({})", short(&msg, 100)),
                        None => String::new(),
                    };
                    fail(&format!("your test {name} fails on your own code{why}: a test should pass on code that works"));
                    return;
                }
            }
            for (body, message) in BROKEN {
                let Some(broken) = with_broken_parser(&src, body) else {
                    fail("keep the line `pub fn parse_line(line: &str) -> Result<Entry, ParseError> {` in mod parse");
                    return;
                };
                let Some(ran) = lesson.run_tests(&broken, &[]) else { return };
                if test_results(&ran.stdout).iter().all(|(_, passed)| *passed) {
                    fail(message);
                    return;
                }
            }
        }
        "text" | "csv" => {
            let Some(path) = lesson.scratch_file("other.log", OTHER_LOG) else { return };
            let path = path.to_string_lossy().into_owned();
            if goal() == "text" {
                let Some(ran) = lesson.run_with(&src, &[path.as_str()]) else { return };
                if !expect_lines(&ran, &OTHER_TEXT, "for another log file named on the command line") {
                    sample_regardless(&ran);
                }
            } else {
                let Some(ran) = lesson.run_with(&src, &[path.as_str(), "--csv"]) else { return };
                if !expect_lines(&ran, &OTHER_CSV, "for another log file, with --csv") {
                    sample_regardless(&ran);
                }
            }
        }
        "usage" => {
            let Some(ran) = lesson.run_raw_with(&src, &[]) else { return };
            judge_error(&ran, "with no file named", 2, USAGE, None);
        }
        "option" => {
            let lists: [&[&str]; 3] = [&["sample.log", "--json"], &["sample.log", "csv"], &["sample.log", "--csv", "x"]];
            for args in lists {
                let Some(ran) = lesson.run_raw_with(&src, args) else { return };
                if !judge_error(&ran, &format!("with the arguments {}", args.join(" ")), 2, USAGE, None) {
                    return;
                }
            }
        }
        "missing" => {
            let Some(dir) = lesson.scratch_dir() else { return };
            let missing = dir.join("no-such.log");
            let _ = std::fs::remove_file(&missing);
            let missing = missing.to_string_lossy().into_owned();
            let Some(ran) = lesson.run_raw_with(&src, &[missing.as_str()]) else { return };
            let start = format!("logtally: can't read {missing}:");
            judge_error(&ran, "with a file that doesn't exist", 1, &start, Some(missing.as_str()));
        }
        "sample" => {
            let Some(ran) = lesson.run_with(&src, &["sample.log"]) else { return };
            expect_lines(&ran, &SAMPLE_TEXT, "with sample.log");
        }
        other => fail(&format!("the check doesn't know the goal `{other}`")),
    }
}
