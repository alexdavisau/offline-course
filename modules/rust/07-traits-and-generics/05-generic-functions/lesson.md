+++
key = "generic-functions"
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
# Generic functions

## Concept

A **generic** function works for many types. After its name, `<T>` declares a **type parameter**: a stand-in for a type, chosen at each call.

```rust
fn either<T>(first: T, second: T, pick_first: bool) -> T {
    if pick_first { first } else { second }
}
```

`either(1, 2, true)` uses `i32` for `T`, and `either('a', 'b', false)` uses `char`. Both values must be of the one type.

The body may only do what every type can. To compare with `<`, `T` needs a **bound**, `T: PartialOrd`, meaning "any type with the trait `PartialOrd`". Join two bounds with `+`: `T: PartialOrd + Copy`. `Copy` lets the body copy a `T` out of a slice, as in `let x = values[0];`; without it, that's E0508, "cannot move out of type `[T]`, a non-copy slice".

## Example

```rust
fn smaller<T: PartialOrd>(a: T, b: T) -> T {
    if a < b {
        a
    } else {
        b
    }
}

fn main() {
    println!("{}", smaller(8, 3));
    println!("{}", smaller(2.5, 9.75));
    println!("{}", smaller("pear", "apple"));
}
```

Output:

```
3
2.5
apple
```

Text compares letter by letter, by byte, as in **Sorting**: `apple` comes before `pear`. Written `fn smaller<T>(…)`, with no bound, it doesn't compile:

```
error[E0369]: binary operation `<` cannot be applied to type `T`
 --> src/main.rs:2:10
...
help: consider restricting type parameter `T` with trait `PartialOrd`
```

Press **Run** to see it for yourself.

## Try it

Above `main`, write a generic function that gives the largest value in a slice, starting with this line, and add the bounds the body needs after `T`:

```rust
fn largest<T>(items: &[T]) -> T {
```

The slice always holds at least one value. `main` calls it on whole numbers, decimals and characters, so **Run** shows:

```
17
2.25
z
```

The check also calls it on other slices, including text. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

Start with the first value as the best so far, then go through the slice and keep any value that's larger. The compiler's `help:` lines name the bound that's missing.

## Check

`fn largest` must be written (else "write the function largest …") and generic (`fn largest<`; a version for `i32` only gets "make largest generic"), and `src/main.rs` must print exactly the three lines. Hidden tests then call it on `[-5, -2, -9]` (so starting from 0 fails), `[7]`, the largest first, last and repeated, `[-1.5, -0.25, -8.0]`, `['b', 'a', 'y', 'c']` and `["fig", "pear", "apple"]`. `T: PartialOrd + Clone` with `.clone()` passes too. Measured with cargo 1.90: the Example's output and its E0369 message (2:10, with the `help:` line); E0508 "cannot move out of type `[T]`, a non-copy slice" for `let mut best = items[0];` with only `T: PartialOrd`; the solution's three lines.
