// Checks the iterating lesson: total(&[u32]) -> u32 and
// count_between(&[u32], low, high) -> u32 (both ends included). main's two
// lines must print, then hidden tests call both with other values.
use checkkit::*;

const TESTS: &str = r#"
    #[test]
    fn totals() {
        let cases: [(Vec<u32>, u32); 3] = [(vec![], 0), (vec![5], 5), (vec![1, 2, 3, 4], 10)];
        for (values, want) in cases {
            let got: u32 = total(&values);
            if !check_eq(got, want, &format!("total(&{values:?})")) {
                return;
            }
        }
    }

    #[test]
    fn between() {
        let five: Vec<u32> = vec![5, 10, 15, 20];
        let cases: [(u32, u32, u32); 4] = [(10, 15, 2), (0, 100, 4), (16, 19, 0), (20, 10, 0)];
        for (low, high, want) in cases {
            let got: u32 = count_between(&five, low, high);
            if !check_eq(got, want, &format!("count_between(&[5, 10, 15, 20], {low}, {high})")) {
                return;
            }
        }
        let none: Vec<u32> = vec![];
        check_eq(count_between(&none, 0, 10), 0, "count_between(&[], 0, 10)");
    }
"#;

fn main() {
    let mut lesson = Lesson::open();
    let src = lesson.source.clone();
    for (name, line) in [
        ("total", "fn total(values: &[u32]) -> u32 {"),
        ("count_between", "fn count_between(values: &[u32], low: u32, high: u32) -> u32 {"),
    ] {
        if !has_code(&src, &format!("fn {name}")) {
            fail(&format!("write the function {name} above main, starting with the line `{line}`"));
            return;
        }
    }
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &["total 48249", "3 days from 8000 to 12000"], "") {
        return;
    }
    lesson.keep_hint = "keep the first lines the lesson gives: `fn total(values: &[u32]) -> u32` and `fn count_between(values: &[u32], low: u32, high: u32) -> u32`".to_string();
    lesson.test(&src, TESTS, "");
}
