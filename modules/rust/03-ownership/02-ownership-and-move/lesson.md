+++
key = "ownership-and-move"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((it[’']?s|it is|on)\s+)?(line\s*)?(7|seven)(:\d+)?(\s*\(\s*\d+(\s*[-+*/x]\s*\d+)+\s*\))?(\s*[,;:(—-]?\s*(because|since|as|where|player|the|it|that)\b.*)?'''
match = "regex"
hint = "an i32 is copied, a String is moved: find the line that uses a String after it moved."
+++
# Ownership and moves

## Concept

Every value has one **owner**: the variable that holds it. When the owner **goes out of scope**, at the `}` ending the block it was made in, the value is **dropped**: its heap memory is given back. One owner means it's given back exactly once.

So `let b = a;` with a `String` **moves** the value: `b` owns it now, and `a` can't be used again. Rust doesn't copy the heap text, which could be slow.

A value that lives wholly on the stack, such as an `i32`, is cheap to copy, so `let b = a;` with an `i32` **copies** it: both stay usable. The compiler calls such types `Copy`.

Using a moved variable is error E0382: "use of moved value" for another move (`let c = a;`), or "borrow of moved value" for `println!`, which only looks at a value: Rust calls that **borrowing** (see the lesson *Borrowing*).

## Example

```rust
fn main() {
    let first = String::from("kettle");
    let second = first;
    println!("{second}");
    println!("{first}");
}
```

It doesn't compile. Part of the message:

```
error[E0382]: borrow of moved value: `first`
 --> src/main.rs:5:16
  |
2 |     let first = String::from("kettle");
  |         ----- move occurs because `first` has type `String`, which does not implement the `Copy` trait
3 |     let second = first;
  |                  ----- value moved here
4 |     println!("{second}");
5 |     println!("{first}");
  |                ^^^^^ value borrowed here after move
```

The error is on line 5, where `first` is used after line 3 moved its value to `second`.

## Try it

Predict the result. This program doesn't compile. On which line of `src/main.rs` does the compiler report the error?

```rust
fn main() {
    let score = 40;
    let best = score;
    let player = String::from("Mia");
    let winner = player;
    println!("{score} {best}");
    println!("{winner} {player}");
}
```

Type the line number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be line 7 (`7`, `line 7`, `seven`, or `7:25` as the arrow writes it, with a reason after it allowed when it starts with a word such as `because`, `where` or `player`, so a second line such as `7, 6` fails). Line 3 copies the `i32`, so `score` is still usable on line 6; line 5 moves `player`'s `String` to `winner`, so using `player` on line 7 is error E0382. Measured with cargo 1.90: error E0382, "borrow of moved value" for `player`, at `src/main.rs:7:25`, with `value moved here` under line 5. The Example's message is from a real run too (cut after line 5's marker).
