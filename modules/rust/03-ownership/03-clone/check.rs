// Checks the clone lesson: backup is made with .clone(), so original and
// backup both print, worked out (the check also runs a copy with other text).
use checkkit::*;

/// The value `name` is made from, with spaces dropped: what comes after
/// `let name =` (or `let mut name: String =`) up to the `;`.
fn let_value(src: &str, name: &str) -> Option<String> {
    let code: String = code_only(src).split_whitespace().collect();
    let mut from = 0;
    while let Some(at) = code[from..].find("let") {
        let start = from + at;
        from = start + 3;
        let rest = &code[start + 3..];
        let rest = rest.strip_prefix("mut").unwrap_or(rest);
        let Some(rest) = rest.strip_prefix(name) else { continue };
        let rest = rest.strip_prefix(":String").unwrap_or(rest);
        let Some(rest) = rest.strip_prefix('=') else { continue };
        return rest.split(';').next().map(str::to_string);
    }
    None
}

/// What `backup` is made from, following plain names it is moved from
/// (`let copy = original.clone(); let backup = copy;`), a few steps at most.
fn backup_value(src: &str) -> Option<String> {
    let mut made = let_value(src, "backup")?;
    for _ in 0..3 {
        let plain = !made.is_empty()
            && made.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            && !made.starts_with(|c: char| c.is_ascii_digit());
        if !plain || made == "original" {
            break;
        }
        match let_value(src, &made) {
            Some(v) => made = v,
            None => break,
        }
    }
    Some(made)
}

fn main() {
    let lesson = Lesson::open();
    let src = &lesson.source;
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(
        &ran,
        &["original: Draft 1: the plan", "backup: Draft 1: the plan"],
        "",
    ) {
        return;
    }
    // Spaces don't matter: `original . clone( )` counts too. The clone must
    // be what makes backup, not a clone made later while printing.
    let made = backup_value(src).unwrap_or_default();
    if !["original.clone()", "(&original).clone()", "String::clone(&original)"].contains(&made.as_str()) {
        fail("make backup with original.clone(), as in `let backup = original.clone();`, so each variable owns its own copy: that's what this lesson practises");
        return;
    }
    let Some(variant) = set_let(src, "original", "String::from(\"Shopping list\")") else {
        fail("keep the line that makes original with let, at the top of main");
        return;
    };
    if let Some(ran) = lesson.run(&variant) {
        if !expect_lines(
            &ran,
            &["original: Shopping list", "backup: Shopping list"],
            "with original = String::from(\"Shopping list\")",
        ) {
            fail("print original and backup themselves, don't type the text in");
        }
    }
}
