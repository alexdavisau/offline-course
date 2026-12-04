+++
key = "get-or-index"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((it[’']?s|it is|it prints|prints)\s+)?(25|twenty[- ]?five)(\s*\(\s*\d+(\s*[-+*/x]\s*\d+)+\s*\))?(\s*[:,;(.—-]?\s*(because|since)\b.*|\s*[:,;(.—-]?\s*[a-z(][^0-9]*)?'''
match = "regex"
hint = "positions count from 0, so work out which position `n` is, and whether there's a value there."
+++
# Reading safely with get

## Concept

`v[i]` panics when `i` is past the end. **`.get(i)`** asks instead: it gives an `Option`, so a missing value is `None`, not a stopped program.

`v.get(i)` is `Some` of a reference to the value at position `i`, an `Option<&i32>` for a vector of `i32`, or `None` when there's nothing there. Read it with `match` or `if let`, as any `Option`:

```rust
match seats.get(4) {
    Some(s) => println!("seat {s}"),
    None => println!("no fifth seat"),
}
```

Use `[i]` when the position must be there, and a panic would mean a mistake in the program; use `.get(i)` when it might not be, as with a position worked out from data.

## Example

```rust
fn main() {
    let ages = vec![31, 47];
    println!("{:?}", ages.get(1));
    println!("{:?}", ages.get(2));
    match ages.get(5) {
        Some(a) => println!("age {a}"),
        None => println!("no one there"),
    }
}
```

Output:

```
Some(47)
None
no one there
```

`ages[2]` in place of `ages.get(2)` would stop the program: "index out of bounds: the len is 2 but the index is 2".

## Try it

Predict the result. This program compiles and runs without a panic. What does it print?

```rust
fn main() {
    let queue = vec![40, 25, 60];
    let n = queue.len();
    match queue.get(n) {
        Some(x) => println!("{x}"),
        None => println!("{}", queue[n - 2]),
    }
}
```

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be 25 (`25`, `twenty-five`, `it prints 25`, with a reason in words after it allowed (one without digits), so a second number such as `25, 60` fails). `n` is 3, the length; positions run 0 to 2, so `queue.get(3)` is `None`, and `queue[1]` is 25. 60 is the answer of a learner who takes `get(n)` as the last value; 40 counts `[n - 2]` from 1. Measured with cargo 1.90: the program prints `25`; the Example's three lines; and `ages[2]` panics with "index out of bounds: the len is 2 but the index is 2".
