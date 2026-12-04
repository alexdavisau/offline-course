+++
key = "scalar-types"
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
# Numbers, true and false, letters

## Concept

Every value has a **type**, the kind of value it is. Four simple ones:

| Type | Holds | Example |
| --- | --- | --- |
| `i32` | a whole number | `-4`, `120` |
| `f64` | a number with a fraction | `2.5` |
| `bool` | `true` or `false` | `true` |
| `char` | one character, in single quotes | `'R'` |

Rust works the type out from the value, or you write it after a colon: `let level: i32 = 3;`.

`/` with two whole numbers gives a whole number: the fraction is dropped, so `9 / 4` is 2. To keep it, turn both into `f64` with `as f64` before you divide: `9 as f64 / 4 as f64` is 2.25.

`{:.1}` in `println!` shows a number to one decimal place, rounded.

## Example

```rust
fn main() {
    let km = 17;
    let days = 6;
    println!("{}", km / days);
    let per_day = km as f64 / days as f64;
    println!("{per_day}");
    println!("{:.1}", per_day);
}
```

Output:

```
2
2.8333333333333335
2.8
```

Press **Run** to see it for yourself.

## Try it

`src/main.rs` stores a `total` and a `count`, both whole numbers. Print their average, `total` divided by `count`, to one decimal place, so that **Run** shows:

```
average: 7.3
```

Keep the two `let` lines as they are, and work the average out from them: the check also tries other values. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

`average: 7.0` means the division happened before the conversion. Turn each whole number into an `f64` first, then divide.

## Check

`src/main.rs` must print exactly `average: 7.3`. `average: 7.0` and `average: 7` get a message about whole-number division. The check also runs copies with `total = 50, count = 4` (`average: 12.5`) and `total = 10, count = 6` (`average: 1.7`), where whole-number division gives the wrong answer too. A learner who wrote `22.0` or `3.0` gets decimal values in those copies.
