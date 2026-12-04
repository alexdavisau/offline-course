+++
key = "temperature-table"
work_area = "editor"
editable = ["src/main.rs", "Cargo.toml"]
needs_setup = "get-set-up"
project = true
builds_on = ["get-set-up", "compiled-vs-interpreted", "hello", "immutability", "let-and-mut", "shadowing", "scalar-types", "reading-a-compiler-error"]

[check]
type = "criteria"

[[check.items]]
name = "title line first"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "title"]
timeout_secs = 20

[[check.items]]
name = "each row worked out from its reading"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "rows"]
timeout_secs = 20

[[check.items]]
name = "Fahrenheit keeps its fraction"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "fraction"]
timeout_secs = 20

[[check.items]]
name = "one decimal place"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "decimals"]
timeout_secs = 20

[run]
cmd = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--config", "profile.dev.debug=0"]
timeout_secs = 30
+++
# Project: the temperature table

## Concept

This is the chapter's project. There's no new idea in it: you'll use what **First steps** taught to turn three Celsius readings into a small table with Fahrenheit beside each.

To turn Celsius into Fahrenheit, multiply by 9, divide by 5, then add 32.

## Example

One row of a different table, turning kilometres into miles (a kilometre is about 0.621 miles):

```rust
fn main() {
    let walk = 5;
    println!("Distances");
    let miles = walk as f64 * 0.621;
    println!("{} km = {:.1} mi", walk, miles);
}
```

Output:

```
Distances
5 km = 3.1 mi
```

## Try it

`src/main.rs` stores three readings in Celsius, as whole numbers. Below the comment, print the title line `Temperature table`, then one row for each reading, in the order they're made, so that **Run** shows:

```
Temperature table
12 C = 53.6 F
25 C = 77.0 F
7 C = 44.6 F
```

Show Fahrenheit to one decimal place. Work every row out from its reading: the check also tries other readings.

Press **Run** as you go, and **Check** whenever you like: each goal ticks off on its own. Press **Reset** to go back to the starting files.

## Hint

`53.0` where `53.6` should be means the maths was done with whole numbers. Turn the reading into an `f64` before you multiply and divide.

## Check

Four goals. Each runs `src/main.rs`; a compiler error or a panic fails them all with its message.

- **title line first:** the first line is `Temperature table`.
- **each row worked out from its reading:** three rows of the form `N C = X F`, and nothing more. The check also runs a copy with `morning = -4`, `noon = 30` and `night = 0`, (written `-4.0`, `30.0` and `0.0` where the learner wrote a reading with a decimal point), whose rows must show those readings, with Fahrenheit within 1 of 24.8, 86.0 and 32.0 (so whole-number maths still passes this goal).
- **Fahrenheit keeps its fraction:** the rows show 53.6, 77.0 and 44.6 to within 0.05. Whole-number maths (53 and 44) gets a message saying so.
- **one decimal place:** each Fahrenheit shows exactly one digit after the point (`{}` alone shows `77`).

It draws on: Install Rust; Compiled, not interpreted; fn main and println!; Values that don't change; let and let mut; A new variable with the old name; Numbers, true and false, letters; and Reading a compiler error.
