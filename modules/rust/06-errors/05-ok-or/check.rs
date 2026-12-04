// Checks the ok-or lesson: setting(line) -> Result<(String, String), String>
// splits "name=value" at the first =, trims both parts, and gives Err of
// "no = sign" (through .ok_or), "the name is empty" or "the value is empty",
// in that order. main's five lines must print, then hidden tests call
// setting with other lines.
use checkkit::*;

const TESTS: &str = r#"
    fn pair(a: &str, b: &str) -> Result<(String, String), String> {
        Ok((String::from(a), String::from(b)))
    }

    fn error(text: &str) -> Result<(String, String), String> {
        Err(String::from(text))
    }

    #[test]
    fn setting_works() {
        let cases = [
            ("width=80", pair("width", "80")),
            ("  colour =  sea green ", pair("colour", "sea green")),
            ("a=b=c", pair("a", "b=c")),
            ("height", error("no = sign")),
            ("", error("no = sign")),
            ("=80", error("the name is empty")),
            ("  =  ", error("the name is empty")),
            ("width=", error("the value is empty")),
            ("width =   ", error("the value is empty")),
        ];
        for (line, want) in cases {
            let got: Result<(String, String), String> = setting(line);
            if !check_eq(got, want, &format!("setting({line:?})")) {
                return;
            }
        }
    }
"#;

const SAMPLE: [&str; 5] = [
    "volume is 7",
    "theme is dark",
    "skipped mute: no = sign",
    "skipped =4: the name is empty",
    "skipped speed=: the value is empty",
];

fn main() {
    let mut lesson = Lesson::open();
    let src = lesson.source.clone();
    if !has_code(&src, "fn setting") {
        fail("write the function setting above show, starting with the line `fn setting(line: &str) -> Result<(String, String), String> {`");
        return;
    }
    if !has_code(&src, ".ok_or") {
        fail("turn split_once's Option into a Result with .ok_or, so a line with no = gives its error");
        return;
    }
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &SAMPLE, "") {
        return;
    }
    lesson.keep_hint = "keep the first line `fn setting(line: &str) -> Result<(String, String), String>`".to_string();
    lesson.test(&src, TESTS, "");
}
