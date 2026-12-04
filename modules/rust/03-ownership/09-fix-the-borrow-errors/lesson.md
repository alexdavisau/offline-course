+++
key = "fix-the-borrow-errors"
work_area = "editor"
editable = ["src/main.rs", "Cargo.toml"]
needs_setup = "get-set-up"
project = true
builds_on = ["stack-and-heap", "ownership-and-move", "clone", "borrowing", "mutable-borrowing", "borrow-rules", "string-and-str", "slices"]

[check]
type = "criteria"

[[check.items]]
name = "fix 1: keep_and_lend gives two copies"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "fix1"]
timeout_secs = 20

[[check.items]]
name = "fix 2: is_long borrows the title"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "fix2"]
timeout_secs = 20

[[check.items]]
name = "fix 3: add_due_date changes the note"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "fix3"]
timeout_secs = 20

[[check.items]]
name = "fix 4: reminder builds the whole line"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "fix4"]
timeout_secs = 20

[[check.items]]
name = "fix 5: card_number gives a slice of the card"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "fix5"]
timeout_secs = 20

[[check.items]]
name = "whole program prints the library report"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "program"]
timeout_secs = 20

[run]
cmd = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--config", "profile.dev.debug=0"]
timeout_secs = 30
+++
# Project: fix the borrow errors

## Concept

This is the chapter's project. There's no new idea in it: you'll fix a small library program that breaks the rules from **Ownership** in five places, one mistake per function.

The compiler reports all five at once. Fix them one at a time, reading each message: the `-->` line says where, and the `-` lines say where the value moved or was borrowed. A `help:` line is only a suggestion; often `.clone()` would compile where borrowing is the better fix.

## Example

One mistake of the kind you'll fix, in a different program. This doesn't compile:

```rust
fn word_fits(word: String) -> bool {
    word.len() <= 6
}

fn main() {
    let word = String::from("parrot");
    if word_fits(word) {
        println!("{word} fits");
    }
}
```

The compiler reports E0382, "borrow of moved value", for `word`, with a `note:` that `word_fits`'s parameter "takes ownership of the value". `word_fits` only reads the word, so it should borrow it: `fn word_fits(word: &str) -> bool`, called as `word_fits(&word)`. Then it prints:

```
parrot fits
```

Press **Run** to see the five errors in `src/main.rs`.

## Try it

`src/main.rs` has five broken functions, each below a marker line such as `// ----- fix 1 -----`. Keep every marker line: the check uses them to check each fix on its own. Fix each function so it compiles and does what its comment says:

1. `keep_and_lend` gives back two `String`s with the same text, one to keep and one to lend. Two owners need two copies.
2. `is_long` only reads the title: make it borrow, not clone. Keep `shelf_label`'s first line.
3. `add_due_date` must change the caller's note.
4. `reminder` makes two `&mut` borrows of `text` at once. Change `text` one borrow at a time.
5. `card_number` must return a slice of `card`, the text it's given. Keep its first line.

`main` is right as it is. With all five fixed, **Run** shows:

```
kept: Emma, lent: Emma
Shelf A: Dune
Shelf B: Pride and Prejudice
Return Emma (due Friday)
Dear Sam, your book is due.
card 0042
```

Press **Run** as you go, and **Check** whenever you like: each fix ticks off on its own, even while others still have errors. Press **Reset** to go back to the starting files.

## Hint

For fix 5, a slice can't outlive the text it slices. Which text does `card_number` slice, and who owns it?

## Check

Six goals. Each fix goal blanks every line of `src/main.rs` outside its section (marker to next marker, keeping the line count so errors keep their line numbers, with a stub `fn main() {}` on the file's last line, after main's marker; on a blank line in the middle it would be trimmed away with the trailing blank lines, and the hidden tests would start inside the learner's line numbers) and runs that section's hidden tests, so it passes even while other sections don't compile. A missing marker gets "put back the marker line `// ----- fix N -----`"; a repeated one or one out of order gets its own message.

- **fix 1:** `keep_and_lend` of `Persuasion`, `Emma` and the empty text gives two `String`s with that text. `.clone()` (either side) passes; text typed in fails.
- **fix 2:** hidden tests call `is_long(&title)` (`Middlemarch` false, `Frankenstein`, 12 bytes, false, `Wuthering Heights` true) and use `title` afterwards, then `shelf_label` of `Dune`, `Little Women` and `Great Expectations`. A `.clone()` fix keeps `title: String`, so the hidden call doesn't compile and gets "is_long only reads the title, so it should borrow it …".
- **fix 3:** `add_due_date(&mut note)` must leave `note` as `<text> (due Friday)`, for `Return Dune` and the empty text. Changing a clone inside leaves `note` unchanged and fails; another first line gets the `&mut String` message.
- **fix 4:** `reminder("Ana")` and `reminder("Mr Okafor")` must give the whole line.
- **fix 5:** `card_number(&card)` with `LIB-7310`, and `card_number("LIB-1")`, must give `&str` slices `7310` and `1`. Returning a `String` gets "card_number should give back a slice of card …".
- **whole program prints the library report:** the six lines above.

Measured with cargo 1.90: the starter's five errors, E0382 use of moved value `book` (line 8), E0382 borrow of moved value `title` (line 22), E0596 behind a `&` reference (line 29), E0499 (line 37), E0515 cannot return value referencing local variable `code` (line 47); the solution's six lines; the Example's message and output. It draws on every lesson of **Ownership**, from *The stack and the heap* to *Slices*.
