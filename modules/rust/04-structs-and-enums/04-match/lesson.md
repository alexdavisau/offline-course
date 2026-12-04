+++
key = "match"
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
# match

## Concept

`match` compares a value with **patterns**, one **arm** each, written `pattern => value`, and uses the first arm that fits:

```rust
fn advice(light: Light) -> String {
    match light {
        Light::Red => "stop".to_string(),
        Light::Amber => "slow down".to_string(),
        Light::Green => "go".to_string(),
    }
}
```

Like `if`, a `match` is an expression, and every arm gives the same type.

A `match` must be **exhaustive**: its arms cover every possible value, or it doesn't compile (E0004). `_` fits anything, so a last arm `_ => …` covers whatever is left.

A pattern can name a variant's data: in `Order::Delivery(km) => km * 2`, `km` holds the number inside.

A `&str` can be matched against quoted text. Text has endless possible values, so it always needs `_`:

```rust
match answer {
    "yes" => true,
    _ => false,
}
```

## Example

```rust
enum Order {
    Pickup,
    Delivery(u32),
}

fn fee(order: Order) -> u32 {
    match order {
        Order::Pickup => 0,
        Order::Delivery(km) => 5 + km,
    }
}

fn main() {
    println!("{}", fee(Order::Pickup));
    println!("{}", fee(Order::Delivery(3)));
}
```

Output:

```
0
8
```

Leave out the `Pickup` arm and **Run** shows E0004, "non-exhaustive patterns: `Order::Pickup` not covered". Press **Run** to see it for yourself.

## Try it

`src/main.rs` has an enum `Level`, how serious a line in a server's log is. Above `main`, write two functions with `match`, starting with these lines:

```rust
fn tag(level: Level) -> String {
fn needs_action(level: Level) -> bool {
```

- `tag` gives the level's name in capitals: `INFO`, `WARN` or `ERROR`.
- `needs_action` gives `false` for `Info` and `true` for the rest: write an arm for `Info`, then `_`.

`main` already calls them, so **Run** shows:

```
[INFO] false
[WARN] true
[ERROR] true
```

Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

Each arm ends with a comma, and `tag` gives a `String`, so its quoted text needs `.to_string()`.

## Check

Both functions must be written (else "write the function …"), and `src/main.rs` must print exactly the three lines. Hidden tests then call `tag` and `needs_action` with each variant, which must give `INFO`, `WARN`, `ERROR` and `false`, `true`, `true`. A `match` that misses a variant doesn't compile, reported with E0004. Another first line, or a changed `enum Level`, gets the keep message naming both first lines. Three arms in `needs_action` instead of `_` also pass. Measured with cargo 1.90: the Example's output and its E0004 message "non-exhaustive patterns: `Order::Pickup` not covered".
