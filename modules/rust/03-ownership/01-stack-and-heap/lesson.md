+++
key = "stack-and-heap"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((it[’']?s|it is|there are|there[’']?re)\s+)?(2|two)(\s+(variables?|of them))?(\s*\(\s*\d+(\s*[-+*/x]\s*\d+)+\s*\))?(\s*[:,;(—-]?\s*(because|since|as|town|label|the|they|both|only)\b.*)?'''
match = "regex"
hint = "only one kind of value here can grow, so only it needs room on the heap."
+++
# The stack and the heap

## Concept

A program keeps values in two areas of memory.

The **stack** holds values whose size is fixed when the program compiles: `i32`, `f64`, `bool`, `char`, and tuples of them. It's fast; a function's values go when it ends.

Growable text has no fixed size, so it goes on the **heap**, where a program asks for room as it runs. `String::from("hi")` makes a **`String`**, text that can grow, by copying `hi` onto the heap. The variable, on the stack, holds three numbers:

| Part | What it is |
| --- | --- |
| pointer | where the text starts on the heap |
| length | bytes of text it holds |
| capacity | bytes of room reserved |

A **byte** is one unit of memory; the letter `h` takes one.

Quoted text, like `"hi"`, never changes: it's stored in the program file. `.len()` gives a `String`'s length.

## Example

```rust
fn main() {
    let cups = 3;
    let drink = String::from("flat white");
    println!("{cups} {drink} {}", drink.len());
}
```

Output:

```
3 flat white 10
```

`cups` is an `i32`, wholly on the stack. `drink` has its pointer, length (10) and capacity on the stack, and its 10 bytes of text on the heap. So one of the two variables has data on the heap.

## Try it

Predict the result. How many of these six variables have data on the heap?

```rust
fn main() {
    let year = 2026;
    let price = 4.5;
    let town = String::from("Ballarat");
    let initial = 'B';
    let label = String::from("ok");
    let pair = (3, true);
}
```

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be 2 (`2`, `two`, `2 variables`, `it's 2`, `two of them`, with a reason after it allowed when it starts with a word such as `because`, `the` or a variable's name, so a second number such as `2, 3` fails): `town` and `label` are `String`s, whose text is on the heap. `year` (`i32`), `price` (`f64`), `initial` (`char`) and `pair` (a tuple of an `i32` and a `bool`) have fixed sizes and live wholly on the stack. The Example's output is from a real run with cargo 1.90 (a scratch crate; `drink.capacity()` also printed 10 there).
