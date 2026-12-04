+++
key = "reading-test-output"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = "How many tests passed?"
hint = "read the `test result` line at the end."

[[check.items.options]]
text = "4"
why = "Four tests ran, but one of them failed."

[[check.items.options]]
text = "3"
correct = true
why = "The last line says `3 passed; 1 failed`."

[[check.items.options]]
text = "1"

[[check.items.options]]
text = "0"
why = "`FAILED` in the last line means at least one test failed, not all of them."

[[check.items]]
label = "Item 2"
question = "Which test failed?"
hint = "look for `FAILED` after a test's name, or the `----` section."

[[check.items.options]]
text = "`light_parcel`"

[[check.items.options]]
text = "`exactly_half_a_kilo`"
correct = true
why = "Its line ends `FAILED`, and its own `----` section says why."

[[check.items.options]]
text = "`medium_parcel`"

[[check.items.options]]
text = "`heavy_parcel`"

[[check.items]]
label = "Item 3"
question = "What did `postage(500)` give?"
hint = "which of the two values in `assert_eq!` was the call?"

[[check.items.options]]
text = "800"
why = "800 is `right`, the value the test expected."

[[check.items.options]]
text = "500"

[[check.items.options]]
text = "1200"
correct = true
why = "`left` is the first value in `assert_eq!`, the call: `postage(500)` gave 1200, because `grams < 500` is false for exactly 500."

[[check.items.options]]
text = "2000"
+++
# Reading test output

## Concept

`cargo test` prints one line per test, `test tests::name ... ok`, or `FAILED` when it failed. The tests run at the same time, so the order of these lines can change from run to run.

Each failed test then gets a section headed `---- tests::name stdout ----`, holding its panic: `panicked at src/main.rs:20:9:`, the line and column of the `assert` that didn't hold, then why.

For `assert_eq!(a, b)`, it prints both values: **`left`** is the first one written, `a`, and **`right`** the second, `b`. Written as `assert_eq!(call, expected)`, `left` is what the code gave.

The last line counts them:

```
test result: FAILED. 2 passed; 1 failed; …
```

It says `ok` in place of `FAILED` when every test passed.

## Example

Three tests of a function `is_weekend`, which forgot Sunday. The test `sunday` holds `assert!(is_weekend("Sunday"));` on line 20. `cargo test` prints:

```
running 3 tests
test tests::monday ... ok
test tests::saturday ... ok
test tests::sunday ... FAILED

failures:

---- tests::sunday stdout ----

thread 'tests::sunday' panicked at src/main.rs:20:9:
assertion failed: is_weekend("Sunday")
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    tests::sunday

test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Two passed, and `sunday` failed. `assert!` has only one value, so there's no `left` or `right`.

## Try it

Predict the result. Here's a postage function and its tests:

```rust
fn postage(grams: u32) -> u32 {
    if grams < 500 {
        800
    } else if grams <= 2000 {
        1200
    } else {
        2000
    }
}

fn main() {
    println!("{}", postage(750));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_parcel() {
        assert_eq!(postage(200), 800);
    }

    #[test]
    fn exactly_half_a_kilo() {
        assert_eq!(postage(500), 800);
    }

    #[test]
    fn medium_parcel() {
        assert_eq!(postage(1500), 1200);
    }

    #[test]
    fn heavy_parcel() {
        assert_eq!(postage(3000), 2000);
    }
}
```

`cargo test` printed:

```
running 4 tests
test tests::exactly_half_a_kilo ... FAILED
test tests::heavy_parcel ... ok
test tests::medium_parcel ... ok
test tests::light_parcel ... ok

failures:

---- tests::exactly_half_a_kilo stdout ----

thread 'tests::exactly_half_a_kilo' panicked at src/main.rs:26:9:
assertion `left == right` failed
  left: 1200
 right: 800
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    tests::exactly_half_a_kilo

test result: FAILED. 3 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Pick an answer for each item, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions: 3 passed; `exactly_half_a_kilo` failed; `postage(500)` gave 1200 (`left`), the trap being 800 (`right`, the expected value). Both outputs were measured with cargo 1.90 (`cargo test --offline` in a scratch crate holding exactly the Try it's program, so the failing assert is on line 26 as shown). Only the lines from `running` on are shown: before them cargo prints a few lines about the build, with a path that differs on every computer. In the measured run the `test` lines came out in no fixed order (`exactly_half_a_kilo` first, `light_parcel` last), which the Concept's remark about order rests on.
