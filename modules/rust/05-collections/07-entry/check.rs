// Checks the entry lesson: word_counts(text) -> HashMap<String, u32> counts
// each word as written. main's four lines must print, then hidden tests call
// it with other texts, comparing sorted keys and each count.
use checkkit::*;

const TESTS: &str = r#"
    #[test]
    fn counts() {
        let cases: [(&str, &[(&str, u32)]); 3] = [
            ("", &[]),
            ("a A a", &[("A", 1), ("a", 2)]),
            ("x\n\n  x y", &[("x", 2), ("y", 1)]),
        ];
        for (text, want) in cases {
            let got: HashMap<String, u32> = word_counts(text);
            let call = format!("word_counts({text:?})");
            let mut keys: Vec<String> = got.keys().cloned().collect();
            keys.sort();
            let want_keys: Vec<String> = want.iter().map(|(k, _)| k.to_string()).collect();
            if !check_eq(keys, want_keys, &format!("the keys of {call}")) {
                return;
            }
            for (word, n) in want {
                if !check_eq(got.get(*word).copied(), Some(*n), &format!("{call}.get({word:?})")) {
                    return;
                }
            }
        }
    }
"#;

fn main() {
    let mut lesson = Lesson::open();
    let src = lesson.source.clone();
    if !has_code(&src, "fn word_counts") {
        fail("write the function word_counts above main, starting with the line `fn word_counts(text: &str) -> HashMap<String, u32> {`");
        return;
    }
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &["Some(3)", "Some(4)", "None", "13 different words"], "") {
        return;
    }
    lesson.keep_hint = "keep `use std::collections::HashMap;` and the first line the lesson gives: `fn word_counts(text: &str) -> HashMap<String, u32>`".to_string();
    lesson.test(&src, TESTS, "");
}
