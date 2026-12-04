// Checks the closures lesson: by_time(runners: &mut Vec<(String, u32)>)
// sorts by time, smallest first, and by_closeness(runners, target) sorts by
// the distance from target, closest first, both with sort_by_key (looked
// for in each function's own body). main's two lines must print, then hidden
// tests sort other runners, with ties that must keep their order.
use checkkit::*;

const TESTS: &str = r#"
    fn runners(list: &[(&str, u32)]) -> Vec<(String, u32)> {
        let mut out = Vec::new();
        for (name, time) in list {
            out.push((name.to_string(), *time));
        }
        out
    }

    #[test]
    fn by_time_works() {
        let cases: [(&[(&str, u32)], &[(&str, u32)]); 4] = [
            (&[("Kit", 401), ("Lou", 377), ("Max", 390)], &[("Lou", 377), ("Max", 390), ("Kit", 401)]),
            (&[("Zed", 300), ("Amy", 300), ("Bo", 250)], &[("Bo", 250), ("Zed", 300), ("Amy", 300)]),
            (&[("Solo", 999)], &[("Solo", 999)]),
            (&[], &[]),
        ];
        for (start, want) in cases {
            let mut got = runners(start);
            by_time(&mut got);
            if !check_eq(got, runners(want), &format!("by_time on {:?}", runners(start))) {
                return;
            }
        }
    }

    #[test]
    fn by_closeness_works() {
        let cases: [(&[(&str, u32)], u32, &[(&str, u32)]); 5] = [
            (&[("Kit", 401), ("Lou", 377), ("Max", 390)], 380, &[("Lou", 377), ("Max", 390), ("Kit", 401)]),
            (&[("Kit", 401), ("Lou", 377), ("Max", 390)], 1000, &[("Kit", 401), ("Max", 390), ("Lou", 377)]),
            (&[("Kit", 401), ("Lou", 377), ("Max", 390)], 100, &[("Lou", 377), ("Max", 390), ("Kit", 401)]),
            (&[("Up", 310), ("Down", 290), ("On", 330)], 300, &[("Up", 310), ("Down", 290), ("On", 330)]),
            (&[("Bo", 20), ("Al", 5)], 0, &[("Al", 5), ("Bo", 20)]),
        ];
        for (start, target, want) in cases {
            let mut got = runners(start);
            by_closeness(&mut got, target);
            if !check_eq(got, runners(want), &format!("by_closeness on {:?} with target {target}", runners(start))) {
                return;
            }
        }
    }
"#;

const MAIN_LINES: [&str; 2] = [
    r#"[("Ben", 298), ("Cy", 305), ("Ana", 312), ("Dee", 330)]"#,
    r#"[("Ana", 312), ("Dee", 330), ("Cy", 305), ("Ben", 298)]"#,
];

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
    for (name, first) in [
        ("by_time", "fn by_time(runners: &mut Vec<(String, u32)>) {"),
        ("by_closeness", "fn by_closeness(runners: &mut Vec<(String, u32)>, target: u32) {"),
    ] {
        let Some(body) = body_of(&src, name) else {
            fail(&format!("write the function {name} above main, starting with the line `{first}`"));
            return;
        };
        if !body.contains("sort_by_key") {
            fail(&format!("use sort_by_key in {name}, with a closure giving the key to sort by"));
            return;
        }
    }
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &MAIN_LINES, "") {
        return;
    }
    lesson.keep_hint = "keep the first lines `fn by_time(runners: &mut Vec<(String, u32)>)` and `fn by_closeness(runners: &mut Vec<(String, u32)>, target: u32)`".to_string();
    lesson.test(&src, TESTS, "");
}
