// Checks the functions lesson: parking_fee(hours: u32) -> u32 gives 0 for
// up to an hour, then $4 an hour after the first, at most $20. main's two
// lines must print, then hidden tests call the function with other hours.
use checkkit::*;

const TESTS: &str = r#"
    #[test]
    fn fees() {
        let cases: [(u32, u32); 8] = [(0, 0), (1, 0), (2, 4), (3, 8), (5, 16), (6, 20), (7, 20), (24, 20)];
        for (hours, want) in cases {
            let got: u32 = parking_fee(hours);
            if !check_eq(got, want, &format!("parking_fee({hours})")) {
                return;
            }
        }
    }
"#;

fn main() {
    let mut lesson = Lesson::open();
    lesson.keep_hint =
        "keep the first line `fn parking_fee(hours: u32) -> u32` as the lesson gives it".to_string();
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &["2 hours: $4", "9 hours: $20"], "") {
        return;
    }
    lesson.test(&lesson.source, TESTS, "");
}
