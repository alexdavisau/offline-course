+++
key = "robust-parser"
work_area = "editor"
editable = ["src/main.rs", "Cargo.toml"]
needs_setup = "get-set-up"
project = true
builds_on = ["panic-or-result", "result", "parse", "question-mark", "ok-or", "custom-errors", "unwrap-as-promise"]

[check]
type = "criteria"

[[check.items]]
name = "parse_time reads good times and refuses bad ones"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "time"]
timeout_secs = 20

[[check.items]]
name = "parse_line gives the right error for each bad line"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "errors"]
timeout_secs = 20

[[check.items]]
name = "good lines still parse, with their hour"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "good"]
timeout_secs = 20

[[check.items]]
name = "describe says what went wrong"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "describe"]
timeout_secs = 20

[[check.items]]
name = "the report lists the skipped lines"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "report"]
timeout_secs = 20

[[check.items]]
name = "nothing panics, whatever the text"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "panic"]
timeout_secs = 20

[run]
cmd = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--config", "profile.dev.debug=0"]
timeout_secs = 30
+++
# Project: robust parser

## Concept

This is the chapter's project. There's no new idea in it: you'll use `Result`, `.parse`, `?`, `.ok_or` and your own error type to make **logtally** say **why** it skips a line, where it used to drop it in silence.

The starting file carries over the logtally from **Collections**, already written: `parse_line` (still giving an `Option`), `count_levels`, `count_sources`, `table` and `report`. You don't need to have finished that project.

When you change `parse_line` to give a `Result`, the compiler stops at each place that still expects an `Option`, with E0308 "mismatched types": expected `Result<Entry, ParseError>`, found `Option<_>`. Follow its messages one at a time.

A log is text from outside the program, so nothing here may panic, whatever a line holds: no `.unwrap()`, and no slicing by position, since a slice that cuts through a character such as `é` panics.

## Example

One step of the pattern, on different data: an error type, `.ok_or` with `?`, and a parse whose error is swapped for your own.

```rust
#[derive(Debug)]
enum DateError {
    NoDash,
    BadYear(String),
}

fn year(date: &str) -> Result<u32, DateError> {
    let (y, _) = date.split_once('-').ok_or(DateError::NoDash)?;
    match y.parse::<u32>() {
        Ok(n) => Ok(n),
        Err(_) => Err(DateError::BadYear(y.to_string())),
    }
}

fn main() {
    println!("{:?}", year("2026-12-05"));
    println!("{:?}", year("20261205"));
    println!("{:?}", year("MMXXVI-12-05"));
}
```

After a warning that `BadYear`'s text is never read, it prints:

```
Ok(2026)
Err(NoDash)
Err(BadYear("MMXXVI"))
```

Press **Run** to see it for yourself.

## Try it

Make the parser say what's wrong with each bad line. Above `report`, write four pieces, starting with these lines:

```rust
enum ParseError {
fn describe(&self) -> String {
fn parse_time(text: &str) -> Result<u32, ParseError> {
fn skipped_lines(log: &str) -> Vec<String> {
```

1. `ParseError` has `#[derive(Debug)]` and the variants `TooFewParts`, `BadTime(String)`, `UnknownLevel(String)` and `NoMessage`.
2. `describe`, in `impl ParseError`, gives `too few parts`, `bad time ` and the time (`bad time 25:00:00`), `unknown level ` and the word (`unknown level DEBUG`), or `no ": " before the message`.
3. `parse_time` gives `Ok` of the hour for a time written `HH:MM:SS`: three parts of exactly two digits each (so `9:15:02` and `+9:15:02` are bad), split by `:`, with the hour under 24 and the minutes and seconds under 60. Anything else gives `BadTime` of the whole text.
4. `skipped_lines` gives one line for each line of the log that `parse_line` refuses, such as `line 4: unknown level DEBUG`. Lines are numbered from 1 over every line of the log; a blank line (empty, or only spaces) counts in the numbering but is never listed.

Then change:

