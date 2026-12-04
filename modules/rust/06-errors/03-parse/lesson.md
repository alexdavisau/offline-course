+++
key = "parse"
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
# Turning text into numbers

## Concept

Typed text is a `&str`, even when it looks like a number. `.parse` turns it into one:

```rust
match text.parse::<u32>() {
    Ok(n) => println!("double: {}", n * 2),
    Err(e) => println!("not a number: {e}"),
}
```

`::<u32>` names the type to parse into. Or put the type on the `let` instead: in `let n: u32 = …`, Rust parses into a `u32`.

It gives a `Result`: `Ok` of the number, or `Err` of an error that `{}` shows in words:

| Text | Error |
| --- | --- |
| `"seven"`, `"-1"` | invalid digit found in string |
| `""` | cannot parse integer from empty string |
| `"5000000000"` | number too large to fit in target type |

A `u32` can't be negative, so `-` is a wrong digit. So is a space: `" 42"` fails, so call `.trim()` first.

## Example

```rust
fn read_minutes(text: &str) {
    match text.parse::<u32>() {
        Ok(m) => println!("{m} minutes is {} h {} min", m / 60, m % 60),
        Err(e) => println!("{:?} isn't a number: {e}", text),
    }
}

fn main() {
    read_minutes("135");
    read_minutes(" 135");
    read_minutes(" 135".trim());
    read_minutes("");
}
```

Output:

```
135 minutes is 2 h 15 min
" 135" isn't a number: invalid digit found in string
135 minutes is 2 h 15 min
"" isn't a number: cannot parse integer from empty string
```

Press **Run** to see it for yourself.

## Try it

`src/main.rs` has `field`, the number of tickets as someone typed it into a booking form, and `price`, the price of one ticket in dollars. Below them, parse `field`, without its spaces, as a `u32`, and print what the tickets cost:

```
12 tickets cost 60 dollars
```

When `field` isn't a number, print `not a number: ` and the error instead, such as:

```
not a number: invalid digit found in string
```

The check also gives `field` and `price` other values, some of them not numbers. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

`field.trim()` gives the text without the spaces, and `.parse::<u32>()` goes on the end of that. Then `match` both arms.

## Check

The code must call `.parse` (else "turn the field into a number …"), and the starting values must print `12 tickets cost 60 dollars`. Then copies with other values (`set_let`) must print their line: `field = "7"` gives `7 tickets cost 35 dollars`; `"\t40  "` gives `40 tickets cost 200 dollars` (a tab and spaces, so a missing `.trim()` fails); `"3"` with `price = 8` gives `3 tickets cost 24 dollars`; `"ten"` and `"-2"` give `not a number: invalid digit found in string` (so parsing into `i32` fails); `"   "` gives `not a number: cannot parse integer from empty string`; `"5000000000"` gives `not a number: number too large to fit in target type`. Measured with cargo 1.90: the three error texts in the table (for `"seven"`, `"-1"`, `""` and `"5000000000"` into `u32`), `" 42 "` failing with invalid digit, the Example's output and the solution's line. `{:?}` of the error shows `ParseIntError { kind: InvalidDigit }`, not the words, so a learner using `{:?}` fails.
