// Checks the mutable-borrowing lesson: add_stars(text: &mut String, stars: u32)
// adds one * to the end of text for each star, main's review is made with
// let mut and prints `Pizza: ****`, then hidden tests lend add_stars other
// Strings with &mut and look at them afterwards.
use checkkit::*;

const TESTS: &str = r#"
    #[test]
    fn stars() {
        let cases: [(&str, u32, &str); 5] =
            [("Soup: ", 0, "Soup: "), ("Pie: ", 1, "Pie: *"), ("", 3, "***"), ("Tea ", 5, "Tea *****"), ("Cake: *", 2, "Cake: ***")];
        for (start, stars, want) in cases {
            let mut text = String::from(start);
            add_stars(&mut text, stars);
            let call = format!("add_stars(&mut text, {stars}) with text = \"{start}\"");
            if !check_eq(text.as_str(), want, &call) {
                return;
            }
        }
    }
"#;

fn main() {
    let mut lesson = Lesson::open();
    if !has_code(&lesson.source, "fn add_stars") {
        fail("write the function add_stars above main, starting with the line `fn add_stars(text: &mut String, stars: u32) {`");
        return;
    }
    lesson.keep_hint =
        "keep the first line `fn add_stars(text: &mut String, stars: u32)` as the lesson gives it".to_string();
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &["Pizza: ****"], "") {
        return;
    }
    lesson.test(&lesson.source, TESTS, "");
}
