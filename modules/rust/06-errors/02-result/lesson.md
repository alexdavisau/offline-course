+++
key = "result"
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
# Result

## Concept

A function that can fail in a way the caller should handle returns a **`Result`**. `Result<T, E>` is an enum with two variants:

- `Ok(v)`: it worked, and `v` is the answer, of type `T`;
- `Err(e)`: it failed, and `e` says why, of type `E`.

`T` and `E` stand for any types. Here the answer is a `u32` and the error a `String`, a message:

```rust
fn halve(n: u32) -> Result<u32, String> {
    if n % 2 == 1 {
        return Err(format!("{n} is odd"));
    }
    Ok(n / 2)
}
```

`Ok` and `Err` need nothing in front. The caller must look at which variant it got before using the answer, so an error can't be missed. `match` both arms, as with `Option`: `Ok(h) => …` and `Err(e) => …`. When only the answer matters, `if let Ok(h) = halve(n) { … }` runs its block only for `Ok`.

## Example

```rust
fn seats_left(booked: u32, wanted: u32) -> Result<u32, String> {
    if booked + wanted > 40 {
        return Err(format!("only {} seats left", 40 - booked));
    }
    Ok(40 - booked - wanted)
}

fn main() {
    match seats_left(30, 6) {
        Ok(left) => println!("booked, {left} still free"),
        Err(e) => println!("refused: {e}"),
    }
    match seats_left(37, 5) {
        Ok(left) => println!("booked, {left} still free"),
        Err(e) => println!("refused: {e}"),
    }
    if let Ok(left) = seats_left(0, 1) {
        println!("{left}");
    }
    println!("{:?}", seats_left(36, 6));
}
```

Output:

```
booked, 4 still free
refused: only 3 seats left
39
Err("only 4 seats left")
```

`{:?}` shows a whole `Result`, variant and all. Press **Run** to see it for yourself.

## Try it

Above `main`, write two functions, starting with these lines:

```rust
fn withdraw(balance: u32, amount: u32) -> Result<u32, String> {
fn show(balance: u32, amount: u32) {
```

- `withdraw` takes `amount` from a bank `balance` and gives `Ok` of what's left. An `amount` of 0 gives `Err` of `the amount must be more than 0`. An `amount` bigger than the `balance` gives `Err` of `not enough money: the balance is ` and the balance, such as `not enough money: the balance is 50`.
- `show` calls `withdraw` and prints `took 30, 70 left` for an `Ok`, or `refused: ` and the error for an `Err`.

`main` already calls `show`, so **Run** shows:

```
took 30, 70 left
refused: not enough money: the balance is 50
refused: the amount must be more than 0
took 45, 0 left
```

The check also calls both functions with other numbers. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

Check for the problems first, each with an `if` that returns its `Err`; then the subtraction can't go below 0.

## Check

Both functions must be written (else "write the function …"), and `src/main.rs` must print exactly the four lines. Hidden tests, with `check_eq` on the whole `Result`: `withdraw` gives `Ok(70)`, `Ok(0)`, `Ok(0)` and `Ok(5)` for (100, 30), (45, 45), (1, 1) and (9, 4); `Err` of `not enough money: the balance is 50`, `… is 7` and `… is 0` for (50, 80), (7, 8) and (0, 5); and `Err` of `the amount must be more than 0` for (20, 0) and (0, 0). Then a copy whose `main` is swapped for one calling `show` with (9, 4), (3, 5), (8, 0) and (12, 12) must print their four lines, so output typed into `main` fails. Another first line gets the keep message naming both. Measured with cargo 1.90: the Example's output, the solution's four lines, and subtracting without the check panics with `attempt to subtract with overflow` on `show(50, 80)`.
