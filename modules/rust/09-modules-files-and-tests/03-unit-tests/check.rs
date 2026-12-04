// Checks the unit-tests lesson. The learner writes at least three #[test]
// functions for the given fee function. Hidden tests (filter
// "trainer_check", so the learner's own tests don't run with them) first
// make sure fee still works as given. Then the learner's tests are run as
// they are (all must pass) and against three broken fees swapped in for
// the learner's (fn fee renamed on its own line, so line numbers stay):
// one charging for the first hour, one leaving out a part hour, one
// charging 250 cents an hour. Each must make at least one test fail.
use checkkit::*;

const FEE_WORKS: &str = r#"
    #[test]
    fn trainer_check_fee_as_given() {
        for (minutes, want) in [(0, 0), (60, 0), (61, 300), (120, 300), (180, 600), (181, 900)] {
            let got = fee(minutes);
            if got != want {
                fail(&format!("fee({minutes}) gives {got}, but the starting file's fee gives {want}: keep the fee function as it was, since the task is to test it, not to change it (press Reset to get it back, then copy your tests over)"));
                return;
            }
        }
    }
"#;

/// The broken fees, each with what the learner's tests should then notice.
const BROKEN: [(&str, &str); 3] = [
    (
        "if minutes <= 60 { 300 } else { trainer_real_fee(minutes) }",
        "your tests didn't notice a fee that charges 300 cents for the first hour: test a stay of an hour or less, and compare with the fee worked out by hand",
    ),
    (
        "if minutes <= 60 { 0 } else { (minutes - 60) / 60 * 300 }",
        "your tests didn't notice a fee that leaves out the part of an hour at the end: test a stay that ends part-way through an hour, and compare with the fee worked out by hand",
    ),
    (
        "trainer_real_fee(minutes) / 300 * 250",
        "your tests didn't notice a fee of 250 cents an hour instead of 300: check what fee gives for a stay that costs something, with assert_eq!, against the fee worked out by hand",
    ),
];

/// The source with the learner's `fn fee(` (outside comments and strings)
/// turned into a broken fee followed by the learner's own, renamed, on the
/// same line. None when there is no `fn fee(`.
fn with_broken_fee(src: &str, body: &str) -> Option<String> {
    let code = code_only(src);
    let mut from = 0;
    loop {
        let at = from + code[from..].find("fn fee(")?;
        from = at + 7;
        if code[..at].chars().next_back().is_some_and(|c| c.is_alphanumeric() || c == '_') {
            continue;
        }
        return Some(format!(
            "{}fn fee(minutes: u32) -> u32 {{ {body} }} #[allow(dead_code)] fn trainer_real_fee({}",
            &src[..at],
            &src[at + 7..]
        ));
    }
}

fn main() {
    let mut lesson = Lesson::open();
    let src = lesson.source.clone();
    let written = count_code(&src, "#[test]");
    if written < 3 {
        fail(&format!("write at least three tests, each a function marked #[test] inside #[cfg(test)] mod tests: there {} {written} so far", if written == 1 { "is" } else { "are" }));
        return;
    }
    lesson.keep_hint = "keep the first line `fn fee(minutes: u32) -> u32` as the starting file has it".to_string();
    if !lesson.test(&src, FEE_WORKS, "trainer_check") {
        return;
    }
    let Some(ran) = lesson.run_tests(&src, &[]) else { return };
    let results = test_results(&ran.stdout);
    if results.len() < 3 {
        fail(&format!("cargo test ran {} of your tests: write at least three, each marked #[test], inside #[cfg(test)] mod tests", results.len()));
        return;
    }
    for (name, passed) in &results {
        if !passed {
            let why = match test_panic(&ran.stdout, name) {
                Some((msg, line)) if line > 0 => format!(" (line {line}: {})", short(&msg, 100)),
                Some((msg, _)) => format!(" ({})", short(&msg, 100)),
                None => String::new(),
            };
            fail(&format!("your test {name} fails on the fee function as given{why}: work out what fee should give by hand, and test that"));
            return;
        }
    }
    for (body, message) in BROKEN {
        let Some(broken) = with_broken_fee(&src, body) else {
            fail("keep the line `fn fee(minutes: u32) -> u32 {` as the starting file has it");
            return;
        };
        let Some(ran) = lesson.run_tests(&broken, &[]) else { return };
        if test_results(&ran.stdout).iter().all(|(_, passed)| *passed) {
            fail(message);
            return;
        }
    }
}
