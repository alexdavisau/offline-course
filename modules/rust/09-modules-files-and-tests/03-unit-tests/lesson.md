+++
key = "unit-tests"
work_area = "editor"
editable = ["src/main.rs", "Cargo.toml"]
needs_setup = "get-set-up"

[check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR"]
timeout_secs = 60

[run]
cmd = ["cargo", "test", "--offline", "--config", 'build.target-dir="../.rust-target"', "--config", "profile.dev.debug=0"]
timeout_secs = 30
+++
# Writing tests

## Concept

A **test** is a function that checks other code. Mark each one `#[test]`, and put them in a module of their own:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doubles_three() {
        assert_eq!(double(3), 6);
    }
}
```

`#[cfg(test)]` builds the module only when testing, and `use super::*;` brings in every name from the file around it (`*` means all of them).

`assert_eq!(a, b)` stops the test with a panic when `a` and `b` differ, and `assert!(x)` when `x` is `false`. `assert!(matches!(v, Some(_)))` checks that `v` fits a pattern. A test **passes** when it ends without a panic.

`cargo test` builds the tests and runs each one; it doesn't run `main`. In this lesson, **Run** runs `cargo test`.

## Example

```rust
// A 10% tip, in whole cents, rounded down.
fn tip(cents: u32) -> u32 {
    cents / 10
}

fn main() {
    println!("tip on 4550 cents: {}", tip(4550));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tip_on_a_round_bill() {
        assert_eq!(tip(5000), 500);
    }

    #[test]
    fn tip_is_rounded_down() {
        assert_eq!(tip(1999), 199);
    }
}
```

`cargo test` prints, after a few lines about the build:

```
running 2 tests
test tests::tip_is_rounded_down ... ok
test tests::tip_on_a_round_bill ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

In the Try it below, press **Run** to run your own tests the same way.

## Try it

`src/main.rs` has a function `fee`: what a car park charges, in cents, for a stay of some minutes. The first hour is free; after it, every hour or part of an hour costs 300 cents.

Below `main`, write a `tests` module with at least three tests of `fee`, one for each of these:

- a stay of an hour or less;
- a stay that ends on a whole hour;
- a stay that ends part-way through an hour.

Work out each fee by hand first. Press **Run** to run your tests: each should say `ok`. Leave `fee` as it is.

The check runs your tests, then runs them again on broken versions of `fee`: your tests must notice each one by failing. Press **Check** when they pass. Press **Reset** to go back to the starting files.

## Hint

A stay of 90 minutes is one hour after the free one, but part of it: count that as a whole hour.

## Check

At least three `#[test]` in the code (else "write at least three tests …"). Hidden tests, filtered to `trainer_check` so the learner's own don't run with them, check `fee` still gives 0 for 0 and 60 minutes, 300 for 61 and 120, 600 for 180 and 900 for 181 (else "keep the fee function as the starting file has it …"). Then `cargo test` runs the learner's tests: at least three must run, and each must pass (a failing one is named, with its panic line and `left`/`right` values). Then `fn fee(` is swapped, on its own line, for a broken fee that calls the learner's (renamed `trainer_real_fee`), and the tests must fail on each: a fee of 300 for the first hour (caught by a free-stay test), one that rounds a part hour down (caught by a part-hour test), and 250 cents an hour (caught by any paid stay checked with `assert_eq!`). So `assert!(true)`, or tests that call `fee` but check nothing, fail. **Run** is `cargo test` here (without `-q`, which would print a dot per test in place of its name). Measured with cargo 1.90: the Example's output; with `-q` it prints `...` in place of the three names; the solution's three tests pass.
