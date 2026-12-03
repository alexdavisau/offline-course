+++
key = "immutability"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((it[’']?s|it is|on)\s+)?(line\s*)?(6|six)(:\d+)?(\s*[:,;(—-]?\s*(because|since|as|so|where|the|it|that|which|spoons)\b.*)?'''
match = "regex"
hint = "look for a variable that's given a new value without being marked as one that can change."
+++
# Values that don't change

## Concept

A **variable** is a name for a value. In Rust you make one with `let`:

```rust
let level = 1;
```

From then on, `level` means 1. Giving it a new value later, with `level = 2;`, is an assignment, and Rust refuses it: a variable **can't change** unless you mark it as one that may. Most values in a program never need to change, and the compiler checks that none does by accident.

The mark is the word `mut`, short for mutable (changeable), written after `let`:

```rust
let mut level = 1;
level = 2;
```

This compiles. Without `mut` it doesn't, and as with every compiler error, nothing runs.

## Example

```rust
fn main() {
    let lives = 3;
    lives = 2;
    println!("ready");
}
```

The compiler stops at line 3, where `lives` gets its second value. Part of its message:

```
error[E0384]: cannot assign twice to immutable variable `lives`
 --> src/main.rs:3:5
```

Immutable means "can't change". Its suggested fix is to write `let mut lives = 3;` on line 2.

## Try it

Predict the result. Which line of this program stops it compiling?

```rust
fn main() {
    let mut cups = 2;
    let spoons = 3;
    cups = 4;
    println!("ready");
    spoons = 1;
}
```

Type the line number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be line 6 (`6`, `line 6`, `six`, or `6:5` as the compiler writes it, with a reason after it allowed when it starts with a word such as `because`, `where` or `spoons`, so a second line such as `6, 4` fails). `cups` on line 4 changes, but it was made with `let mut`; `spoons` wasn't. Measured with cargo 1.90: `error[E0384]: cannot assign twice to immutable variable spoons`, `--> src/main.rs:6:5`.
