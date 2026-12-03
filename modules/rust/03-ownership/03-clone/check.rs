// Checks the clone lesson: backup is made with .clone(), so original and
// backup both print, worked out (the check also runs a copy with other text).
use checkkit::*;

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
    // Spaces don't matter: `original . clone( )` counts too.
    let code: String = code_only(src).split_whitespace().collect();
    if !code.contains(".clone()") {
        fail("make backup with .clone(), so each variable owns its own copy: that's what this lesson practises");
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
