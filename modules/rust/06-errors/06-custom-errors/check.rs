// Checks the custom-errors lesson: enum ConfigError { MissingEquals,
// UnknownKey(String), BadNumber(String) } with #[derive(Debug)],
// ConfigError::describe(&self) -> String, and
// parse_setting(line) -> Result<(String, u32), ConfigError> for "width" and
// "height" lines (= first, then the key, then the number). main's six lines
// must print, then hidden tests compare variants with matches! and the
// texts with check_eq.
use checkkit::*;

const PARSE: &str = r#"
    fn shown(r: &Result<(String, u32), ConfigError>) -> String {
        match r {
            Ok((key, n)) => format!("Ok(({key:?}, {n}))"),
            Err(e) => format!("Err({e:?})"),
        }
    }

    #[test]
    fn good_lines() {
        for (line, key, n) in [("width=80", "width", 80), (" height = 24 ", "height", 24), ("width=0", "width", 0)] {
            let got = parse_setting(line);
            let ok = match &got {
                Ok((k, v)) => k.as_str() == key && *v == n,
                Err(_) => false,
            };
            if !ok {
                fail(&format!("parse_setting({line:?}) should give Ok(({key:?}, {n})), but gives {}", shown(&got)));
                return;
            }
        }
    }

    #[test]
    fn bad_lines() {
        for line in ["width", "", "height 24"] {
            let got = parse_setting(line);
            if !matches!(got, Err(ConfigError::MissingEquals)) {
                fail(&format!("parse_setting({line:?}) should give Err(MissingEquals), but gives {}", shown(&got)));
                return;
            }
        }
        for (line, key) in [("colour=red", "colour"), ("Width=80", "Width"), (" depth = 3 ", "depth"), ("size=big", "size")] {
            let got = parse_setting(line);
            let ok = match &got {
                Err(ConfigError::UnknownKey(k)) => k.as_str() == key,
                _ => false,
            };
            if !ok {
                fail(&format!("parse_setting({line:?}) should give Err(UnknownKey({key:?})), but gives {}", shown(&got)));
                return;
            }
        }
        for (line, text) in [("height=tall", "tall"), ("height=", ""), ("width = -5", "-5"), ("width=12px", "12px")] {
            let got = parse_setting(line);
            let ok = match &got {
                Err(ConfigError::BadNumber(t)) => t.as_str() == text,
                _ => false,
            };
            if !ok {
                fail(&format!("parse_setting({line:?}) should give Err(BadNumber({text:?})), but gives {}", shown(&got)));
                return;
            }
        }
    }
"#;

const DESCRIBE: &str = r#"
    #[test]
    fn describe_works() {
        let cases = [
            (ConfigError::MissingEquals, "no = in the line"),
            (ConfigError::UnknownKey(String::from("speed")), "unknown key speed"),
            (ConfigError::BadNumber(String::from("12px")), "bad number 12px"),
        ];
        for (error, want) in cases {
            let call = format!("{error:?}.describe()");
            let got: String = error.describe();
            if !check_eq(got.as_str(), want, &call) {
                return;
            }
        }
    }
"#;

const SAMPLE: [&str; 6] = [
    "Err(MissingEquals)",
    "width set to 80",
    "height set to 24",
    "error: unknown key colour",
    "error: bad number tall",
    "error: no = in the line",
];

fn main() {
    let mut lesson = Lesson::open();
    let src = lesson.source.clone();
    for (code, msg) in [
        ("enum ConfigError", "define enum ConfigError above show, with the variants MissingEquals, UnknownKey(String) and BadNumber(String)"),
        ("fn describe", "write the method describe in impl ConfigError, starting with the line `fn describe(&self) -> String {`"),
        ("fn parse_setting", "write the function parse_setting above show, starting with the line `fn parse_setting(line: &str) -> Result<(String, u32), ConfigError> {`"),
    ] {
        if !has_code(&src, code) {
            fail(msg);
            return;
        }
    }
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &SAMPLE, "") {
        return;
    }
    lesson.keep_hint = "keep the names the lesson gives: `#[derive(Debug)] enum ConfigError` with `MissingEquals`, `UnknownKey(String)` and `BadNumber(String)`, and the first lines `fn describe(&self) -> String` and `fn parse_setting(line: &str) -> Result<(String, u32), ConfigError>`".to_string();
    if !lesson.test(&src, DESCRIBE, "") {
        return;
    }
    lesson.test(&src, PARSE, "");
}
