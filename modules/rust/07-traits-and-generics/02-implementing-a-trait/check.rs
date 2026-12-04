// Checks the implementing-a-trait lesson: impl Shipping for Parcel
// (describe, and fee replaced: 10 + 2 per kg) and for Letter (describe,
// keeping the default fee and line). main's two lines must print, then
// hidden tests build other parcels and letters.
use checkkit::*;

const TESTS: &str = r#"
    #[test]
    fn parcels() {
        for (kg, text, fee) in [(0, "parcel, 0 kg", 10), (12, "parcel, 12 kg", 34), (1, "parcel, 1 kg", 12)] {
            let parcel = Parcel { kg: kg };
            let got: String = parcel.describe();
            if !check_eq(got.as_str(), text, &format!("describe() of a {kg} kg parcel")) {
                return;
            }
            let got: u32 = parcel.fee();
            if !check_eq(got, fee, &format!("fee() of a {kg} kg parcel")) {
                return;
            }
            let want = format!("{text}: ${fee}");
            if !check_eq(parcel.line(), want, &format!("line() of a {kg} kg parcel")) {
                return;
            }
        }
    }

    #[test]
    fn letters() {
        for to in ["Sam Lee", "Ana"] {
            let letter = Letter { to: String::from(to) };
            let want = format!("letter to {to}");
            let got: String = letter.describe();
            if !check_eq(got.as_str(), want.as_str(), &format!("describe() of a letter to {to}")) {
                return;
            }
            let got: u32 = letter.fee();
            if !check_eq(got, 10, &format!("fee() of a letter to {to}")) {
                return;
            }
            if !check_eq(letter.line(), format!("{want}: $10"), &format!("line() of a letter to {to}")) {
                return;
            }
        }
    }
"#;

fn main() {
    let mut lesson = Lesson::open();
    let src = lesson.source.clone();
    for (code, msg) in [
        ("impl Shipping for Parcel", "write impl Shipping for Parcel below the structs, with describe and fee inside it"),
        ("impl Shipping for Letter", "write impl Shipping for Letter below the structs, with describe inside it"),
    ] {
        if !has_code(&src, code) {
            fail(msg);
            return;
        }
    }
    if count_code(&src, "fn fee") > 2 {
        fail("Letter keeps the default fee: write fee only in the trait and in impl Shipping for Parcel");
        return;
    }
    if count_code(&src, "fn line") > 1 {
        fail("both types keep the default line: write line only in the trait, as the starting file has it");
        return;
    }
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &["parcel, 3 kg: $16", "letter to Jo: $10"], "") {
        return;
    }
    lesson.keep_hint = "keep the trait Shipping and the structs Parcel and Letter as the starting file has them, and the first lines `fn describe(&self) -> String` and `fn fee(&self) -> u32`".to_string();
    lesson.test(&src, TESTS, "");
}
