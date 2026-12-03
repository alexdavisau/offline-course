// Checks the hello lesson: the program prints the two lines exactly.
use checkkit::*;

fn main() {
    let lesson = Lesson::open();
    let Some(ran) = lesson.run_main() else { return };
    let ok = expect_lines(
        &ran,
        &["Rust checks before it runs", "Ferris is the Rust crab"],
        "",
    );
    if !ok && has_code(&lesson.source, "print!(") {
        fail("print! doesn't end the line: println! does");
    }
}
