+++
key = "reading-a-compiler-error"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((it[’']?s|it is|on)\s+)?(line\s*)?(5|five)(:\d+)?(\s*[:,;(—-]?\s*(because|since|as|so|where|the|it|that|which|speed|column)\b.*)?'''
match = "regex"
hint = "the arrow line names the file, then the line, then the column."
+++
# Reading a compiler error

## Concept

When your code doesn't compile, **Run** shows the compiler's message. It has the same parts every time:

| Part | What it tells you |
| --- | --- |
| `error[E0308]` | an error, with its code: E0308 means "the types don't match" |
| the text after it | what's wrong, in a few words |
| `--> src/main.rs:4:25` | where: the file, then the line (4), then the column (25), counting characters along the line |
| the numbered lines | your code, copied, with the line number on the left |
| `^` | marks the exact spot, with a note beside it |
| `-` | marks a place that explains why, such as where a type was decided |
| `help:` | a suggested fix, when the compiler has one |

Read the first error first: one mistake can cause the rest.

## Example

```rust
fn main() {
    let laps = 12;
    let lap_length: f64 = 0.4;
    let distance: f64 = 5;
    println!("{laps} {lap_length} {distance}");
}
```

The message:

```
error[E0308]: mismatched types
 --> src/main.rs:4:25
  |
4 |     let distance: f64 = 5;
  |                   ---   ^ expected `f64`, found integer
  |                   |
  |                   expected due to this
  |
help: use a float literal
  |
4 |     let distance: f64 = 5.0;
  |                          ++
```

The mistake is on line 4: an `f64` needs a value with a fraction, and `help:` shows the fix, `5.0`.

## Try it

Predict the result. A program gave this message. On which line of `src/main.rs` is the error?

```
error[E0308]: mismatched types
 --> src/main.rs:5:13
  |
2 |     let mut speed = 40;
  |                     -- expected due to this value
...
5 |     speed = 52.5;
  |             ^^^^ expected integer, found floating-point number
```

Type the line number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be line 5 (`5`, `line 5`, `five`, or `5:13` as the arrow writes it, with a reason after it allowed when it starts with a word such as `because`, `where` or `the`, so a second line such as `5, 2` fails). Line 2, marked with `-`, explains why an integer was expected but isn't where the error is. The message is from a real run with cargo 1.90.
