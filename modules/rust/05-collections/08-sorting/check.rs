// Checks the sorting lesson: sorted_pairs(&map) -> Vec<(String, u32)> gives
// the map's pairs sorted by name. main's four lines must print, then hidden
// tests call it with an empty map and one of six names.
use checkkit::*;

const TESTS: &str = r#"
    #[test]
    fn pairs() {
        let empty: HashMap<String, u32> = HashMap::new();
        if !check_eq(sorted_pairs(&empty), Vec::<(String, u32)>::new(), "sorted_pairs(&counts) for an empty map") {
            return;
        }
        let mut m: HashMap<String, u32> = HashMap::new();
        for (k, v) in [("b", 1), ("a", 2), ("B", 3), ("c", 0), ("aa", 5), ("ab", 4)] {
            m.insert(k.to_string(), v);
        }
        let want: Vec<(String, u32)> = [("B", 3), ("a", 2), ("aa", 5), ("ab", 4), ("b", 1), ("c", 0)]
            .iter()
            .map(|(k, v)| (k.to_string(), *v))
            .collect();
        let got: Vec<(String, u32)> = sorted_pairs(&m);
        if !check_eq(got, want, "sorted_pairs(&counts) for b 1, a 2, B 3, c 0, aa 5 and ab 4") {
            return;
        }
        check_eq(m.len(), 6, "the map's length after sorted_pairs(&counts)");
    }
"#;

fn main() {
    let mut lesson = Lesson::open();
    let src = lesson.source.clone();
    if !has_code(&src, "fn sorted_pairs") {
        fail("write the function sorted_pairs above main, starting with the line `fn sorted_pairs(counts: &HashMap<String, u32>) -> Vec<(String, u32)> {`");
        return;
    }
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &["Apple: 2", "banana: 1", "fig: 9", "pear: 4"], "") {
        return;
    }
    lesson.keep_hint = "keep `use std::collections::HashMap;` and the first line the lesson gives: `fn sorted_pairs(counts: &HashMap<String, u32>) -> Vec<(String, u32)>`".to_string();
    lesson.test(&src, TESTS, "");
}
