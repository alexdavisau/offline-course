// Checks the sorting-with-closures lesson: rank(scores: &mut Vec<(String,
// u32)>) sorts with sort_by (looked for in the function's own body), the
// highest score first and ties by name A to Z. main's four lines must
// print (Tia is before Raj in main's list, so a sort by score alone fails),
// then hidden tests sort other players.
use checkkit::*;

const TESTS: &str = r#"
    fn players(list: &[(&str, u32)]) -> Vec<(String, u32)> {
        let mut out = Vec::new();
        for (name, score) in list {
            out.push((name.to_string(), *score));
        }
        out
    }

    #[test]
    fn rank_works() {
        let cases: [(&[(&str, u32)], &[(&str, u32)]); 5] = [
            (&[("Zoe", 50), ("Max", 50), ("Eve", 50), ("Kai", 60)], &[("Kai", 60), ("Eve", 50), ("Max", 50), ("Zoe", 50)]),
            (&[("Lu", 0), ("Ann", 3), ("Bo", 0)], &[("Ann", 3), ("Bo", 0), ("Lu", 0)]),
            (&[("Solo", 7)], &[("Solo", 7)]),
            (&[], &[]),
            (&[("Cy", 10), ("Ida", 30), ("Al", 20)], &[("Ida", 30), ("Al", 20), ("Cy", 10)]),
        ];
        for (start, want) in cases {
            let mut got = players(start);
            rank(&mut got);
            if !check_eq(got, players(want), &format!("rank on {:?}", players(start))) {
                return;
            }
        }
    }
"#;

const MAIN_LINES: [&str; 4] = ["Ali 90", "Bea 85", "Raj 72", "Tia 72"];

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

fn main() {
    let mut lesson = Lesson::open();
    let src = lesson.source.clone();
    let Some(body) = body_of(&src, "rank") else {
        fail("write the function rank above main, starting with the line `fn rank(scores: &mut Vec<(String, u32)>) {`");
        return;
    };
    if !body.contains(".sort_by(") {
        fail("use sort_by in rank, with a closure comparing two players");
        return;
    }
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &MAIN_LINES, "") {
        return;
    }
    lesson.keep_hint = "keep the first line `fn rank(scores: &mut Vec<(String, u32)>)`".to_string();
    lesson.test(&src, TESTS, "");
}
