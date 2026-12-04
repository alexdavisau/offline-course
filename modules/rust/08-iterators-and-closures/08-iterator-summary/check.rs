// Checks the iterator-summary project (logtally), one goal per run (the
// goal's name is the check's first argument): count_levels, count_sources,
// table and skipped_lines by hidden tests with other logs; no `for`, `while` or
// `loop` in those four functions' bodies or in any function the learner added
// (a helper they call); the sample's report exactly, then
// a copy whose main is swapped for one printing render(&Text, …) and
// render(&Csv, …) for two other logs,
// compared with what the loop version printed; and the stretch goal
// count_hours by hidden tests.
use checkkit::*;

/// Helpers for the hidden tests: a map's pairs sorted, and a list of pairs.
const HELPERS: &str = r#"
    fn sorted_pairs(counts: &std::collections::HashMap<String, u32>) -> Vec<(String, u32)> {
        let mut pairs = Vec::new();
        for (name, count) in counts {
            pairs.push((name.clone(), *count));
        }
        pairs.sort();
        pairs
    }

    fn owned_pairs(list: &[(&str, u32)]) -> Vec<(String, u32)> {
        let mut pairs = Vec::new();
        for (name, count) in list {
            pairs.push((name.to_string(), *count));
        }
        pairs
    }

    /// The log in a message: MIXED by a description, others as written.
    fn shown(log: &str) -> String {
        if log == MIXED {
            "a log of good, blank and bad lines".to_string()
        } else {
            format!("{log:?}")
        }
    }

    const MIXED: &str = "12:00:00 ERROR mail: queue stuck\n\n12:00:01 WARN mail queue stuck\n12:00:02 TRACE x: y\n12:00:03 INFO dns: lookup ok: 10.0.0.1\n13:30:00 ERROR mail: retry failed\n7:00:00 INFO a: b\n   \n23:59:59 WARN authentication: slow\n12:60:00 INFO a: b\n09:00";
"#;

const LEVELS: &str = r#"
    #[test]
    fn levels() {
        let cases: [(&str, &[(&str, u32)]); 5] = [
            (MIXED, &[("ERROR", 2), ("INFO", 1), ("WARN", 1)]),
            ("", &[]),
            ("08:00:00 WARN disk: 91% full\n08:00:01 WARN disk: 95% full", &[("WARN", 2)]),
            ("\n\n08:00:00 DEBUG a: b\n99:00:00 WARN a: b\n08:00:00 WARN a b\n08:00:00 WARN", &[]),
            ("00:00:00 INFO x: y: z\n23:59:59 ERROR y: z", &[("ERROR", 1), ("INFO", 1)]),
        ];
        for (log, want) in cases {
            let got: std::collections::HashMap<String, u32> = count_levels(log);
            if !check_eq(sorted_pairs(&got), owned_pairs(want), &format!("count_levels on {}, as sorted pairs,", shown(log))) {
                return;
            }
        }
    }
"#;

const SOURCES: &str = r#"
    #[test]
    fn sources() {
        let cases: [(&str, &[(&str, u32)]); 4] = [
            (MIXED, &[("authentication", 1), ("dns", 1), ("mail", 2)]),
            ("", &[]),
            ("08:00:00 WARN disk: 91% full\n08:00:01 INFO disk: ok\n08:00:02 INFO Disk: ok", &[("Disk", 1), ("disk", 2)]),
            ("08:00:00 DEBUG a: b\n08:00:00 INFO a b", &[]),
        ];
        for (log, want) in cases {
            let got: std::collections::HashMap<String, u32> = count_sources(log);
            if !check_eq(sorted_pairs(&got), owned_pairs(want), &format!("count_sources on {}, as sorted pairs,", shown(log))) {
                return;
            }
        }
    }
"#;

const TABLE: &str = r#"
    #[test]
    fn table_rows() {
        let cases: [(&[(&str, u32)], &[&str]); 3] = [
            (
                &[("zeta", 1), ("alpha", 120), ("mid", 7), ("Big", 3), ("averyverylongname", 5)],
                &["Big        3", "alpha    120", "averyverylongname   5", "mid        7", "zeta       1"],
            ),
            (&[("db", 1234), ("cron", 99999)], &["cron    99999", "db      1234"]),
            (&[], &[]),
        ];
        for (pairs, want) in cases {
            let mut counts = std::collections::HashMap::new();
            for (name, count) in pairs {
                counts.insert(name.to_string(), *count);
            }
            let got: Vec<String> = table(&counts);
            let want: Vec<String> = want.iter().map(|w| w.to_string()).collect();
            if !check_eq(got, want, &format!("table of a map holding {:?}", owned_pairs(pairs))) {
                return;
            }
        }
    }
