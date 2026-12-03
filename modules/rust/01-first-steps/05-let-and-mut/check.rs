// Checks the let-and-mut lesson: score is made with let mut, points is
// added to it twice, and the score is printed as `score: N`, worked out
// (the check also runs a copy with other starting values).
use checkkit::*;

fn main() {
    let lesson = Lesson::open();
    let src = &lesson.source;
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &["score: 24"], "") {
        return;
    }
    if !has_code(src, "let mut") {
        fail("make score with let mut, then give it its new values: that's what this lesson practises");
        return;
    }
    let variant = set_let(src, "points", "3").and_then(|s| set_let(&s, "score", "5"));
    let Some(variant) = variant else {
        fail("keep the lines that make points and score, with let, at the top of main");
        return;
    };
    if let Some(ran) = lesson.run(&variant) {
        if !expect_lines(&ran, &["score: 11"], "with points = 3 and score = 5") {
            fail("work the score out from points and score, don't type the number in");
        }
    }
}
