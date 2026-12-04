+++
key = "exit-codes"
work_area = "editor"
editable = ["src/main.rs", "Cargo.toml"]
needs_setup = "get-set-up"

[check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR"]
timeout_secs = 60

[run]
cmd = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--config", "profile.dev.debug=0", "--", "4000", "3"]
timeout_secs = 30
+++
# Exit codes and stderr

## Concept

A program has two output streams: **standard output**, where `println!` writes results, and **standard error**, where `eprintln!` writes problems. Kept apart, results can be saved while problems still show.

A program ends with an **exit code**: 0 means it worked. `std::process::exit(2);` ends the program at once, with code 2. It never returns, so it can stand where a value is needed, such as a `match` arm. A panic ends with code 101.

Other codes are a habit, not a Rust rule, and programs differ. Common ones:

| Code | Meaning |
| --- | --- |
| 1 | it couldn't do its job, such as read a file |
| 2 | it was started wrongly, such as with an unknown option |

On Linux, `cat` ends with 1 for a file it can't read, and `grep` with 2 for an option it doesn't know.

## Example

```rust
fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: shout <word>");
        std::process::exit(2);
    }
    println!("{}!", args[1].to_uppercase());
}
```

With `cargo run -- hello`, it prints `HELLO!` and ends with code 0. With no arguments, it prints nothing on standard output, `usage: shout <word>` on standard error, and ends with code 2. **Run** shows standard error after the output, and says so when the exit code isn't 0.

## Try it

`src/main.rs` is `bill`: given a bill in cents and a number of people, it prints each share and what's left over. **Run** gives it `4000 3`, so it prints:

```
each pays 1333, 1 left over
```

Called wrongly, it panics. Make each mistake print a message on standard error and end with the right exit code instead:

| Arguments | Standard error | Exit code |
| --- | --- | --- |
| not exactly two | `usage: bill <cents> <people>` | 2 |
| `lots 3` | `bill: not a whole number: lots` | 1 |
| `4000 0` | the 0-people message below | 1 |

The 0-people message is:

```
bill: can't split a bill between 0 people
```

A value that isn't a whole number can be either argument: the message names it. Good arguments print the share, nothing on standard error, and end with 0.

**Run** always gives `4000 3`; the check runs it with each kind of mistake. Press **Check** when you're done. Press **Reset** to go back to the starting files.

## Hint

`whole_number` gives `None` for text that isn't a whole number: `match` on it, as you would for `.get(1)`, and call `std::process::exit` in the `None` arm.

## Check

The program runs eight times with `run_raw_with`, and each run's exit code, standard output and standard error are compared: `4000 3` gives `each pays 1333, 1 left over` and `2500 4` gives `each pays 625, 0 left over`, each with code 0 and nothing on standard error; no arguments, `4000` and `4000 3 5` give `usage: bill <cents> <people>` on standard error, nothing on standard output, code 2; `lots 3` and `900 three` give `bill: not a whole number: lots` (`three`) with code 1; `4000 0` gives `bill: can't split a bill between 0 people` with code 1. A panic (exit code 101: the starter's `args[1]` with no arguments, its `.unwrap()` on `None`, or dividing by 0) gets "print a message with eprintln! and end it with std::process::exit instead"; a message printed with `println!` gets "should go to standard error"; the right message with the wrong code names both codes. Measured with cargo 1.90 on Linux: the Example's two runs (stdout `HELLO!`, code 0; stderr `usage: shout <word>`, code 2); the solution's runs for every row; a panicking program ends with code 101; `cat` of a missing file ends with 1, and `grep --bogus` ends with 2 (GNU tools on Ubuntu; GNU `ls --bogus` also ended with 2, but macOS `ls` is unchecked, so the lesson names only `grep`). How **Run** shows a non-zero code ("The program ended with an error (exit code 2).") is from the app's `web/views/lesson.js`.
