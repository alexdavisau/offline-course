+++
key = "sum-count-fold"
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
# Totals with sum, count and fold

## Concept

These methods consume an iterator and give one value:

- `.sum()` adds the items up. Name the total's type, as in `.sum::<u32>()` or a `let` with a type, or it's error E0283, "type annotations needed".
- `.count()` gives how many items there are, as a `usize`.
- `.max()` and `.min()` give the biggest and smallest item as an `Option`, `None` when there are none. Over `.iter()` it's an `Option<&u32>`, holding a reference.
- `.fold(start, closure)` carries a value, the **accumulator**, through the items. It begins as `start`; the closure gets it and an item, and gives the next one. `.fold(0, |acc, x| acc + x)` is a sum.

To change the accumulator inside the closure, take it as `mut`, and give it back on the last line:

```rust
.fold(String::new(), |mut acc, w| {
    acc.push_str(w);
    acc
})
```

## Example

```rust
fn main() {
    let laps = vec![62, 58, 65, 60];
    let all: u32 = laps.iter().sum();
    let fast = laps.iter().filter(|t| **t < 61).count();
    println!("{all} seconds, {fast} fast laps");
    println!("{:?} {:?}", laps.iter().min(), laps.iter().max());
    let none: Vec<u32> = Vec::new();
    println!("{:?}", none.iter().max());
    let marks = laps.iter().fold(String::new(), |mut acc, t| {
        acc.push_str(&format!("[{t}]"));
        acc
    });
    println!("{marks}");
}
```

Output:

```
245 seconds, 2 fast laps
Some(58) Some(65)
None
[62][58][65][60]
```

Press **Run** to see it for yourself.

## Try it

Prices are in cents. Above `main`, write four functions, starting with these lines:

```rust
fn total(prices: &[u32]) -> u32 {
fn count_over(prices: &[u32], limit: u32) -> usize {
fn dearest(prices: &[u32]) -> u32 {
fn price_list(prices: &[u32]) -> String {
```

- `total` adds the prices up, with `sum`.
- `count_over` gives how many prices are over `limit` (more than it), with `count`.
- `dearest` gives the highest price, with `max`, or 0 when there are no prices.
- `price_list` gives the prices with ` + ` between them, such as `450 + 99`, with `fold`; no prices gives the empty text.

No loops. `main` already calls them, so **Run** shows:

```
1749
2
1200
0
450 + 1200 + 99
```

The check also calls them with other prices. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

In `price_list`, put ` + ` in front of each price except the first: the accumulator is still empty when the first price arrives.

## Check

All four functions must be written (else "write the function …"); each body must have no `for`, `while` or `loop`, and must use its method: `.sum` in `total`, `.count()` in `count_over`, `.max()` in `dearest` and `.fold(` in `price_list` (else "write … with …"). `src/main.rs` must print exactly the five lines. Hidden tests with other prices: `total` of `[]`, `[5]` and `[100, 250, 1]`; `count_over` with a price equal to `limit` (not counted), `limit` 0, and no prices; `dearest` of `[]`, `[7]`, `[3, 9, 9, 2]`; `price_list` of `[]`, `[5]` and `[10, 0, 2500]`. Another first line gets the keep message. Measured with cargo 1.90: the Example's output; `let total = laps.iter().sum();` is E0283 "type annotations needed"; `let best: u32 = laps.iter().max();` is E0308, "expected `u32`, found `Option<&u32>`".
