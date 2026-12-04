// Checks the parse lesson: main parses `field` (after trim) as a u32 and
// prints "<n> tickets cost <n * price> dollars", or "not a number: " and
// parse's error shown with {}. The starting values must print their line,
// then copies with other values of field (and price) must print theirs, so
// typed-in output fails.
use checkkit::*;

fn main() {
    let lesson = Lesson::open();
    let src = lesson.source.clone();
    if !has_code(&src, ".parse") {
        fail("turn the field into a number with .parse::<u32>()");
        return;
    }
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &["12 tickets cost 60 dollars"], "for the starting values") {
        return;
    }
    let cases: [(&str, &str, &str); 7] = [
        ("\"7\"", "5", "7 tickets cost 35 dollars"),
        ("\"\\t40  \"", "5", "40 tickets cost 200 dollars"),
        ("\"3\"", "8", "3 tickets cost 24 dollars"),
        ("\"ten\"", "5", "not a number: invalid digit found in string"),
        ("\"   \"", "5", "not a number: cannot parse integer from empty string"),
        ("\"-2\"", "5", "not a number: invalid digit found in string"),
        ("\"5000000000\"", "5", "not a number: number too large to fit in target type"),
    ];
    for (field, price, want) in cases {
        let Some(variant) = set_let(&src, "field", field) else {
            fail("keep the line `let field = \" 12 \";`: the check gives field other values");
            return;
        };
        let Some(variant) = set_let(&variant, "price", price) else {
            fail("keep the line `let price = 5;`: the check gives price other values");
            return;
        };
        let Some(ran) = lesson.run(&variant) else { return };
        let what = if price == "5" {
            format!("with field = {field}")
        } else {
            format!("with field = {field} and price = {price}")
        };
        if !expect_lines(&ran, &[want], &what) {
            return;
        }
    }
}
