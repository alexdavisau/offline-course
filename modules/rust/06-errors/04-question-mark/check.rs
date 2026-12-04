// Checks the question-mark lesson: area(size) parses the two sides of
// "3x4" with ? and gives Ok of their product, and
// total_area(first, second) adds two areas, passing on the first error.
// main's four lines must print, then hidden tests call both with other
// sizes, comparing errors by their text.
use checkkit::*;

const TESTS: &str = r#"
    fn text_of(r: Result<u32, std::num::ParseIntError>) -> Result<u32, String> {
        match r {
            Ok(n) => Ok(n),
            Err(e) => Err(e.to_string()),
        }
    }

    #[test]
    fn area_works() {
        let cases: [(&str, Result<u32, String>); 8] = [
            ("3x4", Ok(12)),
            (" 7 x 6 ", Ok(42)),
            ("0x9", Ok(0)),
            ("12x1", Ok(12)),
            ("x5", Err(String::from("cannot parse integer from empty string"))),
            ("5", Err(String::from("cannot parse integer from empty string"))),
            ("2x-1", Err(String::from("invalid digit found in string"))),
            ("wide x 2", Err(String::from("invalid digit found in string"))),
        ];
        for (size, want) in cases {
            if !check_eq(text_of(area(size)), want, &format!("area({size:?}), with an error shown as its text,")) {
                return;
            }
        }
    }

    #[test]
    fn total_area_works() {
        let cases: [(&str, &str, Result<u32, String>); 5] = [
            ("2x3", "4x5", Ok(26)),
            ("1x1", "1x1", Ok(2)),
            ("2x3", "oops", Err(String::from("invalid digit found in string"))),
            ("bad", "2x2", Err(String::from("invalid digit found in string"))),
            ("2x", "bad", Err(String::from("cannot parse integer from empty string"))),
        ];
        for (first, second, want) in cases {
            if !check_eq(text_of(total_area(first, second)), want, &format!("total_area({first:?}, {second:?}), with an error shown as its text,")) {
                return;
            }
        }
    }
"#;

const SAMPLE: [&str; 4] = [
    "3x4 and 2x5: 22",
    "10 x 2 and 1x1: 21",
    "3x and 2x2: cannot parse integer from empty string",
    "4x4 and big: invalid digit found in string",
];

fn main() {
    let mut lesson = Lesson::open();
    let src = lesson.source.clone();
    if !has_code(&src, "fn total_area") {
        fail("write the function total_area above show, starting with the line `fn total_area(first: &str, second: &str) -> Result<u32, ParseIntError> {`");
        return;
    }
    if !has_code(&src, "?") {
        fail("use the ? operator: after each parse in area, so a bad number returns its error at once");
        return;
    }
    // total_area must pass on each area's error with ? (one per call).
    let code = code_only(&src);
    let body = match code.find("fn total_area") {
        Some(at) => {
            let rest = &code[at..];
            let end = rest[1..].find("\nfn ").map(|e| e + 1).unwrap_or(rest.len());
            &rest[..end]
        }
        None => "",
    };
    if body.matches('?').count() < 2 {
        fail("in total_area, put ? after each call to area, so a bad size gives its error at once");
        return;
    }
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &SAMPLE, "") {
        return;
    }
    lesson.keep_hint = "keep the first lines `fn area(size: &str) -> Result<u32, ParseIntError>` and `fn total_area(first: &str, second: &str) -> Result<u32, ParseIntError>`".to_string();
    lesson.test(&src, TESTS, "");
}
