+++
key = "parse-a-log-line"
work_area = "editor"
editable = ["src/main.rs", "Cargo.toml"]
needs_setup = "get-set-up"
project = true
builds_on = ["structs", "methods", "enums", "match", "option", "if-let"]

[check]
type = "criteria"

[[check.items]]
name = "parse_level reads the three levels"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "levels"]
timeout_secs = 20

[[check.items]]
name = "parse_line fills in every field of a good line"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "fields"]
timeout_secs = 20

[[check.items]]
name = "parse_line gives None for a bad line"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "bad"]
timeout_secs = 20

[[check.items]]
name = "summary shows an entry on one line"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "summary"]
timeout_secs = 20

[[check.items]]
name = "the sample log printed exactly"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "output"]
timeout_secs = 20

[run]
cmd = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"']
timeout_secs = 30
+++
# Project: parse a log line

## Concept

This is the chapter's project. There's no new idea in it: you'll use structs, enums, `match`, `Option` and `if let` to turn each line of a server's log into an **entry**, a struct with one field per part of the line.

It's the start of **logtally**, a log summariser this course builds a piece at a time: the next chapters read many lines and count these entries, by level and by source. So the package in `Cargo.toml` is called `logtally`.

A log line here has four parts: a time, a level, the program that wrote it (its **source**), then `: ` and the message.

## Example

One step of the pattern, on different data: one `split_once`, with a line that has no space skipped.

```rust
fn main() {
    let line = "2026-12-04 sunny";
    if let Some((date, weather)) = line.split_once(' ') {
        println!("{weather} on {date}");
    } else {
        println!("skipped: {line}");
    }
}
```

Output:

```
sunny on 2026-12-04
```

Press **Run** to see it for yourself.

## Try it

A line of the log looks like this:

```
09:15:02 WARN nginx: upstream timed out
```

Above `report`, write these five pieces, starting with these lines:

```rust
enum Level {
struct Entry {
fn parse_level(word: &str) -> Option<Level> {
fn parse_line(line: &str) -> Option<Entry> {
fn summary(&self) -> String {
```

- `Level` has the variants `Info`, `Warn` and `Error`.
- `Entry` has the fields `time`, `source` and `message`, each a `String`, and `level`, a `Level`.
- `parse_level` turns `INFO`, `WARN` or `ERROR`, in capitals, into that level, and any other word into `None`.
- `parse_line` gives the entry for a line, or `None` for a line with too few parts, an unknown level or no `: `.
- `summary` is a method, in `impl Entry`. For the entry of the line above, it gives:

```
[WARN] nginx at 09:15:02: upstream timed out
```

Then fill in `report`: it prints the line's summary, or `skipped: ` and the line when `parse_line` gives `None`. `main` calls it for each line of a sample log, so **Run** must print exactly:

```
[WARN] nginx at 09:15:02: upstream timed out
[INFO] cron at 09:15:07: nightly backup started
[ERROR] db at 09:16:30: connection refused
skipped: 09:17:00 DEBUG app: cache warmed
skipped: 09:18:12 INFO
skipped: 09:19:45 WARN disk almost full
```

The check also tries other lines. Press **Run** as you go, and **Check** whenever you like: each goal ticks off on its own. Press **Reset** to go back to the starting files.

## Hint

Take the line apart one `split_once` at a time: the time, before the first space; the level, before the next space; then the source and the message, either side of `: `. Each step can give `None`, so nest them with `if let` or `match`.

## Check

Five goals. A compiler error fails them all with its message. A missing piece gets "define …" or "write …"; another first line, or other names for the enum's variants or the struct's fields, gets the keep message naming them. The tests compare levels with `matches!` (Rust's true-or-false test of whether a value fits a pattern), so `Level` needs no derived traits.

- **parse_level reads the three levels:** `INFO`, `WARN` and `ERROR` give `Some` of their variant; `Warn`, `DEBUG`, `NOTICE` and the empty text give `None`.
- **parse_line fills in every field of a good line:** `09:15:02 WARN nginx: upstream timed out`, `23:59:59 INFO backup: done` and `00:00:01 ERROR db: disk: full` (the message keeps its own `: `) give their time, level, source and message.
- **parse_line gives None for a bad line:** the empty text, `09:15:02`, `09:15:02 WARN`, `09:15:02 NOTICE nginx: x`, `09:15:02 warn nginx: x`, `09:15:02 WARN nginx upstream timed out` and `09:15:02 WARN nginx:upstream` give `None`.
- **summary shows an entry on one line:** entries built by their fields, one per level, give `[INFO] backup at 23:59:59: done`, `[WARN] disk at 08:00:00: 91% full` and `[ERROR] mail at 12:30:45: queue stuck`.
- **the sample log printed exactly:** the six lines above, and then a copy whose `main` is swapped for one calling `report` with four other lines (an `ERROR` line, a line with no `: `, an unknown level, and a message holding `: `) must print their four lines, so a typed-in `main` fails. The swap needs `fn main()` kept.

It draws on: Structs, Methods, Enums, match, Option: a value or none, and if let. Measured with cargo 1.90: the Example's output and the solution's six lines.
