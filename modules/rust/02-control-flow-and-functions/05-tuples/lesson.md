+++
key = "tuples"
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
# Tuples: two values in one

## Concept

A **tuple** groups a fixed number of values, which may have different types. Its type lists theirs, in brackets:

```rust
let pair: (i32, f64) = (3, 0.5);
```

`pair.0` is 3 and `pair.1` is 0.5: a dot, then the position, counting from 0. `let (count, share) = pair;` **unpacks** it, making two variables at once. `{}` can't show a whole tuple, only its parts.

A function gives back two values by returning a tuple:

```rust
fn sum_and_diff(a: i32, b: i32) -> (i32, i32) {
    (a + b, a - b)
}
```

`%` gives the **remainder** of a whole-number division, what's left over: `17 / 5` is 3, and `17 % 5` is 2.

## Example

```rust
fn sum_and_diff(a: i32, b: i32) -> (i32, i32) {
    (a + b, a - b)
}

fn main() {
    let (sum, diff) = sum_and_diff(10, 4);
    println!("{sum} and {diff}");
    let both = sum_and_diff(7, 9);
    println!("{} and {}", both.0, both.1);
    println!("{} r {}", 17 / 5, 17 % 5);
}
```

Output:

```
14 and 6
16 and -2
3 r 2
```

Press **Run** to see it for yourself.

## Try it

A film's length is stored in minutes. Above `main`, write a function that turns minutes into whole hours and the minutes left over, starting with this line:

```rust
fn hours_and_minutes(minutes: u32) -> (u32, u32) {
```

Give the hours first. Then, in `main`, call it with `film`, unpack the result, and print it, so that **Run** shows:

```
135 minutes is 2 h 15 min
```

The check also calls your function with other numbers of minutes, and runs a copy with another `film`. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

An hour is 60 minutes. Whole hours come from `/`, and the minutes left over from `%`.

## Check

`src/main.rs` must print exactly `135 minutes is 2 h 15 min`. The check also runs a copy with `film = 59`, which must print `59 minutes is 0 h 59 min`. Hidden tests call `hours_and_minutes` with 0, 59, 60, 61 and 1440 (`u32` values), which must give `(0, 0)`, `(0, 59)`, `(1, 0)`, `(1, 1)` and `(24, 0)`. The order swapped gets a message about hours first. A first line with other types (`i32`) gets the message asking to keep the first line as the lesson gives it.
