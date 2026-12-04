// Checks the tuples lesson: hours_and_minutes(minutes: u32) -> (u32, u32)
// gives (whole hours, minutes left over); main prints the film's length.
// The check runs a copy with another film, then hidden tests.
use checkkit::*;

const TESTS: &str = r#"
    #[test]
    fn hours_first() {
        let cases: [(u32, (u32, u32)); 5] = [(0, (0, 0)), (59, (0, 59)), (60, (1, 0)), (61, (1, 1)), (1440, (24, 0))];
        for (minutes, want) in cases {
            let got: (u32, u32) = hours_and_minutes(minutes);
            if got == (want.1, want.0) && want.0 != want.1 {
                fail(&format!("hours_and_minutes({minutes}) gives {got:?}: give the hours first, then the minutes"));
                return;
            }
            if !check_eq(got, want, &format!("hours_and_minutes({minutes})")) {
                return;
            }
        }
    }
"#;

fn main() {
    let mut lesson = Lesson::open();
    lesson.keep_hint =
        "keep the first line `fn hours_and_minutes(minutes: u32) -> (u32, u32)` as the lesson gives it"
            .to_string();
    let src = lesson.source.clone();
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &["135 minutes is 2 h 15 min"], "") {
        return;
    }
    let Some(variant) = set_let(&src, "film", "59") else {
        fail("keep the line let film = 135; at the top of main");
        return;
    };
    let Some(ran) = lesson.run(&variant) else { return };
    if !expect_lines(&ran, &["59 minutes is 0 h 59 min"], "with film = 59") {
        fail("work the line out from film, by calling hours_and_minutes: don't type it in");
        return;
    }
    lesson.test(&src, TESTS, "");
}