"#;

const SKIPPED: &str = r#"
    #[test]
    fn skipped_lines_works() {
        let cases: [(&str, &[&str]); 4] = [
            (
                MIXED,
                &[
                    "line 3: no \": \" before the message",
                    "line 4: unknown level TRACE",
                    "line 7: bad time 7:00:00",
                    "line 10: bad time 12:60:00",
                    "line 11: too few parts",
                ],
            ),
            ("", &[]),
            ("08:00:00 INFO a: b\n\n \n08:00:00 INFO a: b", &[]),
            ("\n\n\nWARN", &["line 4: too few parts"]),
        ];
        for (log, want) in cases {
            let got: Vec<String> = skipped_lines(log);
            let want: Vec<String> = want.iter().map(|w| w.to_string()).collect();
            if !check_eq(got, want, &format!("skipped_lines on {}", shown(log))) {
                return;
            }
        }
    }
"#;

const HOURS: &str = r#"
    #[test]
    fn hours() {
        let cases: [(&str, &[(&str, u32)]); 3] = [
            (MIXED, &[("12", 2), ("13", 1), ("23", 1)]),
            ("", &[]),
            ("09:15:02 WARN a: b\n09:59:59 INFO a: b\n10:00:00 INFO a: b\n00:00:00 INFO a: b\n25:00:00 INFO a: b", &[("00", 1), ("09", 2), ("10", 1)]),
        ];
        for (log, want) in cases {
            let got: std::collections::HashMap<String, u32> = count_hours(log);
            if !check_eq(sorted_pairs(&got), owned_pairs(want), &format!("count_hours on {}, as sorted pairs,", shown(log))) {
                return;
            }
        }
    }
"#;

const SAMPLE: [&str; 15] = [
    "By level",
    "ERROR      2",
    "INFO       4",
    "WARN       3",
    "",
    "By source",
    "cron       2",
    "db         3",
    "nginx      4",
    "",
    "Skipped lines: 4",
    "line 4: unknown level DEBUG",
    "line 8: bad time 25:00:00",
    "line 12: too few parts",
    "line 13: no \": \" before the message",
];

const OTHER_MAIN: &str = r#"
fn main() {
    let other = "12:00:00 ERROR mail: queue stuck\n\n12:00:01 WARN mail queue stuck\n12:00:02 TRACE x: y\n12:00:03 INFO dns: lookup ok: 10.0.0.1\n13:30:00 ERROR mail: retry failed\n7:00:00 INFO a: b\n   \n23:59:59 WARN authentication: slow\n12:60:00 INFO a: b\n09:00";
    for log in [other, ""] {
        for line in render(&Text, log) {
            println!("{line}");
        }
        for line in render(&Csv, log) {
            println!("{line}");
        }
    }
}
"#;

/// What the loop version (the starting file) prints for OTHER_MAIN.
const OTHER: [&str; 29] = [
    "By level",
    "ERROR      2",
    "INFO       1",
    "WARN       1",
    "",
    "By source",
    "authentication   1",
    "dns        1",
    "mail       2",
    "",
    "Skipped lines: 5",
    "line 3: no \": \" before the message",
    "line 4: unknown level TRACE",
    "line 7: bad time 7:00:00",
    "line 10: bad time 12:60:00",
    "line 11: too few parts",
    "section,name,count",
    "level,ERROR,2",
    "level,INFO,1",
    "level,WARN,1",
    "source,authentication,1",
    "source,dns,1",
    "source,mail,2",
    "By level",
    "",
    "By source",
    "",
    "Skipped lines: 0",
    "section,name,count",
];

/// The four functions to rewrite, with their first lines.
const REWRITE: [(&str, &str); 4] = [
    ("count_levels", "fn count_levels(log: &str) -> HashMap<String, u32> {"),
    ("count_sources", "fn count_sources(log: &str) -> HashMap<String, u32> {"),
    ("table", "fn table(counts: &HashMap<String, u32>) -> Vec<String> {"),
    ("skipped_lines", "fn skipped_lines(log: &str) -> Vec<String> {"),
];

const KEEP: &str = "keep the names and first lines the starting file gives: `fn count_levels(log: &str) -> HashMap<String, u32>`, the same for count_sources, `fn table(counts: &HashMap<String, u32>) -> Vec<String>` and `fn skipped_lines(log: &str) -> Vec<String>`, with `parse_line`, `render` and the rest as they were";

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
    word_at(code, word).next().is_some()
}

/// Where `word` is in the code as a whole word.
fn word_at<'a>(code: &'a str, word: &'a str) -> impl Iterator<Item = usize> + 'a {
    let ident = |c: char| c.is_alphanumeric() || c == '_';
    code.match_indices(word).map(|(at, _)| at).filter(move |&at| {
        !code[..at].chars().next_back().is_some_and(ident)
            && !code[at + word.len()..].chars().next().is_some_and(ident)
    })
}

