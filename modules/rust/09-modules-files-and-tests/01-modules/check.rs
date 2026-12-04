// Checks the modules lesson: Item, label and total moved into `mod till`,
// with `pub` on what main uses (the struct, its fields and both functions),
// and with_gst left outside, reached with super:: (or crate::); a hidden
// test calls the top-level with_gst, so moving it into till fails. main's three
// lines must print, then hidden tests call till::label and till::total by
// their paths with other items, from outside the module, so anything left
// private doesn't compile.
use checkkit::*;

const TESTS: &str = r#"
    #[test]
    fn label_by_its_path() {
        let item = till::Item { name: String::from("tea"), cents: 300 };
        let got: String = till::label(&item);
        check_eq(got.as_str(), "tea 300c", "till::label of tea at 300 cents");
    }

    #[test]
    fn with_gst_stays_outside() {
        check_eq(with_gst(100), 110, "with_gst(100), outside the module");
    }

    #[test]
    fn total_by_its_path() {
        let items = [
            till::Item { name: String::from("eggs"), cents: 600 },
            till::Item { name: String::from("jam"), cents: 1000 },
            till::Item { name: String::from("salt"), cents: 95 },
        ];
        let got: u32 = till::total(&items);
        if !check_eq(got, 1864, "till::total of items at 600, 1000 and 95 cents") {
            return;
        }
        let none: [till::Item; 0] = [];
        check_eq(till::total(&none), 0, "till::total of no items");
    }
"#;

fn main() {
    let mut lesson = Lesson::open();
    let src = lesson.source.clone();
    if !has_code(&src, "mod till") {
        fail("put Item, label and total inside a module: write `mod till {` above them and `}` after them");
        return;
    }
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &["bread 450c", "milk 320c", "total with GST: 847c"], "") {
        return;
    }
    if !has_code(&src, "super::") && !has_code(&src, "crate::") {
        fail("keep with_gst outside the module, where the starting file has it, and call it from inside till with super::with_gst");
        return;
    }
    lesson.keep_hint = "keep the names the lesson gives: `mod till` holding `struct Item` with the fields `name: String` and `cents: u32`, and the first lines `fn label(item: &Item) -> String` and `fn total(items: &[Item]) -> u32`, each with `pub`; `fn with_gst` stays outside the module, at the top".to_string();
    lesson.test(&src, TESTS, "");
}
