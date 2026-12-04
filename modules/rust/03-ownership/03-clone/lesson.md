+++
key = "clone"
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
# Copying with clone

## Concept

`.clone()` makes a **deep copy** of a `String`: new room on the heap, with the same text copied into it. The copy has its own owner, so both variables stay usable:

```rust
let city = String::from("Perth");
let other = city.clone();
```

`city` and `other` each own their own `Perth`, and each is dropped when its own owner goes out of scope.

Cloning costs time and memory, more the longer the text, so use it when you really need two owners. When a value has moved, the compiler often suggests `.clone()` in a `help:` line; the next lesson shows a cheaper fix for many cases.

## Example

```rust
fn main() {
    let first = String::from("pancakes");
    let second = first.clone();
    println!("{first} and {second}");
}
```

Output:

```
pancakes and pancakes
```

Press **Run** to see it for yourself.

## Try it

`src/main.rs` makes `original`, then `backup` from it, and prints both. It doesn't compile: making `backup` moves the value out of `original`. Fix it with `.clone()`, so each has its own copy and **Run** shows:

```
original: Draft 1: the plan
backup: Draft 1: the plan
```

Keep the line that makes `original`: the check also tries it with other text. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

The value moves on the line that makes `backup`. That's where the copy is needed.

## Check

`src/main.rs` must print exactly the two lines. `backup` must be made from `original.clone()` (spaces, `mut` and `: String` allowed; `(&original).clone()` and `String::clone(&original)` count too), so printing `original` before the move, making `backup` with its own `String::from`, or moving it and cloning only while printing, fails. The check also runs a copy with `original = String::from("Shopping list")`, which must print `original: Shopping list` and `backup: Shopping list`, so typed-in text fails. The starter's error (E0382 at line 5, with a `help:` line suggesting `original.clone()`) was measured with cargo 1.90, and so was the Example's output.
