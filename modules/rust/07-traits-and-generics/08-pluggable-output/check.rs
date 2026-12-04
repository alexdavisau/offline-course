// Checks the pluggable-output project (logtally), one goal per run (the
// goal's name is the check's first argument): Display for Level and
// ParseError (replacing name and describe), render(&Text, …) and
// render(&Csv, …) on the sample and other logs by hidden tests, render with
// two Output types of the check's own (so it must be generic and use
// header, section and footer), the program's output with csv false and
// true (set_let), and a copy whose main is swapped for one rendering
// another log, so typed-in output fails.
use checkkit::*;

/// Hidden-test helper: compares render's lines with the lines wanted,
/// reporting the first difference.
const SAME: &str = r#"
    fn same(got: Vec<String>, want: &[&str], call: &str) -> bool {
        for (i, w) in want.iter().enumerate() {
            match got.get(i) {
                None => {
                    fail(&format!("{call} gives {} lines, but should give {}: line {} should be `{w}`", got.len(), want.len(), i + 1));
                    return false;
                }
                Some(g) if g.trim_end() != *w => {
                    fail(&format!("line {} of {call} should be `{w}` but is `{}`", i + 1, g.trim_end()));
                    return false;
                }
                _ => {}
            }
        }
        if got.len() > want.len() {
            fail(&format!("{call} gives {} lines, but should give only {}: line {} is extra (`{}`)", got.len(), want.len(), want.len() + 1, got[want.len()]));
            return false;
        }
        true
    }

    const OTHER: &str = "07:00:00 INFO web: started
07:00:05 INFO web: listening on :80
07:01:10 ERROR scheduler: worker lost

07:02:00 TRACE web: tick
07:02:30 WARN scheduler: backlog 120
7:03:00 INFO web: request done
07:04:00 WARN
23:59:59 INFO auth: token refreshed: ok";
"#;

const DISPLAY: &str = r#"
    #[test]
    fn display() {
        for (level, want) in [(Level::Info, "INFO"), (Level::Warn, "WARN"), (Level::Error, "ERROR")] {
            let got: String = level.to_string();
            if !check_eq(got.as_str(), want, &format!("Level::{}.to_string()", if want == "INFO" { "Info" } else if want == "WARN" { "Warn" } else { "Error" })) {
                return;
            }
            if !check_eq(format!("[{}]", level), format!("[{want}]"), &format!("format!(\"[{{}}]\", …) of the {want} level")) {
                return;
            }
        }
        let cases = [
            (ParseError::TooFewParts, "too few parts", "ParseError::TooFewParts"),
            (ParseError::BadTime(String::from("25:00:00")), "bad time 25:00:00", "ParseError::BadTime(\"25:00:00\")"),
            (ParseError::BadTime(String::from("9:15")), "bad time 9:15", "ParseError::BadTime(\"9:15\")"),
            (ParseError::UnknownLevel(String::from("DEBUG")), "unknown level DEBUG", "ParseError::UnknownLevel(\"DEBUG\")"),
            (ParseError::UnknownLevel(String::from("trace")), "unknown level trace", "ParseError::UnknownLevel(\"trace\")"),
            (ParseError::NoMessage, "no \": \" before the message", "ParseError::NoMessage"),
        ];
        for (error, want, name) in cases {
            let got: String = error.to_string();
            if !check_eq(got.as_str(), want, &format!("{name}.to_string()")) {
                return;
            }
            if !check_eq(format!("{}", error), want.to_string(), &format!("format!(\"{{}}\", {name})")) {
                return;
            }
        }
    }
"#;

