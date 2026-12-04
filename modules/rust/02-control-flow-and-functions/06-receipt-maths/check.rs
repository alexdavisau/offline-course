// Checks the receipt-maths project, one goal per run (the goal's name is the
// check's first argument): each of the three functions by hidden tests, the
// receipt for the starting bill, and other bills by set_let copies.
use checkkit::*;

const LINE_COST: &str = r#"
    #[test]
    fn line_cost_works() {
        let cases: [(u32, u32, u32); 4] = [(1850, 2, 3700), (425, 4, 1700), (999, 1, 999), (0, 5, 0)];
        for (price, qty, want) in cases {
            let got: u32 = line_cost(price, qty);
            if !check_eq(got, want, &format!("line_cost({price}, {qty})")) {
                return;
            }
        }
    }
"#;

const DISCOUNT: &str = r#"
    #[test]
    fn discount_works() {
        let cases: [(u32, u32); 5] = [(4999, 0), (5000, 500), (6050, 605), (5009, 500), (0, 0)];
        for (total, want) in cases {
            let got: u32 = discount(total);
            if total == 4999 && got != 0 {
                fail(&format!("discount(4999) gives {got}, but 4999 cents is under 5000: no discount"));
                return;
            }
            if total == 5000 && got == 0 {
                fail("discount(5000) gives 0, but 5000 cents or more gets 10% off: \"or more\" includes 5000");
                return;
            }
            if !check_eq(got, want, &format!("discount({total})")) {
                return;
            }
        }
    }
"#;

const SPLIT: &str = r#"
    #[test]
    fn split_works() {
        let cases: [(u32, u32, (u32, u32)); 5] =
            [(5445, 4, (13, 245)), (4500, 4, (11, 100)), (399, 4, (0, 399)), (1000, 3, (3, 100)), (100, 1, (1, 0))];
        for (to_pay, friends, want) in cases {
            let got: (u32, u32) = split(to_pay, friends);
            if !check_eq(got, want, &format!("split({to_pay}, {friends})")) {
                return;
            }
        }
    }
"#;

/// The receipt the bill should print: (qty_1, qty_2, qty_3, friends).
fn receipt(qty: [u32; 3], friends: u32) -> Vec<String> {
    let names = ["Pizza", "Garlic bread", "Lemonade"];
    let prices = [1850, 650, 425];
    let mut out = Vec::new();
    let mut total = 0;
    for i in 0..3 {
        let cost = prices[i] * qty[i];
        total += cost;
        out.push(format!("{} x {}: {cost} cents", qty[i], names[i]));
    }
    out.push(format!("Total: ${} and {} cents", total / 100, total % 100));
    let off = if total >= 5000 { total / 10 } else { 0 };
    if off == 0 {
        out.push("Discount: none".to_string());
    } else {
        out.push(format!("Discount: {off} cents"));
    }
    let to_pay = total - off;
    out.push(format!("To pay: ${} and {} cents", to_pay / 100, to_pay % 100));
    out.push(format!("Each of {friends} friends pays ${}", to_pay / (friends * 100)));
    out.push(format!("Left over: {} cents", to_pay % (friends * 100)));
    out
}

fn expect_receipt(ran: &Ran, qty: [u32; 3], friends: u32, what: &str) -> bool {
    let want = receipt(qty, friends);
    let want: Vec<&str> = want.iter().map(String::as_str).collect();
    expect_lines(ran, &want, what)
}

/// Runs one function's hidden tests, after checking the function is there.
fn test_function(lesson: &mut Lesson, name: &str, first_line: &str, tests: &str) {
    if !has_code(&lesson.source, &format!("fn {name}")) {
        fail(&format!(
            "write the function {name} above main, starting with the line `{first_line}`"
        ));
        return;
    }
    lesson.keep_hint = format!("keep the first line `{first_line}` as the lesson gives it");
    lesson.test(&lesson.source, tests, "");
}

fn main() {
    let mut lesson = Lesson::open();
    let src = lesson.source.clone();
    match goal().as_str() {
        "line_cost" => test_function(
            &mut lesson,
            "line_cost",
            "fn line_cost(price: u32, qty: u32) -> u32 {",
            LINE_COST,
        ),
        "discount" => test_function(
            &mut lesson,
            "discount",
            "fn discount(total: u32) -> u32 {",
            DISCOUNT,
        ),
        "split" => test_function(
            &mut lesson,
            "split",
            "fn split(to_pay: u32, friends: u32) -> (u32, u32) {",
            SPLIT,
        ),
        "receipt" => {
            let Some(ran) = lesson.run_main() else { return };
            expect_receipt(&ran, [2, 1, 4], 4, "");
        }
        "bills" => {
            let bills: [(&[(&str, &str)], [u32; 3], u32, &str); 3] = [
                (&[("qty_1", "1"), ("qty_3", "1")], [1, 1, 1], 4, "with qty_1 = 1 and qty_3 = 1"),
                (&[("qty_2", "2"), ("qty_3", "0")], [2, 2, 0], 4, "with qty_2 = 2 and qty_3 = 0"),
                (&[("qty_1", "4"), ("friends", "3")], [4, 1, 4], 3, "with qty_1 = 4 and friends = 3"),
            ];
            for (changes, qty, friends, what) in bills {
                let mut variant = src.clone();
                for (name, value) in changes {
                    match set_let(&variant, name, value) {
                        Some(v) => variant = v,
                        None => {
                            fail(&format!(
                                "keep the line that makes {name} with let at the top of main"
                            ));
                            return;
                        }
                    }
                }
                let Some(ran) = lesson.run(&variant) else { return };
                if !expect_receipt(&ran, qty, friends, what) {
                    // A line still showing the starting bill's value was typed in.
                    let start = receipt([2, 1, 4], 4);
                    let want = receipt(qty, friends);
                    let got = ran.lines();
                    let typed = (0..start.len())
                        .any(|i| start[i] != want[i] && got.get(i) == Some(&start[i]));
                    if typed {
                        fail("work every line out from the items and friends, don't type it in");
                    }
                    return;
                }
            }
        }
        other => fail(&format!("the check doesn't know the goal `{other}`")),
    }
}
