+++
key = "sorting"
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
# Sorting

## Concept

`.sort()` puts a vector's values in order, changing the vector itself, so it needs `let mut`:

- numbers go smallest first: `[30, 4, 18]` becomes `[4, 18, 30]`;
- `String`s go by their bytes, which puts every capital before every lower-case letter: `kiwi`, `Zebra`, `apple` become `Zebra`, `apple`, `kiwi`;
- tuples go by their first value, then by the second where the first ones tie: `[(2, "b"), (1, "z"), (2, "a")]` becomes `[(1, "z"), (2, "a"), (2, "b")]`.

`.reverse()` turns the order round, so `.sort()` then `.reverse()` puts the largest first.

A `HashMap` has no order to sort. To show one in order, copy its pairs into a vector of tuples with a `for` loop, cloning each `String` key, since the map keeps its own, then sort the vector.

## Example

```rust
use std::collections::HashMap;

fn main() {
    let mut laps: HashMap<String, u32> = HashMap::new();
    laps.insert(String::from("Ivy"), 7);
    laps.insert(String::from("Bo"), 12);
    laps.insert(String::from("Kai"), 9);
    let mut by_laps: Vec<(u32, String)> = Vec::new();
    for (name, count) in &laps {
        by_laps.push((*count, name.clone()));
    }
    by_laps.sort();
    by_laps.reverse();
    for (count, name) in &by_laps {
        println!("{name}: {count}");
    }
}
```

Output:

```
Bo: 12
Kai: 9
Ivy: 7
```

The count comes first in each tuple, so the sort goes by count. Press **Run** to see it for yourself.

## Try it

Above `main`, write a function that gives a map's pairs sorted by name, starting with this line:

```rust
fn sorted_pairs(counts: &HashMap<String, u32>) -> Vec<(String, u32)> {
```

`main` already fills a map with fruit and prints the pairs, so **Run** shows, every time:

```
Apple: 2
banana: 1
fig: 9
pear: 4
```

The check also calls `sorted_pairs` with other maps. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

The name is the first value of each tuple, so a plain `.sort()` orders the pairs by name.

## Check

`fn sorted_pairs` must be written (else "write the function …"), and `src/main.rs` must print exactly the four lines. Hidden tests then call it with an empty map (`[]`) and a map of `b` 1, `a` 2, `B` 3, `c` 0, `aa` 5 and `ab` 4, which must give `[("B", 3), ("a", 2), ("aa", 5), ("ab", 4), ("b", 1), ("c", 0)]`, and the map must still hold its six keys after the call. Without `.sort()` the pairs come out in the map's own order, which changes from run to run, so the check's six names catch it; `.reverse()` after the sort gives `pear` first. Another first line gets the keep message naming `fn sorted_pairs(counts: &HashMap<String, u32>) -> Vec<(String, u32)>`. Right variants tried: `name.to_string()` in place of `.clone()`, and a vector typed `Vec<(String, u32)>` when it's made. Measured with cargo 1.90: the Example's output, `[30, 4, 18]` sorted and reversed, `["kiwi", "Zebra", "apple"]` sorted as `["Zebra", "apple", "kiwi"]`, and the tuples' order above.
