# Rust course: notes for authors and reviewers

The app doesn't read this file (AUTHORING section 1). It says what the course needs on a learner's computer and how its checks work.

## What a learner needs

- **The local app.** Every editor lesson builds and runs Rust with `cargo`, which a server never does (AUTHORING section 8.3). On a server or a phone the course shows its text, and its answer lessons work; the editor lessons say to use the local app.
- **Rust's `cargo`, version 1.70 or later**, on the `PATH` the app starts with. The first lesson, **Install Rust** (key `get-set-up`), teaches the install for each system and checks `cargo --version`; every later editor lesson names it in `needs_setup`. Only 1.90 has been tried.
  - **macOS:** install with Homebrew (`brew install rust`). An app opened from Finder gets a fixed `PATH` (`packaging/Info.plist`) that holds `/opt/homebrew/bin` but not `~/.cargo/bin`, so a rustup install isn't found unless the app is started from a terminal.
  - **Windows:** rustup (`winget install Rustlang.Rustup`), and Microsoft's C++ build tools for the linker (`link.exe`), which winget may skip: the install lesson gives the `winget install Microsoft.VisualStudio.2022.BuildTools` command with the C++ workload. Without them `cargo --version` passes but every build fails.
  - **Linux:** the distribution's `cargo` package if it's 1.70 or later, else rustup, which needs a C linker (`build-essential`, `gcc` or `base-devel`) and a log-out and back in before an app started from the desktop sees `~/.cargo/bin`.
- **No linker:** a Check whose build fails with `linker ... not found` (or `linking with link.exe failed`) says "Rust can't find a linker on this computer: go back to Install Rust and follow its steps for your system", not that the learner's code is wrong (`checkkit::linker_problem`).
- **No crates, no network.** Every lesson uses the standard library only, and every `cargo` command runs `--offline`.
- **Disk:** about 75 MB of build output after a Check of every editor lesson, and about 95 MB once each lesson has been **Run** too, in `<app data>/work/<learner>/rust/.rust-target` (measured with cargo 1.90 on Linux: 72 MB and 92 MB). The crates a Check builds use `[profile.dev]` with `debug = 0` and `incremental = false` (`checkkit::PROFILE`, and the same in `_lib/checkkit/Cargo.toml`); with cargo's defaults the same Checks left 563 MB.

## How the checks work

Checks are Rust, as the Lua course's are Lua: the only program a learner needs is the one the course teaches.

- **Every editor lesson** has `editable = ["src/main.rs", "Cargo.toml"]` and these two tables, word for word:

  ```toml
  [check]
  type = "command"
  run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR"]
  timeout_secs = 60

  [run]
  cmd = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--config", "profile.dev.debug=0"]
  timeout_secs = 30
  ```

  A project's goals use the same `run` with the goal's name added after `$LESSON_DIR`, and `timeout_secs = 20`.

  Two lessons change only the end of `cmd`: one whose program reads command-line arguments adds `"--"` and the arguments (`"--", "sample.log"`), and **Writing tests** runs `cargo test` in place of `cargo run`. A lesson whose program reads a data file lists it in `editable` after `src/main.rs` and `Cargo.toml`, so it's copied into the working copy; the editor shows only `src/main.rs`.
