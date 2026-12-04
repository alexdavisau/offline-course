+++
key = "lines-and-split"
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
# Lines and words

## Concept

**`const`** names a fixed value for the whole program, written outside any function, with its type and a name in capitals: `const MAX_SEATS: u32 = 40;`. Without the type it doesn't compile: "missing type for `const` item".

Quoted text may run over several lines: each line break is part of the text, and so are spaces at the start of a line.

Three ways to cut a `&str` into `&str` pieces, each used with `for`, as in `for line in text.lines()`:

| Code | Pieces |
| --- | --- |
| `text.lines()` | each line, without its line break |
| `text.split(',')` | the parts between commas, empty ones too |
| `text.split_whitespace()` | the words: spaces and line breaks separate them, and none is empty |

A blank line is an empty piece from `.lines()`, but a line break at the very end adds none.

## Example

```rust
const MENU: &str = "soup, bread
  pie,  chips

tea";

fn main() {
    for line in MENU.lines() {
        println!("[{line}]");
    }
    let mut words = 0;
    for _ in MENU.split_whitespace() {
        words += 1;
    }
    println!("{words} words");
}
```

Output:

```
[soup, bread]
[  pie,  chips]
[]
[tea]
5 words
```

`_` in `for _ in` ignores each piece: only the count matters. Press **Run** to see it for yourself.

## Try it

`src/main.rs` has a `const NOTES`, a short to-do list. Above `main`, write two functions, starting with these lines:

```rust
fn count_lines(text: &str) -> u32 {
fn count_words(text: &str) -> u32 {
```

- `count_lines` counts the lines that aren't blank. A line holding only spaces is blank too.
- `count_words` counts the words.

`main` already calls them with `NOTES`, so **Run** shows:

```
3 lines, 10 words
```

The check also calls them with other texts. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

A line is blank when it's empty once trimmed: `.trim()`, then `.is_empty()`, from **Building strings**.

## Check

Both functions must be written (else "write the function …"), and `src/main.rs` must print exactly `3 lines, 10 words`. Hidden tests then call `count_lines` with the empty text (0), `one` (1), `a`, blank, `b` with a line break at the end (2), a line of three spaces, a line of a tab and `x y` (1), and `a`, `b` split by a Windows line break, `\r\n` (2); and `count_words` with the empty text (0), `  a  b`, blank, `c ` (3), `one,two three` (2: a comma doesn't separate words) and three spaces (0). Counting every line gives 5 for `NOTES`; `.split(' ')` counts empty words between spaces. Another first line gets the keep message naming both. Right variants tried: one loop over `.lines()` counting words inside it with `.split_whitespace()`, and `if !line.trim().is_empty()`. Measured with cargo 1.90: the Example's output; `"a,b,,c".split(',')` gives `a`, `b`, the empty text and `c`; `"x\n\ny\n".lines()` gives 3 lines and `"".lines()` none; `const LIMIT = 3;` is "missing type for `const` item".
