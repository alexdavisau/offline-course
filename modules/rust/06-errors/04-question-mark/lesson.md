+++
key = "question-mark"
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
# The ? operator

## Concept

A function that does several steps, each of which can fail, would need a `match` for every step. The **`?` operator** is short for that `match`. Written after a `Result`, inside a function that itself returns a `Result`:

- for `Ok(v)`, it gives `v`, and the function carries on;
- for `Err(e)`, it **returns** `Err(e)` from the function at once.

```rust
let hours: u32 = text.trim().parse()?;
```

`parse` gives `Err` of a `ParseIntError`, the type of its error. The function's own error type must be that same type, or `?` can't pass the error on. Name it with `use`:

```rust
use std::num::ParseIntError;
```

Then the function returns `Result<u32, ParseIntError>`. A caller can use `?` on that function too, so an error travels up, step by step, to the code that deals with it.

`?` works only inside a function returning `Result` (or `Option`), so not in `main`.

## Example

```rust
use std::num::ParseIntError;

fn seconds(minutes: &str) -> Result<u32, ParseIntError> {
    let m: u32 = minutes.trim().parse()?;
    Ok(m * 60)
}

fn main() {
    println!("{:?}", seconds("3"));
    println!("{:?}", seconds("three"));
    match seconds(" 10 ") {
        Ok(s) => println!("{s} s"),
        Err(e) => println!("{e}"),
    }
}
```

Output:

```
Ok(180)
Err(ParseIntError { kind: InvalidDigit })
600 s
```

Press **Run** to see it for yourself. With `Result<u32, String>` as the return type, it doesn't compile, because the error types don't match:

```
error[E0277]: `?` couldn't convert the error to `String`
 --> src/main.rs:4:40
  |
3 | fn seconds(minutes: &str) -> Result<u32, String> {
  |                              ------------------- expected `String` because of this
4 |     let m: u32 = minutes.trim().parse()?;
  |                                 -------^ the trait `From<ParseIntError>` is not implemented for `String`
```

## Try it

`area` gets a size such as `3x4` and splits it at the `x`. Finish it: parse the width and the height, each after `.trim()`, with `?`, and give back `Ok` of width times height.

Then, below `area`, write a function starting with this line:

```rust
fn total_area(first: &str, second: &str) -> Result<u32, ParseIntError> {
```

It gives the sum of the two sizes' areas, using `?` on each call to `area`, so the first bad size gives its error. `show` and `main` are written, so **Run** shows:

```
3x4 and 2x5: 22
10 x 2 and 1x1: 21
3x and 2x2: cannot parse integer from empty string
4x4 and big: invalid digit found in string
```

The check also calls both functions with other sizes. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

Each `?` goes straight after its `.parse()`, before the `;`. `total_area`'s last line can be `Ok(…)` of a sum with `?` after each call.

## Check

`total_area` must be written (else "write the function total_area …"), the code must use `?` (else "use the ? operator …"), and `total_area` must hold at least two `?`, one per call (else "in total_area, put ? after each call to area …"; spaces before a `?` are fine). `src/main.rs` must print exactly the four lines. Hidden tests compare each `Result`, with an error turned into its text: `area` of `3x4`, ` 7 x 6 `, `0x9` and `12x1` gives `Ok(12)`, `Ok(42)`, `Ok(0)` and `Ok(12)`; of `x5` and `5` the empty-string error; of `2x-1` and `wide x 2` the invalid-digit error. `total_area` of (`2x3`, `4x5`) and (`1x1`, `1x1`) gives `Ok(26)` and `Ok(2)`; of (`2x3`, `oops`) and (`bad`, `2x2`) the invalid-digit error; of (`2x`, `bad`) the empty-string error, the first one met. Another first line gets the keep message naming both. Measured with cargo 1.90: the Example's output, its E0277 message with `Result<u32, String>` (shortened here: the note and help lines after it are left out), and the solution's four lines. `?` in `main` is E0277 too, "the `?` operator can only be used in a function that returns `Result` or `Option`".
