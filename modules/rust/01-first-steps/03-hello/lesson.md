+++
key = "hello"
work_area = "editor"
editable = ["src/main.rs", "Cargo.toml"]
needs_setup = "get-set-up"

[check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR"]
timeout_secs = 60

[run]
cmd = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--config", "profile.dev.debug=0"]
timeout_secs = 30
+++
# fn main and println!

## Concept

A Rust project has two files to start with. `Cargo.toml` names the project for cargo. `src/main.rs` holds the code.

A Rust program starts in `fn main`. Its lines go between the braces, `{` and `}`, and run from top to bottom:

```rust
fn main() {
    println!("Hi there");
}
```

`println!` shows text on a line of its own. The text goes in double quotes inside the brackets. The `!` says `println!` is a **macro**: a piece of Rust that writes more code for you when it compiles. For now, just remember to type the `!`.

Each instruction, called a **statement**, ends with a semicolon, `;`. A line starting with `//` is a **comment**: a note for people, which the compiler skips.

## Example

```rust
fn main() {
    println!("Good morning");
    println!("The kettle is on");
}
```

Output:

```
Good morning
The kettle is on
```

Copy it into the editor and press **Run** to see it for yourself. The first **Run** takes a few seconds while cargo compiles.

## Try it

`src/main.rs` holds an empty `fn main`. Make it print exactly these two lines:

```
Rust checks before it runs
Ferris is the Rust crab
```

Press **Run** to see what it prints, then press **Check**. Press **Reset** to go back to the starting files.

## Hint

Each line needs its own `println!`, and each `println!` ends with `;`. A missing `;` between two of them stops the compile.

## Check

`src/main.rs` must compile and print exactly the two lines, with the same capitals and spaces (spaces at the ends of lines are ignored), and nothing else. If the output is wrong and the code uses `print!`, the check adds that `print!` doesn't end the line.
