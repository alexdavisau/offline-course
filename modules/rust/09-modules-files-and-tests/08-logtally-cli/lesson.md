+++
key = "logtally-cli"
work_area = "editor"
editable = ["src/main.rs", "Cargo.toml", "sample.log"]
needs_setup = "get-set-up"
project = true
builds_on = ["modules", "unit-tests", "reading-files", "command-line-args", "exit-codes"]

[check]
type = "criteria"

[[check.items]]
name = "parse and report are modules"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "modules"]
timeout_secs = 20

[[check.items]]
name = "your tests pass and catch broken parsers"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "tests"]
timeout_secs = 20

[[check.items]]
name = "the text report for the file named"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "text"]
timeout_secs = 20

[[check.items]]
name = "with --csv, the CSV report"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "csv"]
timeout_secs = 20

[[check.items]]
name = "no file: usage and exit code 2"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "usage"]
timeout_secs = 20

[[check.items]]
name = "an unknown option: usage and exit code 2"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "option"]
timeout_secs = 20

[[check.items]]
name = "a missing file: message and exit code 1"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "missing"]
timeout_secs = 20

[[check.items]]
name = "the sample's report printed exactly"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "sample"]
timeout_secs = 20

[run]
cmd = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--config", "profile.dev.debug=0", "--", "sample.log"]
timeout_secs = 30
+++
# Project: logtally on the command line

## Concept

This is the chapter's project, and the course's last. There's no new idea in it: you'll use modules, tests, files, arguments and exit codes to make logtally a real command-line program, `logtally <file> [--csv]`.

The starting file carries the code from **Project: rewrite the summary with iterators**, all at the top level. Its sample log is now in `sample.log`, next to `Cargo.toml`.

On a real computer you'd give each module its own file: `mod parse;` in `src/main.rs`, with the code in `src/parse.rs`. Here the editor shows only `src/main.rs`, so the modules stay in it.

`cargo build` leaves the program in `target/debug/logtally` (`logtally.exe` on Windows), which a terminal runs like any other.

Once it's done, **Run** shows a warning that `Entry`'s fields `time`, `hour` and `message` are never read: the report doesn't need them. A warning never stops a program.

## Example

One step of the pattern, on a different program: an option checked, with exit code 2 for one it doesn't know.

```rust
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut loud = false;
    if args.len() == 2 {
        if args[1] == "--loud" {
            loud = true;
        } else {
            eprintln!("usage: hello [--loud]");
            std::process::exit(2);
        }
    }
    if loud {
        println!("HELLO!");
    } else {
        println!("hello");
    }
}
```

With no arguments it prints `hello`; with `--loud`, `HELLO!`; with `--quiet`, `usage: hello [--loud]` on standard error, and exit code 2.

Press **Run** to see your own program's report of `sample.log` as you go.

## Try it

Three jobs.

**Modules.** Sort the code into two modules. `mod parse` holds `Level`, `Entry`, `ParseError` (with their `Display`), `parse_level`, the time helpers (`two_digits`, `read_time`, `parse_time`) and `parse_line`. `mod report` holds the rest: `count_levels`, `count_sources`, `table`, `skipped_lines`, `Output`, `Text`, `Csv` and `render`. Give `pub` to what other code uses, `Entry`'s fields too.

**main.** Read the arguments, then:

| Arguments | What happens | Exit code |
| --- | --- | --- |
| `sample.log` | the text report of that file | 0 |
| `sample.log --csv` | the CSV report | 0 |
| none, or more than two | `usage: logtally <file> [--csv]` on standard error | 2 |
| anything but `--csv` after the file | the same usage line | 2 |
| `nowhere.log`, a file it can't read | `logtally: can't read nowhere.log: ` and the error, on standard error | 1 |

**Tests.** Write `#[cfg(test)] mod tests` with at least three tests of `parse::parse_line`: a good line (check what it gives), a line with an unknown level, and a line with too few parts.

**Run** gives your program `sample.log`, so it prints:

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

**Run** doesn't run your tests: **Check** does, and names any that fail. The check also gives your program other files, and breaks `parse_line` on purpose to see whether your tests notice. Each goal ticks off on its own. Press **Reset** to go back to the starting files.

## Hint

