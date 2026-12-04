// Checks the option lesson: parse_level(word: &str) -> Option<Level> reads
// INFO, WARN and ERROR, and level_of(line: &str) -> Option<Level> reads the
// first word of a line (before the first space). main's four lines must
// print, then hidden tests call both with other text, comparing with
// matches!.
use checkkit::*;

const PARSE: &str = r#"
    #[test]
    fn parse_level_works() {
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
        for word in ["Info", "DEBUG", "", "WARN "] {
            if !matches!(parse_level(word), None) {
                fail(&format!("parse_level({word:?}) should give None: only INFO, WARN and ERROR, exactly, are levels"));
                return;
            }
        }
    }
"#;

const LEVEL_OF: &str = r#"
    #[test]
    fn level_of_works() {
        if !matches!(level_of("INFO cron started"), Some(Level::Info)) {
            fail("level_of(\"INFO cron started\") should give Some(Level::Info)");
            return;
        }
        if !matches!(level_of("WARN  two spaces"), Some(Level::Warn)) {
            fail("level_of(\"WARN  two spaces\") should give Some(Level::Warn)");
            return;
        }
        if !matches!(level_of("ERROR x"), Some(Level::Error)) {
            fail("level_of(\"ERROR x\") should give Some(Level::Error)");
            return;
        }
        for line in ["warn disk", "nothing", "", "ERROR"] {
            if !matches!(level_of(line), None) {
                fail(&format!("level_of({line:?}) should give None"));
                return;
            }
        }
    }
"#;

fn main() {
    let mut lesson = Lesson::open();
    let src = lesson.source.clone();
    for (name, first) in [
        ("parse_level", "fn parse_level(word: &str) -> Option<Level> {"),
        ("level_of", "fn level_of(line: &str) -> Option<Level> {"),
    ] {
        if !has_code(&src, &format!("fn {name}")) {
            fail(&format!("write the function {name} above main, starting with the line `{first}`"));
            return;
        }
    }
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &["Some(Warn)", "None", "Some(Error)", "None"], "") {
        return;
    }
    lesson.keep_hint = "keep `enum Level` as the lesson gives it, and the first lines `fn parse_level(word: &str) -> Option<Level>` and `fn level_of(line: &str) -> Option<Level>`".to_string();
    if !lesson.test(&src, PARSE, "") {
        return;
    }
    lesson.test(&src, LEVEL_OF, "");
}