- `struct Entry`: add the field `hour: u32`.
- `parse_line`: its first line becomes the one below. Use `.ok_or` and `?`. It checks in order: two spaces to split at (else `TooFewParts`), the time, the level (else `UnknownLevel` of the word), then `: ` (else `NoMessage`).
- `report`: after the two tables, print a blank line, `Skipped lines: ` and how many (a whole number), then the lines from `skipped_lines`.

```rust
fn parse_line(line: &str) -> Result<Entry, ParseError> {
```

**Run** must print exactly:

```
By level
ERROR      2
INFO       4
WARN       3

By source
cron       2
db         3
nginx      4

Skipped lines: 3
line 4: unknown level DEBUG
line 8: no ": " before the message
line 13: too few parts
```

The check also tries other lines and logs, and odd text that mustn't make anything panic. Press **Run** as you go, and **Check** whenever you like: each goal ticks off on its own. Press **Reset** to go back to the starting files.

## Hint

`parse_time` is easiest with a helper that gives an `Option`: split twice with `?`, check each part's `.len()` and number (`"+9".parse()` gives `Ok(9)`, so refuse a part that `.starts_with('+')`), then `.ok_or` turns its `None` into `BadTime`.

## Check

Six goals. A compiler error fails them all with its message. A missing piece gets "define …", "write …" or "change parse_line's first line …" (and `parse_line` must call `.ok_or`); other names or first lines get the keep message. Variants are compared with `matches!` (Rust's true-or-false test of whether a value fits a pattern) and, for their text, with `==`.

- **parse_time reads good times and refuses bad ones:** `09:15:02`, `23:59:59`, `00:00:00` and `12:30:45` give `Ok` of 9, 23, 0 and 12; `99:00:00`, `24:00:00`, `12:60:00`, `12:00:60`, `9:15`, `ab:cd:ef`, the empty text, `12:00:00:00`, `12-00-00`, `9:15:02`, `09:5:02`, `+9:15:02` and `09:5:002` give `BadTime` of the text.
- **parse_line gives the right error for each bad line:** `TooFewParts` for the empty text, `09:15:02` and `09:15:02 WARN`; `BadTime` of `25:00:00`, `9:15`, `ab:cd:ef` and `25:00:00 DEBUG x: y` (the time is read before the level); `UnknownLevel` of `DEBUG`, `warn` and `NOTICE`; `NoMessage` for a line with no `: `, one with `:upstream`, and `09:15:02 WARN nginx`.
- **good lines still parse, with their hour:** three lines give their time, hour (9, 23, 0), level, source and message (`disk: full` keeps its own `: `).
- **describe says what went wrong:** `TooFewParts`, `BadTime("7:5")`, `UnknownLevel("TRACE")` and `NoMessage` give their four texts.
- **the report lists the skipped lines:** the 14 lines above, then a copy whose `main` is swapped for one calling `report` with a 10-line log (a spaces-only line and an empty line among them, both bad times, an unknown level, too few parts and no message, and a message holding `: `), a line `=====`, then a one-line log with nothing skipped (`Skipped lines: 0`). Output typed in gets "don't type the output in".
- **nothing panics, whatever the text:** `parse_line` of 18 odd lines (empty, spaces, a tab, `é`, `09:15`, `:`, `::`, two parts, no message, two spaces, `ééééééééé WARN x: y`, `09:1é:00 INFO a: b`, multi-byte source and message, Japanese text, an empty message, a leading space, `0é:5:02 INFO a: b` and `09:1é:0 INFO a: b`, whose times are 8 bytes long with an `é` across a two-byte slice), each in `catch_unwind`, must not panic, nor `parse_time` of each one's first word; nor may `count_levels`, `count_sources` and `skipped_lines` on a log of them.

It draws on: Panics and recoverable errors, Result, Turning text into numbers, The ? operator, From Option to Result, Your own error type, and unwrap and expect: a promise. Measured with cargo 1.90: the starter's output (the two tables, after a warning that `time` and `message` are never read), the solution's 14 lines, the E0308 message at each `if let Some(entry) = parse_line(line)` once the type changes, and the Example's output and warning.
