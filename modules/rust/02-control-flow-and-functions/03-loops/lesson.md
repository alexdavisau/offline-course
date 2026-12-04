+++
key = "loops"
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
# loop, while and for

## Concept

A **loop** runs a block again and again. Rust has three.

`loop` repeats forever, until `break` leaves it:

```rust
let mut n = 1;
loop {
    n = n * 2;
    if n > 50 {
        break;
    }
}
```

`n` ends as 64.

`while` checks a condition before each time round, and stops when it's `false`. This halves `n` until it's 1:

```rust
while n > 1 {
    n = n / 2;
}
```

`for` runs once for each number in a **range**, putting the number in a new variable each time:

```rust
for i in 1..=5 {
    println!("{i}");
}
```

`1..=5` is 1 to 5, including 5. `1..5`, with no `=`, stops **before** the end: 1, 2, 3, 4. Either end can be a variable, as in `1..=count`.

## Example

```rust
fn main() {
    let mut fuel = 3;
    while fuel > 0 {
        println!("fuel: {fuel}");
        fuel = fuel - 1;
    }
    for lap in 1..3 {
        println!("lap {lap}");
    }
}
```

Output:

```
fuel: 3
fuel: 2
fuel: 1
lap 1
lap 2
```

Press **Run** to see it for yourself.

## Try it

`src/main.rs` stores a `table` and a `last` number. Below the comment, use a `for` loop to print one line of `table`'s times table for each number from 1 to `last`, so that **Run** shows:

```
7 x 1 = 7
7 x 2 = 14
7 x 3 = 21
7 x 4 = 28
```

Work every line out: the check also tries other values of `table` and `last`. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

If the line for `last` is missing, look at the range: `..` stops before its end, `..=` doesn't.

## Check

`src/main.rs` must print exactly the four lines, using a `for` loop. The check also runs copies with `table = 3, last = 6` (six lines, `3 x 6 = 18` last) and `table = 9, last = 1` (only `9 x 1 = 9`). A missing last line gets a message about `..` and `..=`; a `0 x` line gets one about starting at 1.
