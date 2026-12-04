// Checks the generic-functions lesson: a generic largest(items: &[T]) -> T
// giving the largest value of a slice that isn't empty. main's three lines
// must print, then hidden tests call it with i32, f64, char and &str slices.
use checkkit::*;

const TESTS: &str = r#"
    #[test]
    fn whole_numbers() {
        for (items, want) in [(vec![-5, -2, -9], -2), (vec![7], 7), (vec![30, 1, 2], 30), (vec![1, 2, 30], 30), (vec![4, 4, 4], 4)] {
            let got: i32 = largest(&items);
            if !check_eq(got, want, &format!("largest(&{items:?})")) {
                return;
            }
        }
    }

    #[test]
    fn other_types() {
        let got: f64 = largest(&[-1.5, -0.25, -8.0]);
        if !check_close(got, -0.25, "largest(&[-1.5, -0.25, -8.0])") {
            return;
        }
        let got: char = largest(&['b', 'a', 'y', 'c']);
        if !check_eq(got, 'y', "largest(&['b', 'a', 'y', 'c'])") {
            return;
        }
        let got: &str = largest(&["fig", "pear", "apple"]);
        check_eq(got, "pear", "largest(&[\"fig\", \"pear\", \"apple\"])");
    }
"#;

fn main() {
    let mut lesson = Lesson::open();
    let src = lesson.source.clone();
    if !has_code(&src, "fn largest") {
        fail("write the function largest above main, starting with the line `fn largest<T>(items: &[T]) -> T {` and adding the bounds it needs");
        return;
    }
    if !has_code(&src, "fn largest<") {
        fail("make largest generic: start it with `fn largest<T>`, so it takes a slice of any type that can be compared, not only one type");
        return;
    }
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &["17", "2.25", "z"], "") {
        return;
    }
    lesson.keep_hint = "keep the name largest, one type parameter, and its parameter and return types: `fn largest<T: …>(items: &[T]) -> T`".to_string();
    lesson.test(&src, TESTS, "");
}