- **One build folder per learner.** `--config build.target-dir="../.rust-target"` puts cargo's output next to the working copies (`<app data>/work/<learner>/rust/.rust-target`), shared by every lesson, so the course compiles its helpers once and nothing is written into a working copy but the `Cargo.lock` that **Run** makes. In `trainer validate` it is `$TMPDIR/.rust-target`. The app drops `CARGO_TARGET_DIR` from the environment, so a learner's own setting doesn't move it.
- **`_lib/checkkit`** is a std-only crate. Its program (`src/main.rs`) copies the lesson's `check.rs` into a crate under `.rust-target/trainer/checks/`, builds it against the library and runs it with the goal as its first argument. `Cargo.lock` is shipped (version 3) so cargo never writes into the module folder.
- **`check.rs`** in each lesson folder is a Rust program (`fn main`) using `checkkit::*`:
  - `Lesson::open()` reads the learner's `src/main.rs`.
  - `lesson.run_main()` / `lesson.run(&variant)` builds and runs a copy in a scratch crate under `.rust-target/trainer/work/`, stopping it after 4 s, or as soon as it has printed more than 1 MB (`OUTPUT_CAP`: the pipe is read to its end, so an endless `println!` loop is reported as "printed more than 1 MB: is there a loop that never ends?", never as a broken-pipe panic). A compiler error, a panic or an endless loop is reported in plain words and gives `None`.
  - `expect_lines(&ran, &[...], "for the starting values")` compares the output line by line.
  - `set_let(&src, "name", "value")` gives `let name = …;` another value, so a check can tell worked-out output from typed-in output.
  - `has_code(&src, ".clone()")` looks for code outside comments and strings.
  - `lesson.test(&src, TESTS, "filter")` adds hidden `#[test]` functions in a module `trainer_check` (with `use super::*;`) and runs them for at most 6 s. Tests report with `check_eq`, `check_close` or `fail`, never `assert!`.
  - `goal()` is the project goal's name.
  - `lesson.run_with(&src, &["sample.log"])` and `lesson.run_raw_with(…)` give the program command-line arguments; `ran.code` is its exit code, and `run_raw_with` doesn't count a non-zero one as a failure, so a check can test `std::process::exit(2)` and `eprintln!`.
  - `lesson.scratch_file("other.log", text)` writes a data file in the lesson's scratch folder (under `.rust-target`, never the working copy) and gives its full path, to pass as an argument.
  - `lesson.run_tests(&src, &[])` builds the learner's file with `cargo test` and runs the learner's own `#[test]` functions; `test_results(&ran.stdout)` lists (name, passed) and `test_panic(&ran.stdout, name)` says why one failed. Hidden tests from `lesson.test` live in the module `trainer_check`: in a lesson where the learner writes tests too, pass the filter `"trainer_check"` so the learner's failing test isn't reported as a panic in the check's calls.
  - `swap_main(&src, NEW_MAIN)` renames the learner's `fn main()` (on its own line, so line numbers stay) and adds another `main`, so a check can call the learner's functions with other data.
- **One Check of a lesson at a time.** The launcher takes a lock file, `.rust-target/trainer/locks/check-<lesson>.lock`, made with `create_new` before it touches the lesson's scratch crates and removed when the check ends, so two Checks of one lesson (two windows) take turns instead of sharing scratch crates. A second Check waits up to 45 s; a lock older than 90 s is left from a stopped Check (the app stops one after 60 s) and is cleared. Only one waiter clears it: the clearing is done while holding a guard file, `check-<lesson>.clearing`, and the lock is checked again under it, so a second waiter that saw the same stale lock can't remove the first one's new lock.
- The hidden tests' program is found from cargo's `Executable unittests src/main.rs (<path>)` line, reading from the first ` (` to the last `)`, so a data folder such as `C:\Users\Alex (Work)` works.
- **A compiler error** reads: "your code doesn't compile yet. The first error is on line 4: cannot assign twice to immutable variable `x` (E0384). Press Run to see the compiler's full message". An error in the check's own hidden code (a function renamed) reads "your code compiles, but the check couldn't use it: …", with `lesson.keep_hint`.
- **Edition 2021**, in every `Cargo.toml` and scratch crate.

## Testing

```sh
TMPDIR=/srv/build/rust-tmp trainer validate modules/rust
W=$(mktemp -d) && cp -R modules/rust/<chapter>/<lesson>/{src,Cargo.toml} "$W/" && trainer check modules/rust <key> --work "$W"
```

`cargo test --offline --manifest-path modules/rust/_lib/checkkit/Cargo.toml` runs the helper's own tests.
