// Checks the loops lesson: a for loop prints `table x n = product` for each
// n from 1 to last. The check also runs copies with other table and last
// values, so typed-in lines fail.
use checkkit::*;

fn expected(table: i32, last: i32) -> Vec<String> {
    (1..=last).map(|n| format!("{table} x {n} = {}", table * n)).collect()
}

fn main() {
    let lesson = Lesson::open();
    let src = &lesson.source;
    let Some(ran) = lesson.run_main() else { return };
    let lines = ran.lines();
    let want = expected(7, 4);
    if lines.first().is_some_and(|l| l.starts_with("7 x 0 ")) {
        fail("the first line is for 0: start the range at 1");
        return;
    }
    if lines.len() + 1 == want.len() && lines[..] == want[..lines.len()] {
        fail("the line for last (`7 x 4 = 28`) is missing: `..` stops before its end, `..=` includes it");
        return;
    }
    let want: Vec<&str> = want.iter().map(String::as_str).collect();
    if !expect_lines(&ran, &want, "") {
        return;
    }
    if !has_code(src, "for ") {
        fail("print the lines with a for loop over a range: that's what this lesson practises");
        return;
    }
    for (table, last) in [(3, 6), (9, 1)] {
        let variant = set_let(src, "table", &table.to_string())
            .and_then(|s| set_let(&s, "last", &last.to_string()));
        let Some(variant) = variant else {
            fail("keep the lines let table = 7; and let last = 4; at the top of main");
            return;
        };
        let what = format!("with table = {table} and last = {last}");
        let Some(ran) = lesson.run(&variant) else { return };
        let want = expected(table, last);
        let want: Vec<&str> = want.iter().map(String::as_str).collect();
        if !expect_lines(&ran, &want, &what) {
            fail("work each line out from table and the loop's number, and loop up to last: don't type the lines in");
            return;
        }
    }
}
