// Checks the match lesson: tag(level: Level) -> String gives INFO, WARN or
// ERROR, and needs_action(level: Level) -> bool is false only for Info.
// main's three lines must print, then hidden tests call both with each
// variant.
use checkkit::*;

const TESTS: &str = r#"
    #[test]
    fn tag_works() {
        let got: String = tag(Level::Warn);
        if !check_eq(got.as_str(), "WARN", "tag(Level::Warn)") {
            return;
        }
        let got: String = tag(Level::Error);
        if !check_eq(got.as_str(), "ERROR", "tag(Level::Error)") {
            return;
        }
        let got: String = tag(Level::Info);
        check_eq(got.as_str(), "INFO", "tag(Level::Info)");
    }

    #[test]
    fn needs_action_works() {
        let got: bool = needs_action(Level::Error);
        if !check_eq(got, true, "needs_action(Level::Error)") {
            return;
        }
        let got: bool = needs_action(Level::Info);
        if !check_eq(got, false, "needs_action(Level::Info)") {
            return;
        }
        let got: bool = needs_action(Level::Warn);
        check_eq(got, true, "needs_action(Level::Warn)");
    }
"#;

fn main() {
    let mut lesson = Lesson::open();
    let src = lesson.source.clone();
    for (name, first) in [("tag", "fn tag(level: Level) -> String {"), ("needs_action", "fn needs_action(level: Level) -> bool {")] {
        if !has_code(&src, &format!("fn {name}")) {
            fail(&format!("write the function {name} above main, starting with the line `{first}`"));
            return;
        }
    }
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &["[INFO] false", "[WARN] true", "[ERROR] true"], "") {
        return;
    }
    lesson.keep_hint = "keep `enum Level` as the lesson gives it, and the first lines `fn tag(level: Level) -> String` and `fn needs_action(level: Level) -> bool`".to_string();
    lesson.test(&src, TESTS, "");
}
