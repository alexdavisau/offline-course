// Checks the shadowing lesson: a new width is made with let (no mut), three
// times the old one plus 4, between the two println! lines. The check also
// runs a copy with another starting width.
use checkkit::*;

fn main() {
    let lesson = Lesson::open();
    let src = &lesson.source;
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &["before: 6", "after: 22"], "") {
        return;
    }
    let uses_mut = code_only(src)
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .any(|word| word == "mut");
    if uses_mut {
        fail("do it without mut: make a new width with let, using the old one");
        return;
    }
    if count_code(src, "let width") < 2 {
        fail("make a new variable called width with let, worked out from the old width");
        return;
    }
    let Some(variant) = set_let(src, "width", "10") else {
        fail("keep the line let width = 6; at the top of main");
        return;
    };
    if let Some(ran) = lesson.run(&variant) {
        if !expect_lines(&ran, &["before: 10", "after: 34"], "with width = 10") {
            fail("work the new width out from the old one, not typed in, and check the maths");
        }
    }
}
