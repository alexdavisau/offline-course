// Checks the string-and-str lesson: label takes a &str, so main's two calls
// (a borrowed String and a string literal) compile and print. Hidden tests
// call it both ways too, so changing main's call instead of the parameter
// doesn't pass.
use checkkit::*;

const TESTS: &str = r#"
    #[test]
    fn both_ways() {
        let got: String = label("pear");
        if !check_eq(got.as_str(), "Item: pear", "label(\"pear\")") {
            return;
        }
        let fig = String::from("fig");
        let got: String = label(&fig);
        if !check_eq(got.as_str(), "Item: fig", "label(&fruit) with fruit = String::from(\"fig\")") {
            return;
        }
        let got: String = label("");
        check_eq(got.as_str(), "Item: ", "label(\"\")");
    }
"#;

fn main() {
    let mut lesson = Lesson::open();
    lesson.keep_hint = "the parameter should be a `&str`, so label takes quoted text and a borrowed String: make the first line `fn label(item: &str) -> String`".to_string();
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &["Item: mango", "Item: kiwi"], "") {
        return;
    }
    lesson.test(&lesson.source, TESTS, "");
}
