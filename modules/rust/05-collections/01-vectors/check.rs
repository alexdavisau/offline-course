// Checks the vectors lesson: multiples(step, limit) -> Vec<u32> gives the
// multiples of step from step up to limit (included). main's two lines must
// print, then hidden tests call it with other numbers.
use checkkit::*;

const TESTS: &str = r#"
    #[test]
    fn multiples_work() {
        let cases: [(u32, u32, Vec<u32>); 5] = [
            (3, 10, vec![3, 6, 9]),
            (7, 7, vec![7]),
            (5, 4, vec![]),
            (1, 5, vec![1, 2, 3, 4, 5]),
            (10, 35, vec![10, 20, 30]),
        ];
        for (step, limit, want) in cases {
            let got: Vec<u32> = multiples(step, limit);
            if !check_eq(got, want, &format!("multiples({step}, {limit})")) {
                return;
            }
        }
        let many: Vec<u32> = multiples(6, 6000);
        if !check_eq(many.len(), 1000, "the length of multiples(6, 6000)") {
            return;
        }
        check_eq(many[999], 6000, "the last value of multiples(6, 6000)");
    }
"#;

fn main() {
    let mut lesson = Lesson::open();
    let src = lesson.source.clone();
    if !has_code(&src, "fn multiples") {
        fail("write the function multiples above main, starting with the line `fn multiples(step: u32, limit: u32) -> Vec<u32> {`");
        return;
    }
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &["[4, 8, 12, 16, 20]", "5 of them, the second is 8"], "") {
        return;
    }
    lesson.keep_hint = "keep the first line the lesson gives: `fn multiples(step: u32, limit: u32) -> Vec<u32>`".to_string();
    lesson.test(&src, TESTS, "");
}
