+++
key = "sorting-with-closures"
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
# Sorting with closures

## Concept

`.sort_by(|a, b| …)` sorts a `Vec` with a closure that compares two items, `a` and `b`, and says which goes first. It gives an **`Ordering`**, an enum of three variants: `Less` (`a` first), `Equal`, or `Greater` (`b` first). Giving a `bool` instead is error E0308, "expected `Ordering`, found `bool`".

`.cmp()` compares two values and gives their `Ordering`: `3.cmp(&5)` is `Less`. `a.cmp(b)` sorts smallest first. `b.cmp(a)` swaps the two, so the order is reversed: biggest first.

`.then(other)` breaks ties: when the first `Ordering` is `Equal`, it gives `other` instead.

```rust
dates.sort_by(|a, b| a.year.cmp(&b.year).then(a.day.cmp(&b.day)));
```

sorts structs by `year`, then dates in the same year by `day`. `.then_with(|| …)` does the same with a closure that runs only on a tie: `||` is a closure with no parameters. To write the type's name in your code, add `use std::cmp::Ordering;`.

## Example

```rust
fn main() {
    println!("{:?} {:?}", 3.cmp(&5), 5.cmp(&5));
    let mut heights = vec![160, 182, 171];
    heights.sort_by(|a, b| b.cmp(a));
    println!("{:?}", heights);
    let mut words = vec!["pear", "fig", "plum", "kiwi", "apple"];
    words.sort_by(|a, b| a.len().cmp(&b.len()).then(a.cmp(b)));
    println!("{:?}", words);
}
```

Output:

```
Less Equal
[182, 171, 160]
["fig", "kiwi", "pear", "plum", "apple"]
```

The words are sorted by length, shortest first, and the three of length 4 alphabetically. Press **Run** to see it for yourself.

## Try it

Above `main`, write a function starting with this line:

```rust
fn rank(scores: &mut Vec<(String, u32)>) {
```

It sorts the players with `sort_by`: the highest score first, and players with the same score by name, A to Z. `main` already calls it and prints each player, so **Run** shows:

```
Ali 90
Bea 85
Raj 72
Tia 72
```

The check also calls it with other players. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

Two orders in one closure: the scores reversed (`b` before `a`), then the names the usual way round (`a` before `b`).

## Check

`rank` must be written (else "write the function …") and its body must use `.sort_by(` (else "use sort_by in rank"). `src/main.rs` must print exactly the four lines; `Tia` comes before `Raj` in `main`'s list, so a sort by score alone, which keeps ties in their order, prints `Tia` first and fails. Hidden tests: three players on one score in reverse name order, scores of 0, a single player, no players, and every score different. Another first line gets the keep message. Measured with cargo 1.90: the Example's output, and a closure giving `b.1 > a.1` is E0308 "expected `Ordering`, found `bool`".
