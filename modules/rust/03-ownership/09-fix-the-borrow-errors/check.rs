// Checks the fix-the-borrow-errors project, one goal per run (the goal's
// name is the check's first argument). The starter has five broken
// functions, each in a section that starts at a marker line such as
// `// ----- fix 3 -----` and ends at the next marker; `// ----- main -----`
// starts main. Goals fix1 to fix5 each build a copy of the learner's file
// with every line outside that one section blanked (the same number of
// lines, so compiler errors keep their line numbers, and a stub main on
// the file's last line, which is never in a fix's section), then run that
// section's hidden tests. The stub must be on the last line: the hidden
// tests are added after the source with its trailing blank lines trimmed,
// so blank last lines would let them start inside the learner's line
// numbers, and an error in them would read as the learner's own. So
// each goal ticks off as soon as its fix is right, even while other
// sections still don't compile. The goal `program` runs the whole file.
use checkkit::*;

const MARKERS: [&str; 6] = ["fix 1", "fix 2", "fix 3", "fix 4", "fix 5", "main"];

const FIX_1: &str = r#"
    #[test]
    fn fix_1() {
        for title in ["Persuasion", "Emma", ""] {
            let (kept, lent) = keep_and_lend(String::from(title));
            let got: (&str, &str) = (kept.as_str(), lent.as_str());
            if !check_eq(got, (title, title), &format!("keep_and_lend(String::from(\"{title}\"))")) {
                return;
            }
        }
    }
"#;

const FIX_2: &str = r#"
    #[test]
    fn fix_2() {
        // is_long only reads the title, so the check lends it one and uses it again.
        for (text, want) in [("Middlemarch", false), ("Frankenstein", false), ("Wuthering Heights", true)] {
            let title = String::from(text);
            let got: bool = is_long(&title);
            if !check_eq(got, want, &format!("is_long(&title) with title = \"{text}\"")) {
                return;
            }
            check_eq(title.len(), text.len(), "the title after the call");
        }
        let cases = [("Dune", "Shelf A: Dune"), ("Little Women", "Shelf A: Little Women"), ("Great Expectations", "Shelf B: Great Expectations")];
        for (text, want) in cases {
            let got: String = shelf_label(String::from(text));
            if !check_eq(got.as_str(), want, &format!("shelf_label(String::from(\"{text}\"))")) {
                return;
            }
        }
    }
"#;

const FIX_3: &str = r#"
    #[test]
    fn fix_3() {
        for text in ["Return Dune", ""] {
            let mut note = String::from(text);
            add_due_date(&mut note);
            let want = format!("{text} (due Friday)");
            if !check_eq(note.as_str(), want.as_str(), &format!("note after add_due_date(&mut note) with note = \"{text}\"")) {
                return;
            }
        }
    }
"#;

const FIX_4: &str = r#"
    #[test]
    fn fix_4() {
        for (name, want) in [("Ana", "Dear Ana, your book is due."), ("Mr Okafor", "Dear Mr Okafor, your book is due.")] {
            let got: String = reminder(name);
            if !check_eq(got.as_str(), want, &format!("reminder(\"{name}\")")) {
                return;
            }
        }
    }
"#;

const FIX_5: &str = r#"
    #[test]
    fn fix_5() {
        let card = String::from("LIB-7310");
        let got: &str = card_number(&card);
        if !check_eq(got, "7310", "card_number(&card) with card = \"LIB-7310\"") {
            return;
        }
        let got: &str = card_number("LIB-1");
        check_eq(got, "1", "card_number(\"LIB-1\")");
    }
"#;

/// Which marker a line is, if any: a comment like `// ----- fix 3 -----`.
fn marker(line: &str) -> Option<usize> {
    let rest = line.trim().strip_prefix("//")?;
    if !rest.contains("--") {
        return None;
    }
    let label = rest.trim().trim_matches('-').trim().to_lowercase();
    let label = label.split_whitespace().collect::<Vec<_>>().join(" ");
    MARKERS.iter().position(|m| *m == label)
}

fn marker_line(k: usize) -> String {
    format!("// ----- {} -----", MARKERS[k])
}

/// The line index of marker `k`, or a message saying what to put back.
fn find_marker(lines: &[&str], k: usize) -> Result<usize, String> {
    let found: Vec<usize> = (0..lines.len())
        .filter(|&i| marker(lines[i]) == Some(k))
        .collect();
    match found.len() {
        0 => Err(format!(
            "put back the marker line `{}`: the check uses the marker lines to find each fix, so keep them all, each above the code it marks",
            marker_line(k)
        )),
        1 => Ok(found[0]),
        _ => Err(format!(
            "the marker line `{}` is there {} times: keep just one, above the code it marks",
            marker_line(k),
            found.len()
        )),
    }
}

/// The learner's file with every line outside section `k` blanked, and
/// `fn main() {}` on the last line (after main's marker, so never in a
/// fix's section).
fn section(src: &str, k: usize) -> Result<String, String> {
    let lines: Vec<&str> = src.split_inclusive('\n').collect();
    let start = find_marker(&lines, k)?;
    let end = find_marker(&lines, k + 1)?;
    if end < start {
        return Err(format!(
            "keep the marker lines in their order: `{}` comes before `{}`",
            marker_line(k),
            marker_line(k + 1)
        ));
    }
    let mut out = String::with_capacity(src.len());
    for (i, line) in lines.iter().enumerate() {
        let newline = if line.ends_with('\n') { "\n" } else { "" };
        if i + 1 == lines.len() {
            out.push_str("fn main() {}");
            out.push_str(newline);
        } else if i > start && i < end {
            out.push_str(line);
        } else {
            out.push_str(newline);
        }
    }
    Ok(out)
}

fn main() {
    let mut lesson = Lesson::open();
    let src = lesson.source.clone();
    let (k, tests, keep) = match goal().as_str() {
        "fix1" => (0, FIX_1, "keep the first line `fn keep_and_lend(book: String) -> (String, String)` as the lesson gives it"),
        "fix2" => (1, FIX_2, "is_long only reads the title, so it should borrow it: make its first line `fn is_long(title: &String) -> bool` (or `&str`), and keep `fn shelf_label(title: String) -> String`"),
        "fix3" => (2, FIX_3, "add_due_date should change the caller's note through a mutable reference: make its first line `fn add_due_date(note: &mut String)`"),
        "fix4" => (3, FIX_4, "keep the first line `fn reminder(name: &str) -> String` as the lesson gives it"),
        "fix5" => (4, FIX_5, "card_number should give back a slice of card, not a new String: keep its first line `fn card_number(card: &str) -> &str`"),
        "program" => {
            let Some(ran) = lesson.run_main() else { return };
            expect_lines(
                &ran,
                &[
                    "kept: Emma, lent: Emma",
                    "Shelf A: Dune",
                    "Shelf B: Pride and Prejudice",
                    "Return Emma (due Friday)",
                    "Dear Sam, your book is due.",
                    "card 0042",
                ],
                "",
            );
            return;
        }
        other => {
            fail(&format!("the check doesn't know the goal `{other}`"));
            return;
        }
    };
    let only = match section(&src, k) {
        Ok(s) => s,
        Err(msg) => {
            fail(&msg);
            return;
        }
    };
    lesson.keep_hint = keep.to_string();
    lesson.test(&only, tests, "");
}
