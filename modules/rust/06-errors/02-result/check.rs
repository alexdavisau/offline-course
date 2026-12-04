// Checks the result lesson: withdraw(balance, amount) -> Result<u32, String>
// gives Ok(balance - amount), or Err with one of two fixed texts (an amount
// of 0 first, then not enough money), and show(balance, amount) prints the
// Ok or the Err. main's four lines must print, hidden tests call withdraw on
// both arms, then a copy whose main calls show with other values must print
// their lines, so typed-in output fails.
use checkkit::*;

const TESTS: &str = r#"
    #[test]
    fn withdraw_works() {
        let ok_cases = [(100, 30, 70), (45, 45, 0), (1, 1, 0), (9, 4, 5)];
        for (balance, amount, left) in ok_cases {
            let got: Result<u32, String> = withdraw(balance, amount);
            if !check_eq(got, Ok(left), &format!("withdraw({balance}, {amount})")) {
                return;
            }
        }
        let err_cases = [
            (50, 80, "not enough money: the balance is 50"),
            (7, 8, "not enough money: the balance is 7"),
            (0, 5, "not enough money: the balance is 0"),
            (20, 0, "the amount must be more than 0"),
            (0, 0, "the amount must be more than 0"),
        ];
        for (balance, amount, text) in err_cases {
            let got: Result<u32, String> = withdraw(balance, amount);
            if !check_eq(got, Err(String::from(text)), &format!("withdraw({balance}, {amount})")) {
                return;
            }
        }
    }
"#;

const OTHER_MAIN: &str = "
fn main() {
    show(9, 4);
    show(3, 5);
    show(8, 0);
    show(12, 12);
}
";

const OTHER: [&str; 4] = [
    "took 4, 5 left",
    "refused: not enough money: the balance is 3",
    "refused: the amount must be more than 0",
    "took 12, 0 left",
];

const SAMPLE: [&str; 4] = [
    "took 30, 70 left",
    "refused: not enough money: the balance is 50",
    "refused: the amount must be more than 0",
    "took 45, 0 left",
];

fn main() {
    let mut lesson = Lesson::open();
    let src = lesson.source.clone();
    for (name, first) in [
        ("withdraw", "fn withdraw(balance: u32, amount: u32) -> Result<u32, String> {"),
        ("show", "fn show(balance: u32, amount: u32) {"),
    ] {
        if !has_code(&src, &format!("fn {name}")) {
            fail(&format!("write the function {name} above main, starting with the line `{first}`"));
            return;
        }
    }
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &SAMPLE, "") {
        return;
    }
    lesson.keep_hint = "keep the first lines `fn withdraw(balance: u32, amount: u32) -> Result<u32, String>` and `fn show(balance: u32, amount: u32)`".to_string();
    if !lesson.test(&src, TESTS, "") {
        return;
    }
    let Some(variant) = swap_main(&src, OTHER_MAIN) else {
        fail("keep the line `fn main() {` as the starting file has it");
        return;
    };
    let Some(ran) = lesson.run(&variant) else { return };
    expect_lines(&ran, &OTHER, "when the check calls show with other values");
}
