+++
key = "entry"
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
# Counting with entry

## Concept

To count things, add 1 to each one's count, starting from 0 the first time it turns up. A `HashMap` does that in one line:

```rust
*tally.entry(colour.to_string()).or_insert(0) += 1;
```

In words: "find `colour`'s place in `tally`, put 0 there if it's new, then add 1 to what's there". Piece by piece:

- `.entry(key)` finds the key's place in the map. It takes the key itself, a `String` here, not a `&str`.
- `.or_insert(0)` puts 0 there when the key is new, and gives a `&mut u32`: a mutable reference to the count, old or new.
- `*` dereferences it, so `+= 1` changes the count inside the map.

Without the `*` it's E0368: "binary assignment operation `+=` cannot be applied to type `&mut u32`".

A function can build a map and give it back, as any value: `fn tally(…) -> HashMap<String, u32>`.

## Example

```rust
use std::collections::HashMap;

fn main() {
    let bookings = "Ana 12
Bo 3
Ana 7";
    let mut nights: HashMap<String, u32> = HashMap::new();
    for line in bookings.lines() {
        if let Some((guest, _)) = line.split_once(' ') {
            *nights.entry(guest.to_string()).or_insert(0) += 1;
        }
    }
    println!("{:?}", nights.get("Ana"));
    println!("{:?}", nights.get("Cy"));
}
```

Output:

```
Some(2)
None
```

Press **Run** to see it for yourself.

## Try it

Above `main`, write a function that counts how many times each word turns up in a text, starting with this line:

```rust
fn word_counts(text: &str) -> HashMap<String, u32> {
```

Words are separated by spaces and line breaks, and counted exactly as written, so `the` and `The` are two different words. `main` already calls it with a song, so **Run** shows:

```
Some(3)
Some(4)
None
13 different words
```

The check also calls `word_counts` with other texts. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

Start with an empty map, `.split_whitespace()` the text, and give the map back at the end. The key is a `String`, so use `.to_string()` on each word.

## Check

`fn word_counts` must be written (else "write the function …"), and `src/main.rs` must print exactly the four lines. Hidden tests then call it with the empty text (no keys), `a A a` (`a` 2, `A` 1: capitals count apart) and `x`, two line breaks, `  x y` (`x` 2, `y` 1), comparing the sorted keys and each count. `.or_insert(1)` counts one too many; `.insert(word, 1)` counts every word once; `.split(' ')` adds an empty word. Another first line gets the keep message naming `fn word_counts(text: &str) -> HashMap<String, u32>`. Right variants tried: `String::from(word)` as the key, and a map made with `let mut counts: HashMap<String, u32> = HashMap::new();`. Measured with cargo 1.90: the Example's output, and `votes.entry(…).or_insert(0) += 1;` without `*` is E0368 "binary assignment operation `+=` cannot be applied to type `&mut u32`".
