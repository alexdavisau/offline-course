+++
key = "map-filter-collect"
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
# map, filter and collect

## Concept

An **iterator** hands out the items of a collection one at a time. `.iter()` on a `Vec` or a slice gives one whose items are references: `&u32` for a `Vec<u32>`.

An **adaptor** makes a new iterator from one:

- `.map(closure)` gives the closure's result for each item. `n * 2` works on a `&u32`, giving a `u32`.
- `.filter(closure)` keeps the items for which the closure gives `true`.

`.collect()` gathers the items into a collection. Name it in the variable's type, `let v: Vec<_> = …;`, or in a function's return type: the `_` lets Rust work out the element type. With no type at all, it's error E0283, "type annotations needed".

`filter` lends its closure each item, and the items are references already, so the closure gets a `&&u32`. Comparing that with a number is error E0308: "expected `&&u32`, found integer". Write `**n`, the number itself.

## Example

```rust
fn main() {
    let ages = vec![3, 8, 12, 5];
    let older: Vec<u32> = ages.iter().filter(|a| **a > 6).map(|a| a + 1).collect();
    println!("{:?}", older);
    let names = vec!["Mo", "Priya", "Al"];
    let shouts: Vec<_> = names.iter().map(|n| n.to_uppercase()).collect();
    println!("{:?}", shouts);
}
```

Output:

```
[9, 13]
["MO", "PRIYA", "AL"]
```

The items keep their order. Press **Run** to see it for yourself.

## Try it

Above `main`, write two functions, starting with these lines:

```rust
fn doubled_evens(numbers: &[u32]) -> Vec<u32> {
fn long_words(words: &[&str], min: usize) -> Vec<String> {
```

- `doubled_evens` gives the even numbers, each doubled, in their order.
- `long_words` gives the words that are at least `min` bytes long (`.len()`), each as a `String`, in their order.

Write each with `.iter()`, `filter`, `map` and `collect`: no loop. `main` already calls them, so **Run** shows:

```
[4, 8, 20]
["kettle", "teapot"]
```

The check also calls them with other values. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

Filter first, then map: once every number is doubled, they're all even.

## Check

Both functions must be written (else "write the function …"), and each body must use `.filter(`, `.map(` and `.collect` and have no `for`, `while` or `loop` (else "write … with …"). `src/main.rs` must print exactly the two lines. Hidden tests: `doubled_evens` of `[2, 4, 6]`, `[1, 3, 5]` (empty), `[]`, `[0, 7, 8, 13, 100]` and `[9, 6]` (order kept); `long_words` of other words with `min` 0, 3 and 10, a word exactly `min` long kept, and no words. Another first line gets the keep message. Measured with cargo 1.90: the Example's output; `.filter(|n| n > 6)` over `.iter()` of a `&[u32]` is E0308 "expected `&&u32`, found integer", and `.filter(|n| n % 2 == 0)` is E0369 "cannot calculate the remainder of `&&u32` divided by `{integer}`" (a should-fail entry); `let a = numbers.iter().map(|n| n * 2).collect();` is E0283 "type annotations needed"; mapping before filtering gives every doubled number.