const TEXT: &str = r#"
    #[test]
    fn text() {
        let want = [
            "By level", "ERROR      2", "INFO       4", "WARN       3", "",
            "By source", "cron       2", "db         3", "nginx      4", "",
            "Skipped lines: 4",
            "line 4: unknown level DEBUG",
            "line 8: bad time 25:00:00",
            "line 12: too few parts",
            "line 13: no \": \" before the message",
        ];
        if !same(render(&Text, LOG), &want, "render(&Text, LOG)") {
            return;
        }
        let want = [
            "By level", "ERROR      1", "INFO       3", "WARN       1", "",
            "By source", "auth       1", "scheduler   2", "web        2", "",
            "Skipped lines: 3",
            "line 5: unknown level TRACE",
            "line 7: bad time 7:03:00",
            "line 8: too few parts",
        ];
        if !same(render(&Text, OTHER), &want, "render(&Text, …) for another log") {
            return;
        }
        let want = ["By level", "WARN       1", "", "By source", "disk       1", "", "Skipped lines: 0"];
        if !same(render(&Text, "12:00:00 WARN disk: 91% full"), &want, "render(&Text, \"12:00:00 WARN disk: 91% full\")") {
            return;
        }
        let want = ["By level", "", "By source", "", "Skipped lines: 0"];
        same(render(&Text, ""), &want, "render(&Text, \"\")");
    }
"#;

const CSV: &str = r#"
    #[test]
    fn csv() {
        let want = [
            "section,name,count",
            "level,ERROR,2", "level,INFO,4", "level,WARN,3",
            "source,cron,2", "source,db,3", "source,nginx,4",
        ];
        if !same(render(&Csv, LOG), &want, "render(&Csv, LOG)") {
            return;
        }
        let want = [
            "section,name,count",
            "level,ERROR,1", "level,INFO,3", "level,WARN,1",
            "source,auth,1", "source,scheduler,2", "source,web,2",
        ];
        if !same(render(&Csv, OTHER), &want, "render(&Csv, …) for another log") {
            return;
        }
        same(render(&Csv, ""), &["section,name,count"], "render(&Csv, \"\")");
    }
"#;

const GENERIC: &str = r#"
    // Two Output types of the check's own.
    struct Totals;

    impl Output for Totals {
        fn section(&self, title: &str, counts: &HashMap<String, u32>) -> Vec<String> {
            let mut total = 0;
            for (_, count) in counts {
                total += *count;
            }
            vec![format!("{title}={total}")]
        }
    }

    struct Framed;

    impl Output for Framed {
        fn header(&self) -> Option<String> {
            Some(String::from("start"))
        }

        fn section(&self, title: &str, counts: &HashMap<String, u32>) -> Vec<String> {
            vec![format!("{title}: {} names", counts.len())]
        }

        fn footer(&self, skipped: &[String]) -> Vec<String> {
            vec![format!("end, {} skipped", skipped.len())]
        }
    }

    #[test]
    fn generic() {
        if !same(render(&Totals, LOG), &["level=9", "source=9"], "render for an Output that writes only section (a type of the check's own)") {
            return;
        }
        if !same(render(&Totals, OTHER), &["level=5", "source=5"], "render for an Output that writes only section, on another log") {
            return;
        }
        same(
            render(&Framed, LOG),
            &["start", "level: 3 names", "source: 3 names", "end, 4 skipped"],
            "render for an Output with its own header and footer (a type of the check's own)",
        );
    }
"#;

const SAMPLE: [&str; 15] = [
    "By level", "ERROR      2", "INFO       4", "WARN       3", "",
    "By source", "cron       2", "db         3", "nginx      4", "",
    "Skipped lines: 4",
    "line 4: unknown level DEBUG",
    "line 8: bad time 25:00:00",
    "line 12: too few parts",
    "line 13: no \": \" before the message",
];

const SAMPLE_CSV: [&str; 7] = [
    "section,name,count",
    "level,ERROR,2", "level,INFO,4", "level,WARN,3",
    "source,cron,2", "source,db,3", "source,nginx,4",
];

const OTHER_MAIN: &str = r#"
fn main() {
    let other = "08:00:00 ERROR backup: disk full
08:00:01 ERROR backup: retry failed
08:30:00 INFO mail: sent 12

8:45:00 INFO mail: sent 3
08:50:00 FATAL mail: gone
09:00:00 WARN printer: low toner";
    for line in render(&Text, other) {
        println!("{line}");
    }
    println!("---");
    for line in render(&Csv, other) {
        println!("{line}");
    }
}
"#;

