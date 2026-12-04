+++
key = "vectors"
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
# Vectors

## Concept

A **vector**, `Vec<T>`, is a list that can grow: values of one type `T`, in order, kept on the heap. A `Vec<u32>` holds `u32` values.

```rust
let mut queue = Vec::new();
queue.push(7);
queue.push(3);
let doors = vec![2, 5, 9];
```

`Vec::new()` makes an empty vector, and `.push(x)` adds `x` at the end, which changes it, so it needs `let mut`. `vec![…]` is a macro that makes a vector already holding values.

`.len()` gives how many values it holds, and `doors[0]` reads the first: positions count from 0. Both numbers are a **`usize`**, the type Rust uses for lengths and positions: a whole number that can't be negative.

`{:?}` shows a whole vector: `[2, 5, 9]`. Reading past the end, as `doors[9]` does, stops the program with an error while it runs, a **panic**: "index out of bounds: the len is 3 but the index is 9".

## Example

```rust
fn squares(count: u32) -> Vec<u32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(i * i);
    }
    list
}

fn main() {
    let found = squares(4);
    println!("{:?}", found);
    println!("{} squares, the first is {}", found.len(), found[0]);
}
```

Output:

```
[1, 4, 9, 16]
4 squares, the first is 1
```

Press **Run** to see it for yourself.

## Try it

Above `main`, write a function that gives the multiples of `step`, from `step` itself up to `limit`, in order, starting with this line:

```rust
fn multiples(step: u32, limit: u32) -> Vec<u32> {
```

`limit` is included when it's a multiple, and a `limit` below `step` gives an empty vector. `step` is always 1 or more. `main` already calls it, so **Run** shows:

```
[4, 8, 12, 16, 20]
5 of them, the second is 8
```

The check also calls `multiples` with other numbers. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

Keep a number that starts at `step` and grows by `step` each time round a `while` loop, pushing it while it's no more than `limit`.

## Check

`fn multiples` must be written (else "write the function …"), and `src/main.rs` must print exactly the two lines. Hidden tests then call `multiples` with (3, 10), (7, 7), (5, 4), (1, 5), (10, 35) and (6, 6000), which must give `[3, 6, 9]`, `[7]`, `[]`, `[1, 2, 3, 4, 5]`, `[10, 20, 30]` and 1000 values ending in 6000. A `while k < limit` loop misses (7, 7); a loop starting at 0 puts 0 first. Another first line gets the keep message naming `fn multiples(step: u32, limit: u32) -> Vec<u32>`. Right variants tried: a `while` loop, and a `for` over `1..=limit` keeping the values with `% step == 0`. Measured with cargo 1.90: the Example's output, and `doors[9]` on a three-value vector panics with "index out of bounds: the len is 3 but the index is 9".
