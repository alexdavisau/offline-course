+++
key = "command-line-args"
work_area = "editor"
editable = ["src/main.rs", "Cargo.toml"]
needs_setup = "get-set-up"

[check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR"]
timeout_secs = 60

[run]
cmd = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--config", "profile.dev.debug=0", "--", "Ada", "Sydney"]
timeout_secs = 30
+++
# Command-line arguments

## Concept

A program can be given **command-line arguments**: words typed after its name when it's started, as in `greet Ada`. `std::env::args()` gives them, and `.collect()` gathers them into a `Vec`:

```rust
let args: Vec<String> = std::env::args().collect();
```

This does the same, naming the type with `::<…>` in place of the `let`:

```rust
let args = std::env::args().collect::<Vec<String>>();
```

`args[0]` is the program itself: the path of the program file cargo built. The arguments come after it, so `args.len()` is one more than their number. `args.get(1)` gives an `Option<&String>`, `None` when there's no first argument, where `args[1]` would panic.

With cargo, arguments go after `--`: `cargo run -- Ada` gives the program `Ada`. In this lesson **Run** does that for you, with two arguments.

## Example

```rust
fn main() {
    let args = std::env::args().collect::<Vec<String>>();
    println!("arguments: {}", args.len() - 1);
    match args.get(1) {
        Some(size) => println!("size: {size}"),
        None => println!("no size given"),
    }
}
```

With `cargo run -- large`:

```
arguments: 1
size: large
```

With no arguments:

```
arguments: 0
no size given
```

Press **Run** to see what your own program prints, with **Run**'s two arguments.

## Try it

Write `greet`, a program that says hello. Its first argument is a name, and its second, if there is one, a city:

| Arguments | Output |
| --- | --- |
| `Ada Sydney` | `Hello, Ada from Sydney!` |
| `Ada` | `Hello, Ada!` |
| none | `usage: greet <name> [city]` |

The last line is a **usage line**: it tells someone who gave no name how to call the program (`[city]`, in brackets, can be left out).

**Run** gives your program `Ada Sydney`, so it shows `Hello, Ada from Sydney!`. The check runs it with other arguments, and with none. Press **Check** when you're done. Press **Reset** to go back to the starting files.

## Hint

`args.get(2)` is `None` when there's no city, as `args.get(1)` is when there's no name: `match` on both.

## Check

`env::args` must be in the code (else "get the arguments with std::env::args() …"). The program runs five times with `run_with`, and each run must print exactly one line: `Ada Sydney` gives `Hello, Ada from Sydney!`; `Bo` gives `Hello, Bo!`; no arguments give `usage: greet <name> [city]`; `Zoë` and `Alice Springs` (one argument holding a space) give `Hello, Zoë from Alice Springs!`; `Kim Hobart` gives `Hello, Kim from Hobart!`. `args[1]` with no arguments panics; `args[0]` as the name prints the program's path. Measured with cargo 1.90: the Example's two outputs (and `arguments: 2`, `size: small` for `-- small extra`); `args[0]` was the full path of the program file (ending `target/debug/ex6`), the file in cargo's target folder; the solution's outputs for `Ada Sydney`, `Ada`, none and `Zoë "Alice Springs"`.
