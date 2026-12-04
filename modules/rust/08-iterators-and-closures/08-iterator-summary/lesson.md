+++
key = "iterator-summary"
work_area = "editor"
editable = ["src/main.rs", "Cargo.toml"]
needs_setup = "get-set-up"
project = true
builds_on = ["closures", "map-filter-collect", "sum-count-fold", "chaining", "iter-and-into-iter"]

[check]
type = "criteria"

[[check.items]]
name = "count_levels counts the good lines by level"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "levels"]
timeout_secs = 20

[[check.items]]
name = "count_sources counts the good lines by source"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "sources"]
timeout_secs = 20

[[check.items]]
name = "table gives sorted rows of the right widths"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "table"]
timeout_secs = 20

[[check.items]]
name = "skipped_lines lists each bad line by its number"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "skipped"]
timeout_secs = 20

[[check.items]]
name = "no loop in the four functions"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "no-loops"]
timeout_secs = 20

[[check.items]]
name = "the report is the same as before, on the sample and on other logs"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "report"]
timeout_secs = 20

[[check.items]]
name = "count_hours counts the good lines by hour"
optional = true
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "hours"]
timeout_secs = 20

[run]
cmd = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--config", "profile.dev.debug=0"]
timeout_secs = 30
+++
# Project: rewrite the summary with iterators

## Concept

This is the chapter's project. There's no new idea in it: you'll rewrite four of logtally's functions with iterators and closures, and the report must come out exactly as before.

The starting file is logtally as the project of **Traits and generics** left it, finished, so you can start here without having done that project. It parses each line into an `Entry` or a `ParseError`, counts the good lines by level and by source, and `render` lays the counts out as text, or as CSV when `main`'s `csv` is `true`.

## Example

One step of the pattern, on different data: a loop that adds up the lengths of the lines that aren't blank, and the same with an iterator.

```rust
const POEM: &str = "the cat\n\nsat on\n  \nthe mat";

fn letters_loop(text: &str) -> usize {
    let mut total = 0;
    for line in text.lines() {
        if !line.trim().is_empty() {
            total += line.len();
        }
    }
    total
}

fn letters(text: &str) -> usize {
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.len())
        .sum()
}

fn main() {
    println!("{} {}", letters_loop(POEM), letters(POEM));
}
```

Output:

```
20 20
```

Press **Run** to see it for yourself.

## Try it

`src/main.rs` holds logtally. Rewrite the bodies of these four functions with iterators and closures, with no loop in them, or in any function you add for them (no `for`, `while` or `loop`):

- `count_levels` and `count_sources`, which count the good lines by level and by source;
- `table`, which gives one row per name, sorted by name;
- `skipped_lines`, which gives one line per bad line, numbered over every line of the log.

Keep their first lines, and leave the rest of the file as it is. Remember that `for (k, v) in &map` gives each pair as references: `.iter()` on a map gives the same `(&String, &u32)` pairs, which `.collect()` can put in a `Vec` to sort. And `fold` can build a map, started at `HashMap::new()` with the accumulator taken as `mut`. Each must give exactly what it gives now, so **Run** prints the same report before and after:

```
By level
ERROR      2
INFO       4
WARN       3

By source
cron       2
db         3
nginx      4

Skipped lines: 4
line 4: unknown level DEBUG
line 8: bad time 25:00:00
line 12: too few parts
line 13: no ": " before the message
```

**Stretch goal:** add a function starting with this line:

```rust
fn count_hours(log: &str) -> HashMap<String, u32> {
```

It counts the good lines by hour, each named by the first two characters of its time (`09`, `10`), so `table(&count_hours(LOG))` gives the rows of a `By hour` table. Leave it out of the report, which stays as it is; Rust then warns that it's never used, which is fine.

The check also tries other logs. Press **Run** as you go, and **Check** whenever you like: each goal ticks off on its own. Press **Reset** to go back to the starting file.

## Hint

In `skipped_lines`, number the lines with `enumerate` before you drop the blank ones. In the counts, `filter_map` can keep each good line's entry, with a `match` on what `parse_line` gives.

## Check

Six goals and a stretch goal. A compiler error fails them all with its message. A missing function of the four gets "keep the function …"; another first line gets the keep message naming them. The starting file passes the first four goals (they guard the rewrite) and fails "no loop in the four functions".

- **count_levels counts the good lines by level:** hidden tests, maps compared as sorted pairs: a mixed log of good, blank and bad lines (`ERROR` 2, `INFO` 1, `WARN` 1), the empty log, two `WARN` lines, a log of only blank and bad lines (empty map), and messages holding `: `.
- **count_sources counts the good lines by source:** the mixed log, the empty log, `disk` and `Disk` counted apart, and bad lines only.
- **table gives sorted rows of the right widths:** a map of five names (capitals first, one longer than 8 columns), counts wider than 4 columns, and the empty map.
- **skipped_lines lists each bad line by its number:** the mixed log's five bad lines (`line 3: no ": " before the message`, `line 4: unknown level TRACE`, `line 7: bad time 7:00:00`, `line 10: bad time 12:60:00`, `line 11: too few parts`), the empty log, good and blank lines only, and three blank lines then `WARN` (`line 4: too few parts`).
- **no loop in the four functions:** no `for`, `while` or `loop` as a word in any of the four bodies, nor in any function the learner added that the starting file doesn't have (so a loop moved into a helper such as `tally` fails, and an iterator-only helper taking a closure passes). Code only; the body runs from the first `{` after `fn name` to its matching `}`; a `for` in an `impl … for …` inside a body, or in `for<'a>`, isn't a loop. `count_hours` may loop. Each function with a loop is named.
- **the report is the same as before, on the sample and on other logs:** the 15 lines above (the text report; `csv` is `false`), then `swap_main` replaces `main` with one printing `render(&Text, …)` and `render(&Csv, …)` for the mixed log and for the empty log, which must print the 29 lines the starting file prints for them.
- **count_hours counts the good lines by hour** (stretch): the mixed log (`12` 2, `13` 1, `23` 1), the empty log, and a log with `00`, `09` twice and `10`, and a bad `25:00:00`.

It draws on: Closures, map, filter and collect, Totals with sum, count and fold, Chaining adaptors, and iter, iter_mut and into_iter. The starting file is the solution of **Project: pluggable output**, word for word apart from its first comment. Measured with cargo 1.90: the Example's output, the starting file's and the solution's 15 lines, the starting file's 29 lines for the two other logs (the check's expected text), and the solution's warning that `count_hours` is never used.
