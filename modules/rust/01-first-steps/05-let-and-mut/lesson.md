+++
key = "let-and-mut"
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
# let and let mut

## Concept

`let name = value;` makes a variable that keeps its value. `let mut name = value;` makes one you can give new values later, with `name = new value;`. The right-hand side is worked out first, so `total = total + 5;` adds 5 to what `total` held. `+`, `-` and `*` add, take away and multiply, as in maths.

To show a variable's value, put a placeholder in `println!`'s text. `{}` is filled with the value written after the text, following a comma:

```rust
println!("total: {}", total);
```

Or name the variable inside the braces, which reads more easily:

```rust
println!("total: {total}");
```

Both show the same line.

## Example

```rust
fn main() {
    let mut cups = 1;
    println!("cups: {}", cups);
    cups = cups + 2;
    println!("cups: {cups}");
}
```

Output:

```
cups: 1
cups: 3
```

Press **Run** to see it for yourself.

## Try it

`src/main.rs` makes two variables, `points` and `score`. Add `points` to `score`, then add it again, so `score` changes twice. Then print the score, so that **Run** shows:

```
score: 24
```

Work it out from the variables: the check also tries other starting values. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

`score` can't change yet. Look at how it's made.

## Check

`src/main.rs` must print exactly `score: 24`. `score` must be made with `let mut score` (outside comments and strings), so `let mut` on another variable fails. The check also runs a copy with `points = 3` and `score = 5`, which must print `score: 11`, so a typed-in number, or `score` worked out in the line that makes it, fails.
