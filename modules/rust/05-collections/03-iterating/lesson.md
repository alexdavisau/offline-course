+++
key = "iterating"
work_area = "editor"
editable = ["src/main.rs", "Cargo.toml"]
needs_setup = "get-set-up"

[check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR"]
timeout_secs = 60

[run]
cmd = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--config", "profile.dev.debug=0"]
timeout_secs = 30
+++
# Looping over a vector

## Concept

`for x in &v` runs once for each value of `v`, in order. The `&` borrows the vector, so `x` is a reference, a `&i32` for a `Vec<i32>`, and `v` stays usable. `for x in v` **moves** the vector into the loop: using `v` afterwards is E0382, "borrow of moved value".

`*x` is the value a reference points at: `*` **dereferences** it. Arithmetic accepts a reference, but a comparison doesn't: `x > 60` is E0308, so write `*x > 60`.

`n += x` is short for `n = n + x`, and `-=` takes away the same way.

`&&` (and: both true), `||` (or: at least one true) and `!` (not: the opposite) combine conditions, as in `*x > 0 && !(*x == 7)`.

A `&Vec<u32>` passes where a `&[u32]` is wanted. Inside a function taking `nums: &[u32]`, `nums` is already a reference, so write `for x in nums`.

## Example

```rust
fn main() {
    let laps = vec![62, 58, 71];
    let mut quick = 0;
    let mut left = 200;
    for t in &laps {
        if *t < 70 && !(*t == 58) {
            quick += 1;
        }
        left -= t;
    }
    println!("quick: {quick}, left: {left}, laps: {}", laps.len());
}
```

Output:

```
quick: 1, left: 9, laps: 3
```

Press **Run** to see it for yourself.

## Try it

A watch records the steps walked each day. Above `main`, write two functions, starting with these lines:

```rust
fn total(values: &[u32]) -> u32 {
fn count_between(values: &[u32], low: u32, high: u32) -> u32 {
```

- `total` adds up every value; no values give 0.
- `count_between` counts the values from `low` to `high`, both included.

`main` already calls them, so **Run** shows:

```
total 48249
3 days from 8000 to 12000
```

The check also calls them with other values, including ones equal to `low` and `high`. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

A value is in the range when it's at least `low` **and** at most `high`: two comparisons joined by `&&`, each with `*` on the value.

## Check

Both functions must be written (else "write the function …"), and `src/main.rs` must print exactly the two lines. Hidden tests then call `total` with `[]`, `[5]` and `[1, 2, 3, 4]` (0, 5 and 10), and `count_between` with `[5, 10, 15, 20]` from 10 to 15 (2: both ends count), from 0 to 100 (4), from 16 to 19 (0), from 20 to 10 (0) and with `[]` (0). `||` in place of `&&` counts everything; `<` in place of `<=` misses the ends. Another first line gets the keep message naming both. Right variants tried: `for x in values` with `*x`, `total = total + x`, and a `while` loop with `values[i]` and `i: usize`. Measured with cargo 1.90: the Example's output; `for t in laps` then `laps.len()` is E0382 "borrow of moved value: `laps`"; `t > 60` with `t` a `&i32` is E0308 "mismatched types … expected `&_`, found integer"; `total(&v)` with `v` a `Vec<u32>` and `total` taking `&[u32]` compiles; `sum += v` with `v` a `&u32` compiles.
