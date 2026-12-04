// Checks the hashmaps lesson: price_of(&map, item) -> u32 (0 when missing)
// and order_total(&map, &[&str]) -> u32. main's three lines must print, then
// hidden tests build another map and call both.
use checkkit::*;

const TESTS: &str = r#"
    fn other_menu() -> HashMap<String, u32> {
        let mut m: HashMap<String, u32> = HashMap::new();
        m.insert(String::from("scone"), 450);
        m.insert(String::from("chai"), 520);
        m
    }

    #[test]
    fn prices() {
        let m = other_menu();
        for (item, want) in [("scone", 450), ("Scone", 0), ("cake", 0)] {
            let got: u32 = price_of(&m, item);
            if !check_eq(got, want, &format!("price_of(&prices, {item:?}) for a map of scone 450 and chai 520")) {
                return;
            }
        }
    }

    #[test]
    fn totals() {
        let m = other_menu();
        let cases: [(&[&str], u32); 3] = [(&[], 0), (&["chai", "chai", "scone"], 1490), (&["cake", "chai"], 520)];
        for (items, want) in cases {
            let got: u32 = order_total(&m, items);
            if !check_eq(got, want, &format!("order_total(&prices, &{items:?}) for a map of scone 450 and chai 520")) {
                return;
            }
        }
    }
"#;

fn main() {
    let mut lesson = Lesson::open();
    let src = lesson.source.clone();
    for (name, line) in [
        ("price_of", "fn price_of(prices: &HashMap<String, u32>, item: &str) -> u32 {"),
        ("order_total", "fn order_total(prices: &HashMap<String, u32>, items: &[&str]) -> u32 {"),
    ] {
        if !has_code(&src, &format!("fn {name}")) {
            fail(&format!("write the function {name} above main, starting with the line `{line}`"));
            return;
        }
    }
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &["400", "0", "1430"], "") {
        return;
    }
    lesson.keep_hint = "keep `use std::collections::HashMap;` and the first lines the lesson gives: `fn price_of(prices: &HashMap<String, u32>, item: &str) -> u32` and `fn order_total(prices: &HashMap<String, u32>, items: &[&str]) -> u32`".to_string();
    lesson.test(&src, TESTS, "");
}