const OTHER: [&str; 21] = [
    "By level", "ERROR      2", "INFO       1", "WARN       1", "",
    "By source", "backup     2", "mail       1", "printer    1", "",
    "Skipped lines: 2",
    "line 5: bad time 8:45:00",
    "line 6: unknown level FATAL",
    "---",
    "section,name,count",
    "level,ERROR,2", "level,INFO,1", "level,WARN,1",
    "source,backup,2", "source,mail,1", "source,printer,1",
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

const TRAIT: (&str, &str) = ("trait Output", "write the trait Output, with header, section and footer, as the lesson gives them");
const TEXT_IMPL: (&str, &str) = ("impl Output for Text", "write struct Text and impl Output for Text");
const CSV_IMPL: (&str, &str) = ("impl Output for Csv", "write struct Csv and impl Output for Csv");
const RENDER: (&str, &str) = ("fn render", "write the function render, starting with the line `fn render<O: Output>(out: &O, log: &str) -> Vec<String> {`");

const KEEP: &str = "keep the names the lesson gives: the trait Output with `fn header(&self) -> Option<String>`, `fn section(&self, title: &str, counts: &HashMap<String, u32>) -> Vec<String>` and `fn footer(&self, _skipped: &[String]) -> Vec<String>`, header and footer with defaults; `struct Text;`, `struct Csv;`; and render generic, `fn render<O: Output>(out: &O, log: &str) -> Vec<String>`";

fn main() {
    let mut lesson = Lesson::open();
    let src = lesson.source.clone();
    let tests = |body: &str| format!("{SAME}{body}");
    match goal().as_str() {
        "display" => {
            if missing(&src, &[
                ("Display for Level", "write impl fmt::Display for Level, giving INFO, WARN or ERROR"),
                ("Display for ParseError", "write impl fmt::Display for ParseError, giving the texts describe gave"),
            ]) {
                return;
            }
            if has_code(&src, "fn name(") || has_code(&src, "fn describe(") {
                fail("Display replaces Level's name and ParseError's describe: delete both, and use {} or .to_string() where they were called");
                return;
            }
            lesson.keep_hint = "keep `enum Level` with Info, Warn and Error, and `enum ParseError` with TooFewParts, BadTime(String), UnknownLevel(String) and NoMessage, as the starting file has them".to_string();
            lesson.test(&src, &tests(DISPLAY), "");
        }
        "text" | "csv" => {
            let imp = if goal() == "text" { TEXT_IMPL } else { CSV_IMPL };
            if missing(&src, &[TRAIT, imp, RENDER]) {
                return;
            }
            lesson.keep_hint = KEEP.to_string();
            let body = if goal() == "text" { TEXT } else { CSV };
            lesson.test(&src, &tests(body), "");
        }
        "generic" => {
            if missing(&src, &[TRAIT, RENDER]) {
                return;
            }
            lesson.keep_hint = format!("{KEEP}. The check calls render with Output types of its own, so render must take any type with Output");
            lesson.test(&src, &tests(GENERIC), "");
        }
        "output" => {
            let Some(ran) = lesson.run_main() else { return };
            if !expect_lines(&ran, &SAMPLE, "") {
                return;
            }
            let Some(variant) = set_let(&src, "csv", "true") else {
                fail("start main with the line `let csv = false;`, as the lesson gives it: the check sets it to true");
                return;
            };
            let Some(ran) = lesson.run(&variant) else { return };
            expect_lines(&ran, &SAMPLE_CSV, "with csv = true");
        }
        "other" => {
            if missing(&src, &[TEXT_IMPL, CSV_IMPL, RENDER]) {
                return;
            }
            let Some(variant) = swap_main(&src, OTHER_MAIN) else {
                fail("keep the line `fn main() {` as the lesson gives it");
                return;
            };
            lesson.keep_hint = KEEP.to_string();
            let Some(ran) = lesson.run(&variant) else { return };
            expect_lines(&ran, &OTHER, "when the check renders another log, as text and as CSV");
        }
        other => fail(&format!("the check doesn't know the goal `{other}`")),
    }
}
