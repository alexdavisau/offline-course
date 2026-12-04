+++
key = "reading-files"
work_area = "editor"
editable = ["src/main.rs", "Cargo.toml", "notes.txt"]
needs_setup = "get-set-up"

[check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR"]
timeout_secs = 60

[run]
cmd = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--config", "profile.dev.debug=0"]
timeout_secs = 30
+++
# Reading a file

## Concept

`std::fs::read_to_string(path)` reads a whole file into a `String`. Reading can fail (the file may be missing, or not yours to read), so it gives a `Result<String, std::io::Error>`: `Ok` with the text, or `Err` with an **I/O error** (I/O is short for input and output).

```rust
match std::fs::read_to_string("menu.txt") {
    Ok(text) => println!("{} bytes", text.len()),
    Err(error) => println!("no menu: {error}"),
}
```

`{}` shows the error in words. The words come from the computer's operating system, so they differ between systems. On Linux a missing file gives:

```
No such file or directory (os error 2)
```

A path with no folder in it, such as `menu.txt`, is looked for in the folder the program runs in. For **Run**, that's your project's folder, where `Cargo.toml` is.

## Example

```rust
fn main() {
    let path = "recipe.txt";
    match std::fs::read_to_string(path) {
        Ok(text) => println!("{path}: {} steps", text.lines().count()),
        Err(error) => println!("no recipe: {error}"),
    }
}
```

With a three-line `recipe.txt` next to `Cargo.toml`, the output is:

```
recipe.txt: 3 steps
```

With no `recipe.txt`, on Linux:

```
no recipe: No such file or directory (os error 2)
```

Press **Run** to see what your own program prints.

## Try it

Your project has a file `notes.txt` next to `Cargo.toml`, with a note on each line and some blank lines. In `main`, read the file at `path`, then:

- when it's read, print the path, ` has `, the number of notes (from `count_notes`) and ` notes`;
- when it can't be read, print `can't read `, the path, `: ` and the error, shown with `{}`.

**Run** shows:

```
notes.txt has 4 notes
```

Change `path` to `"todo.txt"`, a file that isn't there, and **Run** again to see your message. The check tries other files, and a missing one. Press **Check** when you're done. Press **Reset** to go back to the starting files.

## Hint

Use `path` in both messages, not the text `notes.txt`: the check gives `path` other values.

## Check

`read_to_string` must be in the code (else "read the file with std::fs::read_to_string(path) …"). `let path` is set three times with `set_let` (else "keep the line `let path = "notes.txt";` …"): to `"notes.txt"`, the working copy's file, which must give exactly `notes.txt has 4 notes`; to a file the check writes in its scratch folder with two notes and two blank lines, which must give `<that path> has 2 notes`; and to a path in the scratch folder that doesn't exist, which must print one line starting `can't read <that path>:`, then a space and the error (messages show the scratch path as `<path>`, and say so when the error or the space is missing). Only that start is compared, as the error's own words differ between systems; an error shown with `{:?}` (starting `Os {`) gets "show the error with {}". A typed-in line fails the other file; `.unwrap()` panics on the missing one. Measured with cargo 1.90 on Linux: the Example's two outputs; the solution prints `notes.txt has 4 notes`; with `todo.txt` it prints `can't read todo.txt: No such file or directory (os error 2)`; a folder gives `Is a directory (os error 21)`; `{error:?}` prints `Os { code: 2, kind: NotFound, message: "No such file or directory" }`.
