+++
key = "closures"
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
# Closures

## Concept

A **closure** is a function with no name, written where it's needed. `|x| x * 2` takes `x` and gives `x * 2`: the parameters go between bars, the body after them. Rust works out the types from how it's used, or you write them, as in `|w: u32, h: u32| w * h`. A body of several lines goes in braces, and its last line is its value, as in a block.

Keep one in a variable and call it like a function:

```rust
let half = |n| n / 2;
let limit = 40;
let too_big = |n| n > limit;
```

`half(9)` is 4. The second closure uses `limit`, a variable from around it: it **captures** it.

`.sort_by_key(closure)` sorts a `Vec` by the **key** the closure gives for each item, smallest first. The closure gets a reference to each item. Items with equal keys keep their order.

## Example

```rust
fn main() {
    let double = |x| x * 2;
    println!("{}", double(21));
    let step = 5;
    let add_step = |x| x + step;
    println!("{}", add_step(10));
    let mut words = vec![("kiwi", 9), ("banana", 2), ("fig", 5)];
    words.sort_by_key(|w| w.0.len());
    println!("{:?}", words);
}
```

Output:

```
42
15
[("fig", 5), ("kiwi", 9), ("banana", 2)]
```

`|w| w.0.len()` gives the length of each tuple's word, so the tuples are sorted by it, shortest word first. Press **Run** to see it for yourself.

## Try it

`main` has four runners and their times, in seconds. Above `main`, write two functions, starting with these lines:

```rust
fn by_time(runners: &mut Vec<(String, u32)>) {
fn by_closeness(runners: &mut Vec<(String, u32)>, target: u32) {
```

- `by_time` sorts the runners by their time, fastest (smallest) first.
- `by_closeness` sorts them by how far each time is from `target`, either side, closest first.

Use `sort_by_key` in both. `main` already calls them, so **Run** shows:

```
[("Ben", 298), ("Cy", 305), ("Ana", 312), ("Dee", 330)]
[("Ana", 312), ("Dee", 330), ("Cy", 305), ("Ben", 298)]
```

The check also calls them with other runners. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

A `u32` can't go below zero, so taking a bigger number from a smaller one stops the program. In `by_closeness`, the key is a block with an `if`: take the smaller of the two numbers from the bigger.

## Check

Both functions must be written (else "write the function …"), each must call `sort_by_key` inside its own body (else "use sort_by_key in …"), and `src/main.rs` must print exactly the two lines. Hidden tests: `by_time` on other runners, on two runners with the same time (they keep their order), on one runner and on none; `by_closeness` with targets above, below and between the times, with two runners the same distance either side (they keep their order), and a target of 0. A key written `r.1 - target` stops with "attempt to subtract with overflow" when a time is below the target, which the check reports as a panic. Another first line gets the keep message naming both. Measured with cargo 1.90: the Example's output and the solution's two lines.
