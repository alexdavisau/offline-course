+++
key = "custom-errors"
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
# Your own error type

## Concept

A `String` error is only a message: the caller can print it, but can't easily tell one problem from another. Your own **error type** can: an `enum` with one variant for each thing that can go wrong, holding the data that explains it.

```rust
#[derive(Debug)]
enum TicketError {
    SoldOut,
    BadSeat(u32),
}
```

A function returns `Result<u32, TicketError>`, and fails with `Err(TicketError::SoldOut)` or `Err(TicketError::BadSeat(seat))`. `.ok_or(TicketError::SoldOut)` works too, with `?`. `#[derive(Debug)]` lets `{:?}` show the error, as `BadSeat(99)`.

The caller can `match` each variant and handle it its own way. For a message, give the enum a method that matches `self`:

```rust
impl TicketError {
    fn describe(&self) -> String {
        match self {
            TicketError::SoldOut => String::from("sold out"),
            TicketError::BadSeat(n) => format!("no seat {n}"),
        }
    }
}
```

## Example

```rust
#[derive(Debug)]
enum AgeError {
    Empty,
    NotANumber(String),
    TooOld(u32),
}

impl AgeError {
    fn describe(&self) -> String {
        match self {
            AgeError::Empty => String::from("no age given"),
            AgeError::NotANumber(text) => format!("{text} isn't a number"),
            AgeError::TooOld(age) => format!("{age} is too old"),
        }
    }
}

fn read_age(text: &str) -> Result<u32, AgeError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(AgeError::Empty);
    }
    let age: u32 = match text.parse() {
        Ok(n) => n,
        Err(_) => return Err(AgeError::NotANumber(text.to_string())),
    };
    if age > 130 {
        return Err(AgeError::TooOld(age));
    }
    Ok(age)
}

fn main() {
    println!("{:?}", read_age("42"));
    println!("{:?}", read_age("old"));
    println!("{:?}", read_age(" "));
    match read_age("200") {
        Ok(age) => println!("age {age}"),
        Err(e) => println!("error: {}", e.describe()),
    }
}
```

Output:

```
Ok(42)
Err(NotANumber("old"))
Err(Empty)
error: 200 is too old
```

`Err(_) => return …` gives up on the parse error and returns one of your own instead. Press **Run** to see it for yourself.

## Try it

A config file has lines such as `width=80`. Above `show`, write:

- `enum ConfigError`, with `#[derive(Debug)]`, and the variants `MissingEquals`, `UnknownKey(String)` and `BadNumber(String)`;
- in `impl ConfigError`, a method starting `fn describe(&self) -> String {`, giving `no = in the line`, `unknown key ` and the key (`unknown key colour`), or `bad number ` and the text (`bad number tall`);
- a function starting with this line:

```rust
fn parse_setting(line: &str) -> Result<(String, u32), ConfigError> {
```

`parse_setting` splits the line at its first `=` and trims both parts. Its key must be `width` or `height`, and its value a `u32`; it gives `Ok` of the key and the number. It checks in this order: no `=` gives `MissingEquals`; another key gives `UnknownKey` of the key; a value that isn't a number gives `BadNumber` of the value.

`show` and `main` are written, so **Run** shows:

```
Err(MissingEquals)
width set to 80
height set to 24
error: unknown key colour
error: bad number tall
error: no = in the line
```

The check also calls both with other lines and errors. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

`.ok_or(ConfigError::MissingEquals)?` deals with the `=`. For the key, `key != "width" && key != "height"` is `true` for every other key.

## Check

The enum, `describe` and `parse_setting` must be there (else "define …" or "write …"), and `src/main.rs` must print exactly the six lines (so `#[derive(Debug)]` is needed for the first). Hidden tests: `describe` of `MissingEquals`, `UnknownKey("speed")` and `BadNumber("12px")` gives `no = in the line`, `unknown key speed` and `bad number 12px`. `parse_setting` of `width=80`, ` height = 24 ` and `width=0` gives `Ok` of (`width`, 80), (`height`, 24) and (`width`, 0); of `width`, the empty text and `height 24` gives `MissingEquals` (`matches!`, Rust's true-or-false test of whether a value fits a pattern); of `colour=red`, `Width=80`, ` depth = 3 ` and `size=big` gives `UnknownKey` of `colour`, `Width`, `depth` and `size` (the key comes before the number); of `height=tall`, `height=`, `width = -5` and `width=12px` gives `BadNumber` of `tall`, the empty text, `-5` and `12px`. Other names get the keep message. Measured with cargo 1.90: the Example's output and the solution's six lines; without `#[derive(Debug)]` the first `println!` is E0277 "`ConfigError` doesn't implement `Debug`". The Concept's `TicketError` was run too: `{:?}` shows `Err(BadSeat(99))` and `Err(SoldOut)` (from `.ok_or` with `?`), and `describe` gives `no seat 99` and `sold out`.
