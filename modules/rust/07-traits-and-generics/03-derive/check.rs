// Checks the derive lesson: enum Size needs Debug, Clone, Copy, PartialEq,
// Eq, Hash, PartialOrd and Ord for main to compile. main's five lines must
// print, then hidden tests use each derived trait on other values, with the
// variants still in the order Small, Medium, Large.
use checkkit::*;

const TESTS: &str = r#"
    #[test]
    fn derived() {
        let a = Size::Medium;
        let b = a;
        if !check_eq(a == b, true, "Size::Medium == Size::Medium (after a copy)") {
            return;
        }
        let c = Size::Small.clone();
        if !check_eq(format!("{:?}", c), String::from("Small"), "format!(\"{:?}\", Size::Small.clone())") {
            return;
        }
        if !check_eq(Size::Large != Size::Small, true, "Size::Large != Size::Small") {
            return;
        }
        if !check_eq(Size::Large > Size::Medium, true, "Size::Large > Size::Medium") {
            return;
        }
        let mut sizes = vec![Size::Medium, Size::Large, Size::Small, Size::Medium];
        sizes.sort();
        if !check_eq(sizes, vec![Size::Small, Size::Medium, Size::Medium, Size::Large], "sorting [Medium, Large, Small, Medium]") {
            return;
        }
        let mut stock: HashMap<Size, u32> = HashMap::new();
        stock.insert(Size::Small, 4);
        stock.insert(Size::Large, 9);
        check_eq(stock.get(&Size::Large), Some(&9), "a HashMap<Size, u32> holding Large: 9, asked for Large");
    }
"#;

fn main() {
    let mut lesson = Lesson::open();
    let src = lesson.source.clone();
    if !has_code(&src, "#[derive(") {
        fail("add a #[derive(…)] line on the line above `enum Size`, listing the traits main needs");
        return;
    }
    let Some(ran) = lesson.run_main() else { return };
    let want = ["[Small, Medium, Large, Large]", "first was Large", "true", "true", "Some(2)"];
    if !expect_lines(&ran, &want, "") {
        return;
    }
    lesson.keep_hint = "derive every trait main needs, including Copy, keep main as the starting file has it, and keep `enum Size` with its variants Small, Medium and Large, in that order".to_string();
    lesson.test(&src, TESTS, "");
}
