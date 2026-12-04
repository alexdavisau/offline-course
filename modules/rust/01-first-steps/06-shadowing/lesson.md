+++
key = "shadowing"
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
# A new variable with the old name

## Concept

`let` can reuse a name that's already taken. That makes a **new** variable, which hides the old one from then on. This is called **shadowing**:

```rust
let size = 9;
let size = size * 2;
```

The right-hand side is worked out first, with the old `size` (9), and the new `size` holds 18. Neither variable changes, so neither needs `mut`.

The new variable can even hold a different kind of value. `.len()` gives the length of a piece of text:

```rust
let gap = "   ";
let gap = gap.len();
```

The first `gap` is text; the new one is the number 3. With `mut` that isn't allowed: a changeable variable keeps the same kind of value.

Use shadowing for a value worked out in steps, where you never need the old one again.

## Example

```rust
fn main() {
    let price = 8;
    println!("price: {price}");
    let price = price * 2;
    let price = price - 1;
    println!("price: {price}");
}
```

Output:

```
price: 8
price: 15
```

Press **Run** to see it for yourself.

## Try it

`src/main.rs` prints `width` before and after the comment. Below the comment, make a new `width` that is three times the old one, then 4 more than that. Use `let`, not `mut`. **Run** should show:

```
before: 6
after: 22
```

Work it out from `width`: the check also tries another starting value. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

Without `mut`, `width` can't be given a new value, but a new `width` can be made. Which word makes a variable?

## Check

`src/main.rs` must print `before: 6` then `after: 22`, with no `mut` anywhere and `let width` at least twice. The check also runs a copy with `width = 10`, which must print `before: 10` then `after: 34`.
