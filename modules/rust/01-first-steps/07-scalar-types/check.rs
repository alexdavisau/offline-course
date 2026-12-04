// Checks the scalar-types lesson: the average of total and count, worked
// out as an f64 and printed to one decimal place. The check also runs
// copies with other values, where whole-number division would be wrong.
use checkkit::*;

fn main() {
    let lesson = Lesson::open();
    let src = &lesson.source;
    let Some(ran) = lesson.run_main() else { return };
    let lines = ran.lines();
    if lines.first().map(String::as_str) == Some("average: 7.0") {
        fail("the average lost its fraction: dividing two whole numbers drops it, so turn them into f64 before you divide");
        return;
    }
    if lines.first().map(String::as_str) == Some("average: 7") {
        fail("dividing two whole numbers drops the fraction: turn them into f64 before you divide, and show one decimal place");
        return;
    }
    if !expect_lines(&ran, &["average: 7.3"], "") {
        return;
    }
    // A learner who wrote 22.0 or 3.0 gets decimal values in the copies too.
    let total_dot = has_code(src, "22.");
    let count_dot = has_code(src, "3.");
    let dot = |v: &str, yes: bool| if yes { format!("{v}.0") } else { v.to_string() };
    for (total, count, want) in [("50", "4", "average: 12.5"), ("10", "6", "average: 1.7")] {
        let variant = set_let(src, "total", &dot(total, total_dot))
            .and_then(|s| set_let(&s, "count", &dot(count, count_dot)));
        let Some(variant) = variant else {
            fail("keep the lines let total = 22; and let count = 3; at the top of main");
            return;
        };
        let what = format!("with total = {total} and count = {count}");
        let Some(ran) = lesson.run(&variant) else { return };
        if !expect_lines(&ran, &[want], &what) {
            fail("work the average out from total and count, not typed in, and check the maths");
            return;
        }
    }
}
