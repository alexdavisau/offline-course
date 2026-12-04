+++
key = "slices"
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
# Slices

## Concept

A **slice** is a reference to part of something. `&text[0..3]` is a `&str` holding bytes 0, 1 and 2 of `text`: as in a range, the end is left out. Leave out the start, `[..n]`, to begin at 0, or the end, `[n..]`, to run to the last byte.

Positions count **bytes**. A plain letter or digit is one byte, but `é` is two, and a slice cutting through a character stops the program, so this lesson uses plain letters and digits only.

An **array** is a fixed number of values of one type: `[61, 58, 57]`. A slice of `i32` values has the type `&[i32]`, and `&` of an array is a slice of all of it. `.len()` gives their length. `{:?}` in `println!` shows a whole array or slice, as `[58, 57]`.

A function can return a slice of what it's given, typed `&str` or `&[i32]`.

## Example

```rust
fn main() {
    let date = "2026-12-04";
    let year = &date[..4];
    let day = &date[8..];
    let month = &date[5..7];
    println!("{year} {month} {day}");
    let laps = [61, 58, 57, 60];
    let middle = &laps[1..3];
    println!("{:?} {:?}", laps, middle);
}
```

Output:

```
2026 12 04
[61, 58, 57, 60] [58, 57]
```

Press **Run** to see it for yourself.

## Try it

`src/main.rs` has a flight code, two letters for the airline then the flight's number, and five temperature readings. Above `main`, write three functions that return slices, starting with these lines:

```rust
fn airline(flight: &str) -> &str {
fn number(flight: &str) -> &str {
fn last_three(readings: &[i32]) -> &[i32] {
```

- `airline` gives the first two letters.
- `number` gives everything after them.
- `last_three` gives the last three readings, however many there are (at least three).

`main` already calls them, so **Run** shows:

```
QF 0418
[26, 24, 19]
```

The check also calls them with other codes and other readings. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

The last three readings start three places before the end, and `.len()` tells you where the end is.

## Check

The three functions must be written (else "write the function … above main"), and `src/main.rs` must print exactly the two lines. Hidden tests then call `airline` and `number` with `VA807`, `JQ1` and `NZ0102` (`VA`, `JQ`, `NZ`; `807`, `1`, `0102`), and `last_three` with `[5, 6, 7]`, `[1, 2, 3, 4, 5, 6, 7, 8]` and `[-3, 0, 12, 9]` (the whole of the first; `[6, 7, 8]`; `[0, 12, 9]`), so `&readings[2..]`, fitted to five readings, fails. Each function's tests run on their own, with its own keep-the-first-line message. Text is ASCII only, because slice positions are bytes. Measured with cargo 1.90: the Example's output, and `&word[..4]` on `café` stopping the program with "byte index 4 is not a char boundary; it is inside 'é' (bytes 3..5) of `café`".
