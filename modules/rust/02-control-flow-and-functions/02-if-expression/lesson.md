+++
key = "if-expression"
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
# if, else if, else

## Concept

`if` runs a block only when its **condition** is `true`. A comparison gives a `bool`: `<`, `>`, `<=` (less or equal), `>=` (greater or equal), `==` (equal) and `!=` (not equal). One `=` is assignment, not a comparison. The condition must be a `bool`: `if count {` doesn't compile.

```rust
if count > 10 {
    println!("lots");
} else if count > 0 {
    println!("some");
} else {
    println!("none");
}
```

Rust tries the conditions from the top and runs the first block whose condition is `true`; `else` runs when none is.

`if` is an expression, so it can give a value: each block's last line, without a `;`. Every block must give the same type:

```rust
let size = if count > 10 { "big" } else { "small" };
```

## Example

```rust
fn main() {
    let age = 12;
    let price = if age < 5 {
        0
    } else if age < 18 {
        8
    } else {
        15
    };
    println!("ticket: ${price}");
}
```

Output:

```
ticket: $8
```

A block giving `"free"` beside blocks giving numbers stops the compile: `if` and `else` have incompatible types. Press **Run** to see it for yourself.

## Try it

`src/main.rs` stores an exam `mark`. Below the comment, make a variable `grade` with `let grade = if …`, picking one of these words:

- `distinction` for a mark of 85 or more;
- `credit` for 65 or more;
- `pass` for 50 or more;
- `fail` for anything lower.

Then print it, so that **Run** shows:

```
grade: credit
```

The check also tries other marks, including 85, 65 and 50 exactly. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

"85 or more" includes 85 itself, so it needs `>=`, not `>`. And order matters: Rust stops at the first condition that's true.

## Check

`src/main.rs` must print exactly `grade: credit`, and pick the grade with `= if` (spaces allowed) rather than a `println!` in each block. The check also runs copies with `mark` set to 85, 65, 64, 50 and 49, which must print `distinction`, `credit`, `pass`, `pass` and `fail`. A copy that still prints `credit` everywhere gets a "don't type it in" message; a wrong grade at 85, 65 or 50 gets one about `>=`.
