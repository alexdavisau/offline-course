// Checks the if-expression lesson: grade is picked with `let grade = if …`
// from mark, and printed as `grade: <word>`. The check also runs copies with
// other marks, on and either side of each boundary.
use checkkit::*;

fn main() {
    let lesson = Lesson::open();
    let src = &lesson.source;
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &["grade: credit"], "") {
        return;
    }
    let squeezed: String = code_only(src).split_whitespace().collect();
    if !squeezed.contains("=if") {
        fail("store the grade with let grade = if …, so the if gives the value, then print grade once");
        return;
    }
    let cases = [
        ("85", "distinction"),
        ("65", "credit"),
        ("64", "pass"),
        ("50", "pass"),
        ("49", "fail"),
    ];
    let mut runs = Vec::new();
    for (mark, _) in cases {
        let Some(variant) = set_let(src, "mark", mark) else {
            fail("keep the line let mark = 72; at the top of main");
            return;
        };
        let Some(ran) = lesson.run(&variant) else { return };
        runs.push(ran);
    }
    if runs.iter().all(|r| r.lines() == ["grade: credit"]) {
        fail("your program prints `grade: credit` for every mark the check tried: work the grade out from mark with if, don't type it in");
        return;
    }
    for ((mark, want), ran) in cases.iter().zip(&runs) {
        let want_line = format!("grade: {want}");
        if !expect_lines(ran, &[&want_line], &format!("with mark = {mark}")) {
            if ["85", "65", "50"].contains(mark) {
                fail(&format!(
                    "a mark of exactly {mark} should give {want}: \"or more\" includes the number itself, so use >="
                ));
            }
            return;
        }
    }
}
