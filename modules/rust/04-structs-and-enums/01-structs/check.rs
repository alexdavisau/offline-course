// Checks the structs lesson: struct Shift { worker: String, hours: u32,
// rate: u32 } and pay(shift: &Shift) -> u32, hours times rate. main's line
// must print, then hidden tests build other shifts by their fields.
use checkkit::*;

const TESTS: &str = r#"
    #[test]
    fn pay_works() {
        let cases: [(&str, u32, u32, u32); 4] = [("Tom", 0, 30, 0), ("Ana", 8, 25, 200), ("Raj", 1, 45, 45), ("Lee", 12, 31, 372)];
        for (name, hours, rate, want) in cases {
            let shift = Shift { worker: String::from(name), hours: hours, rate: rate };
            let got: u32 = pay(&shift);
            if !check_eq(got, want, &format!("pay(&shift) for {name}, {hours} hours at ${rate}")) {
                return;
            }
            check_eq(shift.worker.as_str(), name, "the shift's worker after the call");
        }
    }
"#;

fn main() {
    let mut lesson = Lesson::open();
    let src = lesson.source.clone();
    if !has_code(&src, "struct Shift") {
        fail("define the struct Shift above main, with the fields worker, hours and rate");
        return;
    }
    if !has_code(&src, "fn pay") {
        fail("write the function pay above main, starting with the line `fn pay(shift: &Shift) -> u32 {`");
        return;
    }
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &["Mia earns $192"], "") {
        return;
    }
    lesson.keep_hint = "keep the names the lesson gives: `struct Shift` with the fields `worker: String`, `hours: u32` and `rate: u32`, and the first line `fn pay(shift: &Shift) -> u32`".to_string();
    lesson.test(&src, TESTS, "");
}
