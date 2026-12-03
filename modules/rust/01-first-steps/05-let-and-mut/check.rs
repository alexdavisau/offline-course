// Checks the let-and-mut lesson: score is made with let mut, points is
// added to it twice, and the score is printed as `score: N`, worked out
// (the check also runs a copy with other starting values).
use checkkit::*;

/// True when the code makes `score` with `let mut` (`let mut score`, as a
/// whole word: not `let mut scores`, and not `let mut` on another name).
fn score_is_mut(src: &str) -> bool {
    let code: Vec<String> = code_only(src)
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect();
    code.windows(3).any(|w| w[0] == "let" && w[1] == "mut" && w[2] == "score")
}

fn main() {
    let lesson = Lesson::open();
    let src = &lesson.source;
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &["score: 24"], "") {
        return;
    }
    if !score_is_mut(src) {
        fail("make score with let mut, then give it its new values: that's what this lesson practises");
        return;
    }
    let variant = set_let(src, "points", "3").and_then(|s| set_let(&s, "score", "5"));
    let Some(variant) = variant else {
        fail("keep the lines that make points and score, with let, at the top of main");
        return;
    };
    if let Some(ran) = lesson.run(&variant) {
        let got = ran.lines();
        if got != ["score: 11"] {
            fail(&format!(
                "with other starting values (points = 3 and score = 5) your program printed `{}` where it should print `score: 11`: make score first, then add points to it twice, working it out from the variables",
                short(&got.join(" / "), 60)
            ));
        }
    }
}
