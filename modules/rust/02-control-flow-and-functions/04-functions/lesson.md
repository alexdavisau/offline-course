+++
key = "functions"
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
# Functions

## Concept

A **function** is a named block you **call** (run) by its name. `main` is one: Rust calls it when the program starts. Write others outside `main`:

```rust
fn area(width: i32, height: i32) -> i32 {
    width * height
}
```

Each **parameter** (a value the function is given) needs its type. After `->` comes the type of the value it gives back, its **return value**: the block's last expression, with no `;`. Call it with values in brackets: `area(3, 4)` is 12.

`return` leaves straight away with a value, which suits an early answer:

```rust
fn half(n: i32) -> i32 {
    if n < 0 {
        return 0;
    }
    n / 2
}
```

`u32` is a whole number that can't be negative, for counts and amounts. Taking 1 from a `u32` holding 0 stops the program with an error.

## Example

```rust
fn bus_fare(stops: u32) -> u32 {
    if stops == 0 {
        return 0;
    }
    200 + stops * 50
}

fn main() {
    println!("{}", bus_fare(0));
    println!("{}", bus_fare(3));
}
```

Output:

```
0
350
```

Press **Run** to see it for yourself.

## Try it

A car park charges in whole dollars: the first hour is free, each hour after it costs $4, and nobody pays more than $20. Above `main`, write the function that works out the fee, starting with this line:

```rust
fn parking_fee(hours: u32) -> u32 {
```

0 hours and 1 hour cost nothing. `main` already calls it, so **Run** shows:

```
2 hours: $4
9 hours: $20
```

The check also calls `parking_fee` with other numbers of hours, from 0 up. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

`hours - 1` with `hours` at 0 goes below zero, which a `u32` can't. Deal with 1 hour or less first, with `return`.

## Check

`src/main.rs` must compile and print exactly the two lines. Hidden tests then call `parking_fee` with 0, 1, 2, 3, 5, 6, 7 and 24 hours (`u32` values), which must give 0, 0, 4, 8, 16, 20, 20 and 20. A first line with another name or other types gets "keep the first line `fn parking_fee(hours: u32) -> u32` as the lesson gives it". Taking 1 from 0 hours is reported as a panic with its line.
