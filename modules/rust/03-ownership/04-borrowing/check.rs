// Checks the borrowing lesson: fits_on_tag takes a &String, main lends it
// guest and prints guest afterwards, worked out (the check also runs a copy
// with another name). Hidden tests lend it Strings and use them afterwards,
// which only compiles when the function borrows.
use checkkit::*;

const TESTS: &str = r#"
    #[test]
    fn borrows() {
        let cases: [(&str, bool); 4] = [("Maximiliano", false), ("Bo", true), ("Antoinette", true), ("", true)];
        for (text, want) in cases {
            let name = String::from(text);
            let got: bool = fits_on_tag(&name);
            if !check_eq(got, want, &format!("fits_on_tag(&name) with name = \"{text}\"")) {
                return;
            }
            // name is still usable: it was only lent.
            check_eq(name.len(), text.len(), "the name after the call");
        }
    }
"#;

fn main() {
    let mut lesson = Lesson::open();
    lesson.keep_hint = "the parameter should be a `&String`, so the function borrows the name: make the first line `fn fits_on_tag(name: &String) -> bool`".to_string();
    let src = lesson.source.clone();
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &["Charlotte fits: true"], "") {
        return;
    }
    let Some(variant) = set_let(&src, "guest", "String::from(\"Bartholomew\")") else {
        fail("keep the line that makes guest with let, at the top of main");
        return;
    };
    let Some(ran) = lesson.run(&variant) else { return };
    if !expect_lines(&ran, &["Bartholomew fits: false"], "with guest = String::from(\"Bartholomew\")") {
        fail("print guest and what fits_on_tag gives, don't type the line in");
        return;
    }
    lesson.test(&src, TESTS, "");
}
