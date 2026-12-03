# Rust course: notes for authors and reviewers

The app doesn't read this file (AUTHORING section 1). It says what the course needs on a learner's computer and how its checks work.

## What a learner needs

- **The local app.** Every editor lesson builds and runs Rust with `cargo`, which a server never does (AUTHORING section 8.3). On a server or a phone the course shows its text, and its answer lessons work; the editor lessons say to use the local app.
- **Rust's `cargo`, version 1.70 or later**, on the `PATH` the app starts with. The first lesson, **Install Rust** (key `get-set-up`), teaches the install for each system and checks `cargo --version`; every later editor lesson names it in `needs_setup`. Only 1.90 has been tried.
  - **macOS:** install with Homebrew (`brew install rust`). An app opened from Finder gets a fixed `PATH` (`packaging/Info.plist`) that holds `/opt/homebrew/bin` but not `~/.cargo/bin`, so a rustup install isn't found unless the app is started from a terminal.
  - **Windows:** rustup (`winget install Rustlang.Rustup`), which also needs Microsoft's C++ build tools.
  - **Linux:** the distribution's `cargo` package if it's 1.70 or later, else rustup.
- **No crates, no network.** Every lesson uses the standard library only, and every `cargo` command runs `--offline`.
- **Disk:** about 50 MB of build output for the whole course, in `<app data>/work/<learner>/rust/.rust-target`.

## How the checks work

Checks are Rust, as the Lua course's are Lua: the only program a learner needs is the one the course teaches.

- **Every editor lesson** has `editable = ["src/main.rs", "Cargo.toml"]` and these two tables, word for word:

  ```toml
  [check]
  type = "command"
  run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR"]
  timeout_secs = 60

  [run]
  cmd = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"']
  timeout_secs = 30
  ```

  A project's goals use the same `run` with the goal's name added after `$LESSON_DIR`, and `timeout_secs = 20`.
- **One build folder per learner.** `--config build.target-dir="../.rust-target"` puts cargo's output next to the working copies (`<app data>/work/<learner>/rust/.rust-target`), shared by every lesson, so the course compiles its helpers once and nothing is written into a working copy but the `Cargo.lock` that **Run** makes. In `trainer validate` it is `$TMPDIR/.rust-target`. The app drops `CARGO_TARGET_DIR` from the environment, so a learner's own setting doesn't move it.
- **`_lib/checkkit`** is a std-only crate. Its program (`src/main.rs`) copies the lesson's `check.rs` into a crate under `.rust-target/trainer/checks/`, builds it against the library and runs it with the goal as its first argument. `Cargo.lock` is shipped (version 3) so cargo never writes into the module folder.
- **`check.rs`** in each lesson folder is a Rust program (`fn main`) using `checkkit::*`:
  - `Lesson::open()` reads the learner's `src/main.rs`.
  - `lesson.run_main()` / `lesson.run(&variant)` builds and runs a copy in a scratch crate under `.rust-target/trainer/work/`, stopping it after 4 s. A compiler error, a panic or an endless loop is reported in plain words and gives `None`.
  - `expect_lines(&ran, &[...], "for the starting values")` compares the output line by line.
  - `set_let(&src, "name", "value")` gives `let name = …;` another value, so a check can tell worked-out output from typed-in output.
  - `has_code(&src, ".clone()")` looks for code outside comments and strings.
  - `lesson.test(&src, TESTS, "filter")` adds hidden `#[test]` functions in a module `trainer_check` (with `use super::*;`) and runs them for at most 6 s. Tests report with `check_eq`, `check_close` or `fail`, never `assert!`.
  - `goal()` is the project goal's name.
- **A compiler error** reads: "your code doesn't compile yet. The first error is on line 4: cannot assign twice to immutable variable `x` (E0384). Press Run to see the compiler's full message". An error in the check's own hidden code (a function renamed) reads "your code compiles, but the check couldn't use it: …", with `lesson.keep_hint`.
- **Edition 2021**, in every `Cargo.toml` and scratch crate.

## Testing

```sh
TMPDIR=/srv/build/rust-tmp trainer validate modules/rust
W=$(mktemp -d) && cp -R modules/rust/<chapter>/<lesson>/{src,Cargo.toml} "$W/" && trainer check modules/rust <key> --work "$W"
```

`cargo test --offline --manifest-path modules/rust/_lib/checkkit/Cargo.toml` runs the helper's own tests.
