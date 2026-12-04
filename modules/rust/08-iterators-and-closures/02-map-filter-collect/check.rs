// Checks the map-filter-collect lesson: doubled_evens(numbers: &[u32]) ->
// Vec<u32> gives the even numbers doubled, and long_words(words: &[&str],
// min: usize) -> Vec<String> the words at least min bytes long, each written
// with filter, map and collect and no loop (looked for in each function's
// own body). main's two lines must print, then hidden tests call both with
// other values.
use checkkit::*;

const TESTS: &str = r#"
    #[test]
    fn doubled_evens_works() {
        let cases: [(&[u32], &[u32]); 5] = [
            (&[2, 4, 6], &[4, 8, 12]),
            (&[1, 3, 5], &[]),
            (&[], &[]),
            (&[0, 7, 8, 13, 100], &[0, 16, 200]),
            (&[9, 6], &[12]),
        ];
        for (numbers, want) in cases {
            let got: Vec<u32> = doubled_evens(numbers);
            if !check_eq(got, want.to_vec(), &format!("doubled_evens(&{numbers:?})")) {
                return;
            }
        }
    }

    #[test]
    fn long_words_works() {
        let cases: [(&[&str], usize, &[&str]); 5] = [
            (&["owl", "heron", "emu", "magpie"], 5, &["heron", "magpie"]),
            (&["owl", "heron", "emu"], 0, &["owl", "heron", "emu"]),
            (&["owl", "heron", "emu"], 3, &["owl", "heron", "emu"]),
            (&["owl", "heron", "emu"], 10, &[]),
            (&[], 2, &[]),
        ];
        for (words, min, want) in cases {
            let got: Vec<String> = long_words(words, min);
            let want: Vec<String> = want.iter().map(|w| w.to_string()).collect();
            if !check_eq(got, want, &format!("long_words(&{words:?}, {min})")) {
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
    for (name, first) in [
        ("doubled_evens", "fn doubled_evens(numbers: &[u32]) -> Vec<u32> {"),
        ("long_words", "fn long_words(words: &[&str], min: usize) -> Vec<String> {"),
    ] {
        let Some(body) = body_of(&src, name) else {
            fail(&format!("write the function {name} above main, starting with the line `{first}`"));
            return;
        };
        for word in ["for", "while", "loop"] {
            if has_word(&body, word) {
                fail(&format!("write {name} with iterators, without a `{word}` loop: .iter(), then .filter, .map and .collect"));
                return;
            }
        }
        for piece in [".filter(", ".map(", ".collect"] {
            if !body.contains(piece) {
                fail(&format!("write {name} with .iter(), .filter, .map and .collect: it has no {piece}"));
                return;
            }
        }
    }
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &["[4, 8, 20]", r#"["kettle", "teapot"]"#], "") {
        return;
    }
    lesson.keep_hint = "keep the first lines `fn doubled_evens(numbers: &[u32]) -> Vec<u32>` and `fn long_words(words: &[&str], min: usize) -> Vec<String>`".to_string();
    lesson.test(&src, TESTS, "");
}
