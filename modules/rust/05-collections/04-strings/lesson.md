+++
key = "strings"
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
# Building strings

## Concept

**`format!`** works as `println!` does, but gives the text back as a `String` instead of printing it: `let label = format!("{} kg", mass);`.

A placeholder can set a **width**, the least number of characters it fills, padding with spaces. `{:<8}` lines the value up at the start of 8 columns, and `{:>4}` at the end of 4. A name can go first: `{city:<8}`. A value wider than its width is shown whole, never cut.

Some methods of a `&str` or a `String`:

| Method | Gives |
| --- | --- |
| `.trim()` | the text without spaces at either end, a `&str` |
| `.is_empty()` | `true` when it holds no characters |
| `.to_uppercase()` | a new `String` in capitals |
| `.starts_with("ab")` | `true` when it begins with `ab` |
| `.contains("ab")` | `true` when `ab` is anywhere in it |

## Example

```rust
fn main() {
    let city = "  Hobart ";
    let temp = 17;
    let name = city.trim().to_uppercase();
    let line = format!("{:<8}{:>4}|", name, temp);
    println!("{line}");
    println!("{name:<4}|{temp:>1}|");
    println!("{} {}", name.starts_with("HOB"), name.contains("x"));
}
```

Output:

```
HOBART    17|
HOBART|17|
true false
```

`HOBART` is wider than 4, and `17` than 1, so the second line shows both whole. Press **Run** to see it for yourself.

## Try it

A game prints a scoreboard. Above `main`, write a function that gives one row of it, starting with this line:

```rust
fn score_row(player: &str, points: u32) -> String {
```

The row is the player's name, without spaces at its ends and in capitals, at the start of 10 columns, then the points at the end of 5. A name that is blank, empty once trimmed, shows as `?`. `main` prints three rows between bars, so **Run** shows:

```
|KIM         340|
|NGAIO      1205|
|?             0|
```

The check also calls `score_row` with other names and points, including a name longer than 10 characters. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

Trim the name before you check whether it's empty: `"   "` holds three characters, but nothing once trimmed.

## Check

`fn score_row` must be written (else "write the function …"), and `src/main.rs` must print exactly the three lines. Hidden tests then call it with `("Mai Ly", 7)`, `(" bartholomew ", 999)`, `("Al", 123456)`, `("", 5)`, `("   ", 9)` (blank once trimmed) and `("Zoe", 0)`, which must give `MAI LY        7`, `BARTHOLOMEW  999` (a name wider than 10 shown whole), `AL        123456`, `?             5`, `?             9` and `ZOE           0`. Not trimming leaves `KIM` with its spaces; `{:>10}{:<5}` puts the name at the end of its columns. Another first line gets the keep message naming `fn score_row(player: &str, points: u32) -> String`. Right variants tried: `format!("{name:<10}{points:>5}")`, and an `if … else` giving the name. Measured with cargo 1.90: the Example's output, and that `{:<4}` with `Melbourne` shows `Melbourne` whole.
