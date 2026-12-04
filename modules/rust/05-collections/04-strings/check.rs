// Checks the strings lesson: score_row(player, points) -> String gives the
// trimmed name in capitals (`?` when blank) on the left of 10 columns and the
// points on the right of 5. main's three lines must print, then hidden tests
// call it with other names, one wider than 10 and points wider than 5.
use checkkit::*;

const TESTS: &str = r#"
    #[test]
    fn rows() {
        let cases: [(&str, u32, &str); 6] = [
            ("Mai Ly", 7, "MAI LY        7"),
            (" bartholomew ", 999, "BARTHOLOMEW  999"),
            ("Al", 123456, "AL        123456"),
            ("", 5, "?             5"),
            ("   ", 9, "?             9"),
            ("Zoe", 0, "ZOE           0"),
        ];
        for (player, points, want) in cases {
            let got: String = score_row(player, points);
            if !check_eq(got.as_str(), want, &format!("score_row({player:?}, {points})")) {
                return;
            }
        }
    }
"#;

fn main() {
    let mut lesson = Lesson::open();
    let src = lesson.source.clone();
    if !has_code(&src, "fn score_row") {
        fail("write the function score_row above main, starting with the line `fn score_row(player: &str, points: u32) -> String {`");
        return;
    }
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &["|KIM         340|", "|NGAIO      1205|", "|?             0|"], "") {
        return;
    }
    lesson.keep_hint = "keep the first line the lesson gives: `fn score_row(player: &str, points: u32) -> String`".to_string();
    lesson.test(&src, TESTS, "");
}
