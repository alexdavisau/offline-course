// Checks the sum-count-fold lesson: total (sum), count_over (filter and
// count, prices more than limit), dearest (max, 0 for none) and price_list
// (fold, prices joined by " + "), each with its method and no loop (looked
// for in each function's own body). main's five lines must print, then
// hidden tests call them with other prices.
use checkkit::*;

const TESTS: &str = r#"
    #[test]
    fn total_works() {
        let cases: [(&[u32], u32); 3] = [(&[], 0), (&[5], 5), (&[100, 250, 1], 351)];
        for (prices, want) in cases {
            let got: u32 = total(prices);
            if !check_eq(got, want, &format!("total(&{prices:?})")) {
                return;
            }
        }
    }

    #[test]
    fn count_over_works() {
        let cases: [(&[u32], u32, usize); 4] = [
            (&[300, 500, 700], 500, 1),
            (&[300, 500, 700], 0, 3),
            (&[0, 1], 0, 1),
            (&[], 10, 0),
        ];
        for (prices, limit, want) in cases {
            let got: usize = count_over(prices, limit);
            if !check_eq(got, want, &format!("count_over(&{prices:?}, {limit})")) {
                return;
            }
        }
    }

    #[test]
    fn dearest_works() {
        let cases: [(&[u32], u32); 3] = [(&[], 0), (&[7], 7), (&[3, 9, 9, 2], 9)];
        for (prices, want) in cases {
            let got: u32 = dearest(prices);
            if !check_eq(got, want, &format!("dearest(&{prices:?})")) {
                return;
            }
        }
    }

    #[test]
    fn price_list_works() {
        let cases: [(&[u32], &str); 3] = [(&[], ""), (&[5], "5"), (&[10, 0, 2500], "10 + 0 + 2500")];
        for (prices, want) in cases {
            let got: String = price_list(prices);
            if !check_eq(got.as_str(), want, &format!("price_list(&{prices:?})")) {
                return;
            }
        }
    }
"#;

const MAIN_LINES: [&str; 5] = ["1749", "2", "1200", "0", "450 + 1200 + 99"];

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
    for (name, first, method, show) in [
        ("total", "fn total(prices: &[u32]) -> u32 {", ".sum", "sum"),
        ("count_over", "fn count_over(prices: &[u32], limit: u32) -> usize {", ".count()", "count"),
        ("dearest", "fn dearest(prices: &[u32]) -> u32 {", ".max()", "max"),
        ("price_list", "fn price_list(prices: &[u32]) -> String {", ".fold(", "fold"),
    ] {
        let Some(body) = body_of(&src, name) else {
            fail(&format!("write the function {name} above main, starting with the line `{first}`"));
            return;
        };
        for word in ["for", "while", "loop"] {
            if has_word(&body, word) {
                fail(&format!("write {name} with {show}, without a `{word}` loop"));
                return;
            }
        }
        if !body.contains(method) {
            fail(&format!("write {name} with {show}: it has no {method}"));
            return;
        }
    }
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &MAIN_LINES, "") {
        return;
    }
    lesson.keep_hint = "keep the four first lines the lesson gives, from `fn total(prices: &[u32]) -> u32` to `fn price_list(prices: &[u32]) -> String`".to_string();
    lesson.test(&src, TESTS, "");
}
