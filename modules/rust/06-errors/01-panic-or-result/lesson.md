+++
key = "panic-or-result"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((it[’']?s|it is|it prints|prints|there are)\s+)?(2|two)(\s+(lines?|of them))?(\s*\(\s*\d+(\s*[-+*/x]\s*\d+)+\s*\))?(\s*[:,;(.—-]?\s*(because|since)\b.*|\s*[:,;(.—-]?\s*[a-z(][^0-9]*)?'''
match = "regex"
hint = "a panic stops the program where it happens, and lines printed before it stay printed."
+++
# Panics and recoverable errors

## Concept

A program can fail in two ways.

A **panic** stops the program on the spot. Rust panics when carrying on would be wrong: an index past the end of a vector, a whole number divided by zero, or your own `panic!("…")`, which stops it with your message. It shows where it happened and why, and the program ends. Lines it printed **before** the panic stay printed; nothing after it runs.

```rust
panic!("the tank is empty");
```

A **recoverable error** is a problem the caller can deal with, such as text that isn't a number. It isn't a stop: it's a **value** the function gives back, saying what went wrong, and the caller decides what to do. The next lessons show that value, `Result`.

Panic for a bug; give back an error for bad input.

## Example

```rust
fn main() {
    let stock = vec![5, 2, 8];
    println!("{}", stock[0]);
    println!("{}", stock[1]);
    println!("{}", stock[2]);
    println!("{}", stock[3]);
}
```

It prints three lines, then panics on line 6, where index 3 is past the end:

```
5
2
8

thread 'main' panicked at src/main.rs:6:25:
index out of bounds: the len is 3 but the index is 3
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

## Try it

Predict the result. How many lines does this program print with `println!` before it stops?

```rust
fn share(total: u32, people: u32) -> u32 {
    total / people
}

fn main() {
    let groups = vec![4, 3, 0, 6];
    for people in &groups {
        println!("{} each", share(12, *people));
    }
    println!("all shared");
}
```

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be 2 (`2`, `two`, `2 lines`, `it prints 2`, with a reason in words after it allowed (one without digits), so a second number such as `2 or 3` fails). The loop prints `3 each` and `4 each`, then `share(12, 0)` divides by zero and panics, so nothing after it prints, `all shared` included. Measured with cargo 1.90: the program prints `3 each` and `4 each`, then `thread 'main' panicked at src/main.rs:2:5:` and `attempt to divide by zero`, exit code 101. The Example's output (three lines, then the index panic at 6:25) and the `panic!("the tank is empty")` message were measured too.
