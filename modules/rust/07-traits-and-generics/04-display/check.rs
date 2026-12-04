// Checks the display lesson: impl fmt::Display for Distance, showing
// Unknown as "unknown", Metres(n) as "n m" and Kilometres(n) as "n km".
// main's three lines must print, then hidden tests use .to_string() and
// format! on other distances.
use checkkit::*;

const TESTS: &str = r#"
    #[test]
    fn shown() {
        let cases = [
            (Distance::Metres(0), "0 m", "Distance::Metres(0)"),
            (Distance::Metres(999), "999 m", "Distance::Metres(999)"),
            (Distance::Kilometres(1), "1 km", "Distance::Kilometres(1)"),
            (Distance::Kilometres(42), "42 km", "Distance::Kilometres(42)"),
            (Distance::Unknown, "unknown", "Distance::Unknown"),
        ];
        for (d, want, name) in cases {
            let got: String = d.to_string();
            if !check_eq(got.as_str(), want, &format!("{name}.to_string()")) {
                return;
            }
            let got = format!("[{}]", d);
            if !check_eq(got, format!("[{want}]"), &format!("format!(\"[{{}}]\", {name})")) {
                return;
            }
        }
    }
"#;

fn main() {
    let mut lesson = Lesson::open();
    let src = lesson.source.clone();
    if !has_code(&src, "Display for Distance") {
        fail("write impl fmt::Display for Distance below the enum, with the method fmt inside it");
        return;
    }
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &["walk: 350 m", "drive: 12 km", "swim: unknown"], "") {
        return;
    }
    lesson.keep_hint = "keep `enum Distance` with its variants Unknown, Metres(u32) and Kilometres(u32) as the starting file has it".to_string();
    lesson.test(&src, TESTS, "");
}
