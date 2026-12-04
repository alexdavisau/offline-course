// Checks the slices lesson: airline and number slice a flight code (the
// first two bytes, then the rest), and last_three slices the last three
// values of a &[i32]. main's two lines must print, then hidden tests call
// each function with other values (ASCII text only).
use checkkit::*;

const AIRLINE: &str = r#"
    #[test]
    fn airline_works() {
        for (flight, want) in [("VA807", "VA"), ("JQ1", "JQ"), ("NZ0102", "NZ")] {
            let got: &str = airline(flight);
            if !check_eq(got, want, &format!("airline(\"{flight}\")")) {
                return;
            }
        }
    }
"#;

const NUMBER: &str = r#"
    #[test]
    fn number_works() {
        for (flight, want) in [("VA807", "807"), ("JQ1", "1"), ("NZ0102", "0102")] {
            let got: &str = number(flight);
            if !check_eq(got, want, &format!("number(\"{flight}\")")) {
                return;
            }
        }
    }
"#;

const LAST_THREE: &str = r#"
    #[test]
    fn last_three_works() {
        let short = [5, 6, 7];
        let got: &[i32] = last_three(&short);
        if !check_eq(got, &short[..], "last_three(&[5, 6, 7])") {
            return;
        }
        let long = [1, 2, 3, 4, 5, 6, 7, 8];
        let got: &[i32] = last_three(&long);
        if !check_eq(got, &[6, 7, 8][..], "last_three(&[1, 2, 3, 4, 5, 6, 7, 8])") {
            return;
        }
        let four = [-3, 0, 12, 9];
        let got: &[i32] = last_three(&four);
        check_eq(got, &[0, 12, 9][..], "last_three(&[-3, 0, 12, 9])");
    }
"#;

fn main() {
    let mut lesson = Lesson::open();
    for name in ["airline", "number", "last_three"] {
        if !has_code(&lesson.source, &format!("fn {name}")) {
            fail(&format!("write the function {name} above main, starting with the line the lesson gives"));
            return;
        }
    }
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &["QF 0418", "[26, 24, 19]"], "") {
        return;
    }
    let src = lesson.source.clone();
    lesson.keep_hint = "keep the first line `fn airline(flight: &str) -> &str` as the lesson gives it".to_string();
    if !lesson.test(&src, AIRLINE, "") {
        return;
    }
    lesson.keep_hint = "keep the first line `fn number(flight: &str) -> &str` as the lesson gives it".to_string();
    if !lesson.test(&src, NUMBER, "") {
        return;
    }
    lesson.keep_hint = "keep the first line `fn last_three(readings: &[i32]) -> &[i32]` as the lesson gives it".to_string();
    lesson.test(&src, LAST_THREE, "");
}
