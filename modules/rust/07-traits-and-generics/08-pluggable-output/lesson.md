+++
key = "pluggable-output"
work_area = "editor"
editable = ["src/main.rs", "Cargo.toml"]
needs_setup = "get-set-up"
project = true
builds_on = ["what-a-trait-is", "implementing-a-trait", "display", "generic-functions", "trait-bounds", "which-method-runs"]

[check]
type = "criteria"

[[check.items]]
name = "Level and ParseError show with Display"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "display"]
timeout_secs = 20

[[check.items]]
name = "Text gives the report exactly"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "text"]
timeout_secs = 20

[[check.items]]
name = "Csv gives the CSV exactly"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "csv"]
timeout_secs = 20

[[check.items]]
name = "render works for any Output"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "generic"]
timeout_secs = 20

[[check.items]]
name = "Run prints the report, or the CSV when csv is true"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "output"]
timeout_secs = 20

[[check.items]]
name = "another log gives its own report and CSV"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "other"]
timeout_secs = 20

[run]
cmd = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--config", "profile.dev.debug=0"]
timeout_secs = 30
+++
# Project: pluggable output

## Concept

This is the chapter's project. There's no new idea in it: you'll use traits, `Display` and a generic function to give **logtally** a second output format, **CSV** (comma-separated values), plain text that a spreadsheet opens as a table.

The starting file carries over everything from **Project: robust parser**: `Level`, `Entry` (with its `hour`), `ParseError`, `parse_level`, the time helpers, `parse_line`, `count_levels`, `count_sources`, `table`, `skipped_lines`, and `report`, which prints the text report. The sample log `LOG` is a new one: it gains a line with a bad time, so every kind of error shows.

Each format becomes a type with the trait `Output`, and one generic function, `render`, builds the lines for any of them. Another format later is another type, with no change to `render`.

## Example

One step of the pattern, on different data: two list styles with a trait, and a generic function picked with an `if`. A **unit struct**, such as `struct Dash;`, has no fields, and its value is written with just its name, `Dash`.

```rust
trait Bullet {
    fn mark(&self) -> String;
}

struct Dash;

struct Star;

impl Bullet for Dash {
    fn mark(&self) -> String {
        "-".to_string()
    }
}

impl Bullet for Star {
    fn mark(&self) -> String {
        "*".to_string()
    }
}

fn list<B: Bullet>(style: &B, items: &[&str]) -> Vec<String> {
    let mut lines = Vec::new();
    for item in items {
        lines.push(format!("{} {item}", style.mark()));
    }
    lines
}

fn main() {
    let fancy = true;
    let shopping = ["eggs", "flour"];
    let lines = if fancy { list(&Star, &shopping) } else { list(&Dash, &shopping) };
    for line in lines {
        println!("{line}");
    }
}
```

Output:

```
* eggs
* flour
```

Press **Run** to see it for yourself.

## Try it

**Display.** Add `use std::fmt;`. Replace `Level`'s `name` with `impl fmt::Display for Level` (giving `INFO`, `WARN` or `ERROR`), and `ParseError`'s `describe` with `impl fmt::Display for ParseError` (giving the same texts). Delete `name` and `describe`, and follow the compiler to the two places that called them.

**The trait.** Write `trait Output` with these three methods:

```rust
fn header(&self) -> Option<String> {
fn section(&self, title: &str, counts: &HashMap<String, u32>) -> Vec<String>;
fn footer(&self, _skipped: &[String]) -> Vec<String> {
```

`header` and `footer` are defaults that give `None` and no lines; `section` has no body. A parameter whose name starts with `_` is unused on purpose, so the compiler doesn't warn about it.

**Two formats.** Write two unit structs, `struct Text;` and `struct Csv;`, each with `impl Output`:

- `Text` gives exactly the report that `report` prints. For `section("level", …)` it gives `By level`, the table's rows, then an empty line; its `footer` gives `Skipped lines: N` and the skipped lines.
- `Csv` has the header `section,name,count`, then one line per name, sorted by name, such as `level,ERROR,2` or `source,cron,2`, and no footer.

**render.** Write a generic function, starting with this line:

```rust
fn render<O: Output>(out: &O, log: &str) -> Vec<String> {
```

It gives the header (if any), then the `level` section of `count_levels(log)`, the `source` section of `count_sources(log)`, then the footer of `skipped_lines(log)`. Delete `report`, and make `main` this:

```rust
fn main() {
    let csv = false;
    let lines = if csv { render(&Csv, LOG) } else { render(&Text, LOG) };
    for line in lines {
        println!("{line}");
    }
}
```

**Run** then prints the same report as before. With `csv` set to `true`, it prints:

```
section,name,count
level,ERROR,2
level,INFO,4
level,WARN,3
source,cron,2
source,db,3
source,nginx,4
```

The check also renders other logs, and calls `render` with `Output` types of its own. Press **Run** as you go, and **Check** whenever you like: each goal ticks off on its own. Press **Reset** to go back to the starting files.

## Hint

`render` knows nothing of `Text` or `Csv`: it only calls `out.header()`, `out.section(…)` twice and `out.footer(…)`, and puts every line they give into one `Vec`, in order.

## Check

Six goals. A compiler error fails them all with its message. A missing piece gets "write …"; another trait, other first lines or a `render` that isn't generic gets the keep message naming them. The sample log has 14 lines: 9 entries, a blank line and 4 bad lines, one of each `ParseError`; its report has 15 lines.

- **Level and ParseError show with Display:** both `impl` blocks must be there and `fn name(` and `fn describe(` gone; hidden tests call `.to_string()` and `format!` on the three levels and on `TooFewParts`, `BadTime("25:00:00")`, `BadTime("9:15")`, `UnknownLevel("DEBUG")`, `UnknownLevel("trace")` and `NoMessage`.
- **Text gives the report exactly:** hidden tests compare `render(&Text, …)` line by line with the report for the sample log, another log (a 9-letter source, `scheduler`, past the 8 columns; a blank line; bad lines 5, 7 and 8), a one-line log (`Skipped lines: 0`) and the empty text (`By level`, an empty line, `By source`, an empty line, `Skipped lines: 0`).
- **Csv gives the CSV exactly:** the same for `render(&Csv, …)` on the sample, the other log, and the empty text (the header alone).
- **render works for any Output:** hidden tests define `Totals`, writing only `section` (one line `level=9`), and `Framed`, writing all three methods; `render` must give `level=9`, `source=9` (and `level=5`, `source=5` for the other log), and `start`, `level: 3 names`, `source: 3 names`, `end, 4 skipped`. A `render` written for `Text` only doesn't compile with them.
- **Run prints the report, or the CSV when csv is true:** the 15 report lines, then, with `set_let` giving `csv` the value `true`, the 7 CSV lines; without `let csv` the message asks for it back.
- **another log gives its own report and CSV:** a copy whose `main` is swapped (`swap_main`) for one rendering a 7-line log as text, `---`, then CSV must print those 21 lines, so typed-in output fails.

It draws on: What a trait is, Implementing a trait, Display, Generic functions, Trait bounds, and Which method runs?. Measured with cargo 1.90: the Example's output, the starter's report (identical to the solution's text output), the solution's CSV with `csv = true`, and every expected line in the check, from the solution with a `main` printing each log's renders.