A `use` at the top of the file doesn't reach into a module: give each module its own `use` lines (`use std::fmt;` in `parse`, `use std::collections::HashMap;` in `report`), and in `report`, `use super::parse::parse_line;`. In your tests, `Level` can't be compared with `assert_eq!` (it derives nothing): check it with `assert!(matches!(…))`.

## Check

Eight goals. A compiler error fails them all with its message; another name or first line gets the keep message naming them. The tests compare levels and errors with `matches!`, so `Level` needs no derived traits (the starter, like the earlier projects' solutions, derives none).

- **parse and report are modules:** `mod parse` and `mod report` must be there. Hidden tests, filtered to `trainer_check` so the learner's own don't run with them, call `parse::parse_line("23:59:58 ERROR backup: disk: full")` and check every field (time, hour 23, level, source, the message keeping its `: `), check that `09:15:02`, `09:15:02 NOTICE app: x`, `24:00:00 INFO app: x` and `09:15:02 INFO app x` give `TooFewParts`, `UnknownLevel`, `BadTime` and `NoMessage`, then call `report::render(&report::Text, log)` and `report::render(&report::Csv, log)` on another log (below), from outside both modules, so anything left private doesn't compile.
- **your tests pass and catch broken parsers:** at least three `#[test]`, all of which run and pass (a failing one is named with its panic line and `left`/`right`). Then `fn parse_line(` is swapped, on its own line, for a broken parser that calls the learner's (renamed `trainer_real_parse_line`), and at least one test must fail on each: every field of a good line changed (level moved round, `x` added to the text fields, hour plus 1), an unknown level accepted as `Ok`, too few parts accepted as `Ok`. A test that only checks that a good line parses, or `assert!(true)`, fails here.
- **the text report for the file named:** a log the check writes in its scratch folder, named as the first argument, must print its report exactly: `ERROR 1`, `INFO 3`; `auth 3`, `mail 1`; `Skipped lines: 4` with `line 5: unknown level TRACE`, `line 6: bad time 8:05:00`, `line 7: no ": " before the message` and `line 9: too few parts` (line 3 is blank). A program that prints the sample's report whatever the file gets "read the file named on the command line, args[1] …".
- **with --csv, the CSV report:** the same file with `--csv`: `section,name,count`, `level,ERROR,1`, `level,INFO,3`, `source,auth,3`, `source,mail,1`.
- **no file: usage and exit code 2:** no arguments must print the usage line on standard error, nothing on standard output, and exit with 2.
- **an unknown option: usage and exit code 2:** the same for `sample.log --json`, `sample.log csv` and `sample.log --csv x` (more than two arguments).
- **a missing file: message and exit code 1:** a path in the scratch folder that doesn't exist must print a line starting `logtally: can't read <path>:`, then a space and the error, on standard error (only that start is compared: the error's words differ between systems; messages show the scratch path as `<file>`, and say so when the error or the space after the colon is missing), nothing on standard output, and exit with 1.
- **the sample's report printed exactly:** with `sample.log`, the fifteen lines above.

A panic in any of the error cases gets "print a message with eprintln! and end it with std::process::exit instead"; a message printed with `println!` gets "should go to standard error". It draws on: Modules, Writing tests, Reading a file, Command-line arguments, and Exit codes and stderr. The starter is **Project: rewrite the summary with iterators**'s solution with `const LOG` moved into `sample.log` (same lines), its stretch `count_hours` left out, and `main` emptied; its `Output` trait has a third method, `footer`, defaulting to no lines, which `Text` uses for the skipped part. In the solution, `two_digits` and `read_time` stay private to `parse`. Measured with cargo 1.90: the Example's three runs; the solution's report of `sample.log`, its CSV, its usage line with exit code 2 for no arguments and for `--json`, and `logtally: can't read nope.log: No such file or directory (os error 2)` with exit code 1; its three tests pass; `cargo build` (no target folder set) leaves `target/debug/logtally`, which printed the CSV when run with `sample.log --csv` (the Windows name `logtally.exe` is not measured here); the solution's **Run** warns "fields `time`, `hour`, and `message` are never read". A private `Output` with a `pub fn render<O: Output>` is only a warning (`private_bounds`: "trait `report::Output` is more private than the item `render`"), not an error.
