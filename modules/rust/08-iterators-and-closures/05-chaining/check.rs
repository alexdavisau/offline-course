// Checks the chaining lesson: numbered(text: &str) -> Vec<String> gives
// each non-blank line as `N: line`, numbered from 1 over every line (blank
// ones counted), written as a chain over .lines() with .enumerate() and no
// loop (looked for in the function's own body). main's three lines must
// print, then hidden tests call it with other texts.
use checkkit::*;

const TESTS: &str = r#"
    #[test]
    fn numbered_works() {
        let cases: [(&str, &[&str]); 7] = [
            ("", &[]),
            ("only", &["1: only"]),
            ("\n\nlast\n", &["3: last"]),
            ("  indented\nkey\tvalue", &["1:   indented", "2: key\tvalue"]),
            ("x\n    \n\ny", &["1: x", "4: y"]),
            ("a\nb\nc", &["1: a", "2: b", "3: c"]),
            (" \n\t\n", &[]),
        ];
        for (text, want) in cases {
            let got: Vec<String> = numbered(text);
            let want: Vec<String> = want.iter().map(|w| w.to_string()).collect();
            if !check_eq(got, want, &format!("numbered({text:?})")) {
                return;
            }
        }
    }
"#;

/// The body, braces included, of the first `fn NAME` in the code (comments
/// and strings blanked out). None when there is no such function.
fn body_of(src: &str, name: &str) -> Option<String> {
    let code = code_only(src);
    let pat = format!("fn {name}");
    let mut from = 0;
    let at = loop {
        let at = from + code[from..].find(&pat)?;
        from = at + pat.len();
        if !code[from..]
            .chars()
            .next()
            .is_some_and(|c| c.is_alphanumeric() || c == '_')
        {
            break at;
        }
    };
    let open = at + code[at..].find('{')?;
    let mut depth = 0;
    for (i, c) in code[open..].char_indices() {
        if c == '{' {
            depth += 1;
        } else if c == '}' {
            depth -= 1;
            if depth == 0 {
                return Some(code[open..open + i + 1].to_string());
            }
        }
    }
    None
}

/// True when `word` is in the code as a whole word.
fn has_word(code: &str, word: &str) -> bool {
    let ident = |c: char| c.is_alphanumeric() || c == '_';
    code.match_indices(word).any(|(at, _)| {
        !code[..at].chars().next_back().is_some_and(ident)
            && !code[at + word.len()..].chars().next().is_some_and(ident)
    })
}

fn main() {
    let mut lesson = Lesson::open();
    let src = lesson.source.clone();
    let Some(body) = body_of(&src, "numbered") else {
        fail("write the function numbered above main, starting with the line `fn numbered(text: &str) -> Vec<String> {`");
        return;
    };
    for word in ["for", "while", "loop"] {
        if has_word(&body, word) {
            fail(&format!("write numbered with a chain over text.lines(), without a `{word}` loop"));
            return;
        }
    }
    for piece in [".lines()", ".enumerate()"] {
        if !body.contains(piece) {
            fail(&format!("write numbered with a chain over text.lines() that uses .enumerate(): it has no {piece}"));
            return;
        }
    }
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &["1: buy milk", "3: call Sam", "5: pay rent"], "") {
        return;
    }
    lesson.keep_hint = "keep the first line `fn numbered(text: &str) -> Vec<String>`".to_string();
    lesson.test(&src, TESTS, "");
}
