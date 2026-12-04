+++
key = "expressions-and-statements"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((it[’']?s|it is|it prints|prints|cost is)\s+)?(16|sixteen)(\s*\(\s*\d+(\s*[-+*/x]\s*\d+)+\s*\))?(\s*[:,;(.—-]?\s*(because|since)\b.*|\s*[:,;(.—-]?\s*[a-z(][^0-9]*)?'''
match = "regex"
hint = "a line ending in ; works its value out and throws it away, so look for the line without one."
+++
# Blocks have values

## Concept

An **expression** is code that has a value: `4`, `a + 1` and `a * b` are all expressions. A statement, such as `let a = 4;`, does something but has no value.

A **block** is lines between braces, `{` and `}`. A block is an expression too: its value is the value of its **last** line, written **without** a `;`:

```rust
let n = {
    let a = 4;
    a + 1
};
```

`n` is 5. The `;` after the closing brace ends the `let`.

Putting `;` after an expression turns it into a statement: its value is worked out, then thrown away. So a block whose last line ends in `;` has no value. Rust writes "no value" as `()`, an empty pair of brackets.

## Example

```rust
fn main() {
    let width = 3;
    let area = {
        let height = width + 4;
        width * height
    };
    println!("{area}");
}
```

Output:

```
21
```

With a `;` after `width * height`, `area` is `()`, which `println!` can't show, so it doesn't compile. Part of the message:

```
error[E0277]: `()` doesn't implement `std::fmt::Display`
5 |         width * height;
  |                       - help: remove this semicolon
```

## Try it

Predict the result. This program compiles (with a warning about line 4). What does it print?

```rust
fn main() {
    let cost = {
        let price = 6;
        price * 2;
        price + 10
    };
    println!("{cost}");
}
```

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be 16 (`16`, `sixteen`, `it prints 16`, with a reason in words after it allowed (one without digits), so a second number such as `16, 22` fails). `price * 2;` works out 12 and throws it away, and `price` stays 6, so the block's value is `price + 10`. Measured with cargo 1.90: the program prints `16`, with the warning "unused arithmetic operation that must be used" at `src/main.rs:4:9`. The Example's output (`21`) and its E0277 message with the `;` added are from real runs too.
