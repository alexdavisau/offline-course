+++
key = "option"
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
# Option: a value or none

## Concept

Some questions have no answer, such as half of an odd number, in whole numbers. Rust has no **null**, the empty value other languages allow: a function that may have no answer returns an **`Option`**.

`Option<u32>` is an enum with two variants: `Some(n)`, holding a `u32`, or `None`, holding nothing. Rust knows it so well that `Some` and `None` need no `Option::` in front. `Option<Order>` holds an `Order` the same way.

```rust
fn half(n: u32) -> Option<u32> {
    if n % 2 == 0 { Some(n / 2) } else { None }
}
```

To use what's inside, `match` both variants: `Some(h) => …` names it `h`, and `None => …` deals with nothing.

`.split_once('=')` on a `&str` cuts it at the first `=`: `"size=9".split_once('=')` is `Some(("size", "9"))`, a tuple of two `&str`. Text with no `=` gives `None`. The separator may be text too, as in `.split_once(", ")`.

## Example

```rust
fn after_equals(setting: &str) -> Option<&str> {
    match setting.split_once('=') {
        Some((_, value)) => Some(value),
        None => None,
    }
}

fn main() {
    println!("{:?}", after_equals("volume=11"));
    println!("{:?}", after_equals("mute"));
    match after_equals("theme=dark") {
        Some(value) => println!("set to {value}"),
        None => println!("no value"),
    }
}
```

Output:

```
Some("11")
None
set to dark
```

`_` in a pattern ignores the part it stands for. Press **Run** to see it for yourself.

## Try it

`src/main.rs` has the enum `Level`. Above `main`, write two functions, starting with these lines:

```rust
fn parse_level(word: &str) -> Option<Level> {
fn level_of(line: &str) -> Option<Level> {
```

- `parse_level` turns `INFO`, `WARN` or `ERROR`, in capitals, into that `Level`, and any other word into `None`.
- `level_of` takes a line of a log, such as `ERROR disk full`, and gives the level of its first word, the text before the first space. A line with no space, or a first word that isn't a level, gives `None`. Use `parse_level`.

`main` already calls them, so **Run** shows:

```
Some(Warn)
None
Some(Error)
None
```

The check also calls them with other words and lines. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

`parse_level` matches `word` against quoted text, so it needs a last arm `_ => None`. In `level_of`, the `Some` arm can give back `parse_level`'s own answer.

## Check

Both functions must be written (else "write the function …"), and `src/main.rs` must print exactly the four lines. Hidden tests, comparing with `matches!` (Rust's true-or-false test of whether a value fits a pattern): `parse_level` of `INFO`, `WARN` and `ERROR` gives `Some` of that variant; of `Info`, `DEBUG`, the empty text and `WARN ` (a space after) gives `None`. `level_of` of `INFO cron started`, `WARN  two spaces` and `ERROR x` gives `Some(Info)`, `Some(Warn)` and `Some(Error)`; of `warn disk`, `nothing`, the empty text and `ERROR` (no space) gives `None`. Another first line, or a changed `enum Level`, gets the keep message naming both first lines. Measured with cargo 1.90: the Example's output, and a text `match` with no `_` arm is E0004 "non-exhaustive patterns: `&_` not covered".