/// The loop keyword in a function body, if it has one. A `for` in an
/// `impl … for …` line (an impl inside the body) or in `for<'a>` isn't a loop.
fn loop_word(body: &str) -> Option<&'static str> {
    if has_word(body, "while") {
        return Some("while");
    }
    if has_word(body, "loop") {
        return Some("loop");
    }
    let looping_for = word_at(body, "for").any(|at| {
        let start = body[..at].rfind(['{', '}', ';']).map_or(0, |i| i + 1);
        let in_impl = has_word(&body[start..at], "impl");
        let higher_ranked = body[at + 3..].trim_start().starts_with('<');
        !in_impl && !higher_ranked
    });
    if looping_for {
        Some("for")
    } else {
        None
    }
}

/// The functions the starting file has: the ones not to rewrite keep their
/// loops. count_hours, the stretch goal, may use loops too.
const GIVEN_FNS: [&str; 16] = [
    "fmt", "parse_level", "two_digits", "read_time", "parse_time", "parse_line", "count_levels",
    "count_sources", "table", "skipped_lines", "header", "section", "footer", "render", "main",
    "count_hours",
];

/// The names of the functions the learner added (helpers), in order.
fn added_fns(src: &str) -> Vec<String> {
    let code = code_only(src);
    let mut names: Vec<String> = Vec::new();
    for at in word_at(&code, "fn") {
        let name: String = code[at + 2..]
            .trim_start()
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        if !name.is_empty() && !GIVEN_FNS.contains(&name.as_str()) && !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

/// Reports a function of the four that's missing. True when one is.
fn missing(src: &str, names: &[&str]) -> bool {
    for (name, first) in REWRITE {
        if names.contains(&name) && body_of(src, name).is_none() {
            fail(&format!("keep the function {name}, starting with the line `{first}`: rewrite its body, not its first line"));
            return true;
        }
    }
    false
}

fn tests(src: &str, lesson: &mut Lesson, names: &[&str], tests: &str) {
    if missing(src, names) {
        return;
    }
    lesson.keep_hint = KEEP.to_string();
    lesson.test(src, &format!("{HELPERS}{tests}"), "");
}

fn main() {
    let mut lesson = Lesson::open();
    let src = lesson.source.clone();
    match goal().as_str() {
        "levels" => tests(&src, &mut lesson, &["count_levels"], LEVELS),
        "sources" => tests(&src, &mut lesson, &["count_sources"], SOURCES),
        "table" => tests(&src, &mut lesson, &["table"], TABLE),
        "skipped" => tests(&src, &mut lesson, &["skipped_lines"], SKIPPED),
        "no-loops" => {
            if missing(&src, &["count_levels", "count_sources", "table", "skipped_lines"]) {
                return;
            }
            // The four, then any function the learner added, so a loop moved
            // into a helper still counts.
            let mut names: Vec<String> = REWRITE.iter().map(|(n, _)| n.to_string()).collect();
            names.extend(added_fns(&src));
            let mut looped = Vec::new();
            for name in &names {
                let body = body_of(&src, name).unwrap_or_default();
                if let Some(word) = loop_word(&body) {
                    looped.push(format!("{name} (`{word}`)"));
                }
            }
            if !looped.is_empty() {
                fail(&format!(
                    "rewrite these with iterators and closures, with no loop: {}",
                    looped.join(", ")
                ));
            }
        }
        "report" => {
            let Some(ran) = lesson.run_main() else { return };
            if !expect_lines(&ran, &SAMPLE, "") {
                return;
            }
            let Some(variant) = swap_main(&src, OTHER_MAIN) else {
                fail("keep the line `fn main() {` as the starting file has it");
                return;
            };
            lesson.keep_hint = "keep `fn render<O: Output>(out: &O, log: &str) -> Vec<String>`, `Text` and `Csv` as the starting file has them: the check calls render with other logs".to_string();
            let Some(ran) = lesson.run(&variant) else { return };
            expect_lines(&ran, &OTHER, "when the check calls render with two other logs, as Text and then as Csv");
        }
        "hours" => {
            if body_of(&src, "count_hours").is_none() {
                fail("write the function count_hours, starting with the line `fn count_hours(log: &str) -> HashMap<String, u32> {`");
                return;
            }
            lesson.keep_hint = "keep the first line `fn count_hours(log: &str) -> HashMap<String, u32>`".to_string();
            lesson.test(&src, &format!("{HELPERS}{HOURS}"), "");
        }
        other => fail(&format!("the check doesn't know the goal `{other}`")),
    }
}
