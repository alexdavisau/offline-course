+++
key = "count-by-level"
work_area = "editor"
editable = ["src/main.rs", "Cargo.toml"]
needs_setup = "get-set-up"
project = true
builds_on = ["vectors", "iterating", "strings", "lines-and-split", "hashmaps", "entry", "sorting"]

[check]
type = "criteria"

[[check.items]]
name = "count_levels counts each level"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "levels"]
timeout_secs = 20

[[check.items]]
name = "count_sources counts each source"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "sources"]
timeout_secs = 20

[[check.items]]
name = "table gives sorted, lined-up rows"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "table"]
timeout_secs = 20

[[check.items]]
name = "the sample report printed exactly"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "sample"]
timeout_secs = 20

[[check.items]]
name = "the report worked out for other logs"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "other"]
timeout_secs = 20

[run]
cmd = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--config", "profile.dev.debug=0"]
timeout_secs = 30
+++
# Project: count entries by level

## Concept

This is the chapter's project. There's no new idea in it: you'll use vectors, `HashMap`, `entry`, sorting and `format!` to grow **logtally** from reading one line to summing up a whole log.

The starting file carries over the code from **Parse a log line**, already written: `Level`, `Entry`, `parse_level` and `parse_line`. `Level` has one new method, `name`, giving the level as the log writes it, `INFO`, `WARN` or `ERROR`, as a `&str`. `const LOG` holds a sample log, one entry per line, with some lines that `parse_line` can't read.

Once the project is done, **Run** shows a warning that the fields `time` and `message` are never read: this report doesn't need them yet. Until then it shows a few more warnings. A warning never stops a program.

## Example

One step of the pattern, on different data: counting the first words of some lines, then one row lined up.

```rust
use std::collections::HashMap;

fn main() {
    let orders = "tea large
cake slice
tea small";
    let mut sizes: HashMap<String, u32> = HashMap::new();
    for line in orders.lines() {
        if let Some((item, _)) = line.split_once(' ') {
            *sizes.entry(item.to_string()).or_insert(0) += 1;
        }
    }
    if let Some(n) = sizes.get("tea") {
        let row = format!("{:<6}{:>3}|", "tea", n);
        println!("{row}");
    }
}
```

Output:

```
tea     2|
```

Press **Run** to see it for yourself.

## Try it

Above `report`, write three functions, starting with these lines:

```rust
fn count_levels(log: &str) -> HashMap<String, u32> {
fn count_sources(log: &str) -> HashMap<String, u32> {
fn table(counts: &HashMap<String, u32>) -> Vec<String> {
```

- `count_levels` counts the entries of each level in `log`, keyed by the level's name. Lines `parse_line` can't read, blank ones too, are left out.
- `count_sources` does the same for each entry's source.
- `table` gives one row per key, sorted by name: `format!("{:<8}{:>4}", name, count)`, the name at the start of 8 columns and the count at the end of 4.

Then fill in `report`: it prints `By level`, that table's rows, a blank line (`println!("");` prints one), `By source` and that table's rows. `main` calls it with the sample log, so **Run** must print exactly:

```
By level
ERROR      2
INFO       4
WARN       3

By source
cron       2
db         3
nginx      4
```

The check also tries other logs. Press **Run** as you go, and **Check** whenever you like: each goal ticks off on its own. Press **Reset** to go back to the starting files.

## Hint

`count_sources` is `count_levels` with one change: the key. In `table`, copy the map's pairs into a vector and sort that before you make the rows.

## Check

Five goals. A compiler error fails them all with its message. A missing function gets "write the function …"; another first line, or a change to the given code that the tests use, gets the keep message naming the three first lines. The hidden tests compare maps by their sorted keys and each key's count.

- **count_levels counts each level:** a log of ten lines (two good `ERROR` lines of `web`, a line of text, a blank line, a `DEBUG` line, an `INFO` line whose message holds `: `, an `ERROR` line, `10:00:05 WARN`, a lower-case `warn` and a line with no `: `) gives `ERROR` 3 and `INFO` 1 and no other key; a log of bad lines only and the empty text give an empty map.
- **count_sources counts each source:** the same logs give `mailer` 2 and `web` 2, then empty maps.
- **table gives sorted, lined-up rows:** a map of six names gives `Alpha     12`, `beta    1234`, `db      10000`, `mid      300`, `postgresql   7` and `zeta       1` (capitals sort first; a long name or a count wider than the column is shown whole), the map still holds six keys after the call, and an empty map gives no rows.
- **the sample report printed exactly:** the nine lines above, the blank one included.
- **the report worked out for other logs:** a copy whose `main` is swapped (`swap_main`) for one calling `report` with an eight-line log (a name longer than 8 columns, a message holding `: `, a `TRACE` line, a blank line) and then with the empty text must print its eleven lines; a report that still prints `nginx      4` there gets "work the report out from report's own `log` …", which catches a typed-in report and one that reads `LOG` in place of `log`.

It draws on: Vectors, Looping over a vector, Building strings, Lines and words, HashMap, Counting with entry, and Sorting. Right variants tried: rows sorted as formatted text instead of as pairs, and `count_sources` keying by `entry.source.clone()`. Measured with cargo 1.90: the Example's output, the solution's nine lines, and the warning "fields `time` and `message` are never read".
