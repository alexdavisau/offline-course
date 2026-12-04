// Checks the lines-and-split lesson: count_lines(text) -> u32 counts the
// lines that aren't blank (spaces only is blank), count_words(text) -> u32
// the words. main's line must print, then hidden tests use other texts.
use checkkit::*;

const TESTS: &str = r#"
    #[test]
    fn lines() {
        let cases: [(&str, u32); 5] = [("", 0), ("one", 1), ("a\n\nb\n", 2), ("   \n\t\nx y", 1), ("a\r\nb", 2)];
        for (text, want) in cases {
            let got: u32 = count_lines(text);
            if !check_eq(got, want, &format!("count_lines({text:?})")) {
                return;
            }
        }
    }

    #[test]
    fn words() {
        let cases: [(&str, u32); 4] = [("", 0), ("  a  b\n\nc ", 3), ("one,two three", 2), ("   ", 0)];
        for (text, want) in cases {
            let got: u32 = count_words(text);
            if !check_eq(got, want, &format!("count_words({text:?})")) {
                return;
            }
        }
    }
"#;

fn main() {
    let mut lesson = Lesson::open();
    let src = lesson.source.clone();
    for (name, line) in [
        ("count_lines", "fn count_lines(text: &str) -> u32 {"),
        ("count_words", "fn count_words(text: &str) -> u32 {"),
    ] {
        if !has_code(&src, &format!("fn {name}")) {
            fail(&format!("write the function {name} above main, starting with the line `{line}`"));
            return;
        }
    }
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &["3 lines, 10 words"], "") {
        return;
    }
    lesson.keep_hint = "keep the first lines the lesson gives: `fn count_lines(text: &str) -> u32` and `fn count_words(text: &str) -> u32`".to_string();
    lesson.test(&src, TESTS, "");
}
