+++
key = "chaining"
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
# Chaining adaptors

## Concept

Adaptors chain: each works on what the one before it gives.

- `.enumerate()` pairs each item with its position, counting from 0: `(0, a)`, `(1, b)`, and so on. The position is a `usize`. A closure can unpack the pair in its parameter, as in `|(i, x)| …`.
- `.filter_map(closure)` filters and maps at once: the closure gives `Some(value)` to keep `value`, or `None` to drop the item.
- `.skip(n)` drops the first `n` items, and `.take(n)` stops after `n`.

`.lines()` on a `&str` is an iterator already, of `&str`, so a chain can start there:

```rust
let middle: Vec<_> = notes.lines().skip(1).take(2).collect();
```

gives the second and third lines. The order matters: `.enumerate()` before `.skip(1)` numbers every line, and after it the numbers start again at 0.

## Example

```rust
fn main() {
    let table = "name,score\nAda,7\n\nLin,x\nBo,9\nCy,4";
    for (i, row) in table.lines().enumerate().skip(1).take(3) {
        println!("{i}: {row}");
    }
    let names: Vec<&str> = table
        .lines()
        .skip(1)
        .filter_map(|row| match row.split_once(',') {
            Some((name, _)) => Some(name),
            None => None,
        })
        .collect();
    println!("{:?}", names);
}
```

Output:

```
1: Ada,7
2: 
3: Lin,x
["Ada", "Lin", "Bo", "Cy"]
```

The blank line has no comma, so `filter_map` drops it. Press **Run** to see it for yourself.

## Try it

Above `main`, write a function starting with this line:

```rust
fn numbered(text: &str) -> Vec<String> {
```

It gives each line of `text` that isn't blank, as it is, after its line number and `: `, such as `3: call Sam`. Lines are numbered from 1, and blank lines count in the numbering though they're left out. A blank line is one that's empty once `.trim()` takes its spaces off.

Write it with a chain over `text.lines()` that uses `.enumerate()`: no loop. `main` already prints its lines for a short list of notes, so **Run** shows:

```
1: buy milk
3: call Sam
5: pay rent
```

The check also calls it with other texts. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

Number the lines before you drop the blank ones, or the numbers move up. `enumerate` counts from 0, and the first line is line 1.

## Check

`numbered` must be written (else "write the function …"), and its body must use `.lines()` and `.enumerate()` and have no `for`, `while` or `loop` (else "write numbered with …"). `src/main.rs` must print exactly the three lines. Hidden tests: the empty text gives none; `only` gives `1: only`; `\n\nlast\n` gives `3: last`; lines starting with spaces or holding a tab are kept as they are; a line of spaces only, and an empty line, are left out but counted; `a\nb\nc` gives all three. Typing the three lines into `main` fails the hidden tests. Another first line gets the keep message. Measured with cargo 1.90: the Example's output (its second line is `2: ` with a space after the colon), and `.skip(1).enumerate()` on `a\nb\nc` gives `[(0, "b"), (1, "c")]`.
