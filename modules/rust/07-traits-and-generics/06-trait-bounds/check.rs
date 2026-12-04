// Checks the trait-bounds lesson: total<T: Weight>(&[T]) -> u32 (a bound
// after T), label<T>(&T) -> String with a where clause (Weight and
// Display), and is_heavy(&impl Weight) -> bool (1000 g or more). main's six
// lines must print, then hidden tests call all three with Apple, Bag and a
// third type of the check's own, so only generic versions compile.
use checkkit::*;

const TESTS: &str = r#"
    struct Melon {
        kg: u32,
    }

    impl Weight for Melon {
        fn grams(&self) -> u32 {
            self.kg * 1000
        }
    }

    impl fmt::Display for Melon {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            write!(f, "melon")
        }
    }

    #[test]
    fn totals() {
        let got: u32 = total(&[Apple { grams: 100 }]);
        if !check_eq(got, 100, "total(&[Apple { grams: 100 }])") {
            return;
        }
        let none: [Bag; 0] = [];
        let got: u32 = total(&none);
        if !check_eq(got, 0, "total of no bags") {
            return;
        }
        let got: u32 = total(&[Bag { apples: 1 }, Bag { apples: 2 }, Bag { apples: 3 }]);
        if !check_eq(got, 900, "total(&[Bag { apples: 1 }, Bag { apples: 2 }, Bag { apples: 3 }])") {
            return;
        }
        let got: u32 = total(&[Melon { kg: 2 }, Melon { kg: 3 }]);
        check_eq(got, 5000, "total of a 2 kg and a 3 kg melon (a type of the check's own, with Weight)");
    }

    #[test]
    fn labels() {
        let got: String = label(&Apple { grams: 95 });
        if !check_eq(got.as_str(), "apple: 95 g", "label(&Apple { grams: 95 })") {
            return;
        }
        let got: String = label(&Bag { apples: 2 });
        if !check_eq(got.as_str(), "bag of 2 apples: 300 g", "label(&Bag { apples: 2 })") {
            return;
        }
        let got: String = label(&Melon { kg: 4 });
        check_eq(got.as_str(), "melon: 4000 g", "label of a 4 kg melon (a type of the check's own, with Weight and Display)");
    }

    #[test]
    fn heavy() {
        let cases = [(1000, true), (999, false), (0, false), (2500, true)];
        for (grams, want) in cases {
            let got: bool = is_heavy(&Apple { grams: grams });
            if grams == 1000 && !got {
                fail("is_heavy(&Apple { grams: 1000 }) gives false, but 1000 g or more is heavy: \"or more\" includes 1000, so use >=");
                return;
            }
            if !check_eq(got, want, &format!("is_heavy(&Apple {{ grams: {grams} }})")) {
                return;
            }
        }
        if !check_eq(is_heavy(&Bag { apples: 6 }), false, "is_heavy(&Bag { apples: 6 })") {
            return;
        }
        check_eq(is_heavy(&Melon { kg: 1 }), true, "is_heavy of a 1 kg melon (a type of the check's own)");
    }
"#;

fn main() {
    let mut lesson = Lesson::open();
    let src = lesson.source.clone();
    for (code, msg) in [
        ("fn total", "write the function total above main, starting with `fn total<T: …>(items: &[T]) -> u32`"),
        ("fn label", "write the function label above main, starting with `fn label<T>(item: &T) -> String` and a where clause"),
        ("fn is_heavy", "write the function is_heavy above main, starting with `fn is_heavy(item: &impl …) -> bool`"),
    ] {
        if !has_code(&src, code) {
            fail(msg);
            return;
        }
    }
    // label's first line, from `fn label` to its `{`, must hold a where clause.
    let code = code_only(&src);
    let label = &code[code.find("fn label").unwrap_or(0)..];
    let head = &label[..label.find('{').unwrap_or(label.len())];
    if !head.split_whitespace().any(|w| w == "where") {
        fail("give label its bounds in a where clause, after `-> String`: `where T: …,` on the lines before its `{`");
        return;
    }
    // is_heavy's parameters, spaces ignored, must say &impl Weight.
    let heavy = &code[code.find("fn is_heavy").unwrap_or(0)..];
    let params: String = heavy[..heavy.find(')').unwrap_or(heavy.len())].split_whitespace().collect();
    if !params.contains("&implWeight") {
        fail("give is_heavy the parameter type `&impl Weight`, the short way to write a bound");
        return;
    }
    let Some(ran) = lesson.run_main() else { return };
    let want = ["330", "1500", "apple: 180 g", "bag of 6 apples: 900 g", "false", "true"];
    if !expect_lines(&ran, &want, "") {
        return;
    }
    lesson.keep_hint = "keep the trait Weight, the structs and their impl blocks as the starting file has them, and make each function generic: `fn total<T: Weight>(items: &[T]) -> u32`, `fn label<T>(item: &T) -> String` with `where T: Weight + fmt::Display`, and `fn is_heavy(item: &impl Weight) -> bool`".to_string();
    lesson.test(&src, TESTS, "");
}
