+++
key = "display"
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
# Display

## Concept

`{}` shows only types with the trait **`Display`**, from the standard library's `fmt` (formatting) module. After `use std::fmt;`, implement it with its one method, `fmt`:

```rust
impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}
```

`f` is where the text goes. **`write!`** works like `format!`, but writes into `f` and gives the `fmt::Result` that `fmt` must return, so it's the last line, with no `;`.

Then `{}`, `{p}` and `format!` show a `Point`, and `.to_string()` gives a `String` of it.

A width such as `{:<8}` is ignored by `write!`. To keep widths working, give the finished text to `f.pad("…")` in place of `write!`, or call `.to_string()` first and use the width on that.

## Example

```rust
use std::fmt;

enum Light {
    Red,
    Amber,
    Green,
}

impl fmt::Display for Light {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Light::Red => write!(f, "red"),
            Light::Amber => write!(f, "amber"),
            Light::Green => write!(f, "green"),
        }
    }
}

fn main() {
    let now = Light::Amber;
    println!("the light is {now}");
    let text = Light::Red.to_string();
    println!("{} letters", text.len());
    println!("[{:<6}]", Light::Green);
    println!("[{:<6}]", Light::Green.to_string());
}
```

Output:

```
the light is amber
3 letters
[green]
[green ]
```

The width is lost with `write!`, and kept on the `String`. Press **Run** to see it for yourself.

## Try it

`src/main.rs` has an enum `Distance`. Below it, write `impl fmt::Display for Distance`, so that:

- `Distance::Unknown` shows as `unknown`;
- `Distance::Metres(350)` shows as `350 m`;
- `Distance::Kilometres(12)` shows as `12 km`.

Each number is the one the variant holds. `main` already shows three distances, so **Run** shows:

```
walk: 350 m
drive: 12 km
swim: unknown
```

The check also shows other distances. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

`match self`, with a pattern that names the number a variant holds, as in `Distance::Metres(m) =>`; then `m` can go in `write!`'s text.

## Check

`Display for Distance` must be there (else "write impl fmt::Display for Distance …"), and `src/main.rs` must print exactly the three lines. Hidden tests then call `.to_string()` and `format!("[{}]", …)` on `Metres(0)`, `Metres(999)`, `Kilometres(1)`, `Kilometres(42)` and `Unknown`. A changed enum gets the keep message. Widths aren't tested, so `write!` and `f.pad` both pass. Measured with cargo 1.90: the Example's four lines (`[green]` from `{:<6}` with `write!`, `[green ]` on the `String`); with `f.pad("green")` in `fmt`, `[{:<6}]` gives `[green ]` and `[{:>6}]` on `red` gives `[   red]`; a `Point`'s `write!` as in the Concept prints `(3, -4)` for both `{p}` and `.to_string()`; the solution's three lines.
