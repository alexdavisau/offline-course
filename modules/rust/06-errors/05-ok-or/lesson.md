+++
key = "ok-or"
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
# From Option to Result

## Concept

`?` passes on a `Result`'s error, but `.split_once` gives an `Option`, and `None` holds no error to pass on. In a function returning `Result`, `?` on an `Option` doesn't compile.

**`.ok_or(err)`** turns an `Option` into a `Result`: `Some(v)` becomes `Ok(v)`, and `None` becomes `Err(err)`, with the error you give it. Then `?` works:

```rust
let (key, rest) = text
    .split_once(':')
    .ok_or(String::from("no colon"))?;
```

A long chain may go over several lines, each starting with its `.`.

In a function that returns an `Option`, `?` works on an `Option` as it is: `None` returns `None` from the function at once, and `Some(v)` gives `v`.

```rust
fn after_colon(text: &str) -> Option<&str> {
    let (_, rest) = text.split_once(':')?;
    Some(rest)
}
```

## Example

```rust
fn domain(email: &str) -> Result<String, String> {
    let (_, after) = email.split_once('@').ok_or(String::from("no @ in the address"))?;
    if after.is_empty() {
        return Err(String::from("nothing after the @"));
    }
    Ok(after.to_string())
}

fn main() {
    println!("{:?}", domain("jo@example.com"));
    println!("{:?}", domain("jo.example.com"));
    println!("{:?}", domain("jo@"));
}
```

Output:

```
Ok("example.com")
Err("no @ in the address")
Err("nothing after the @")
```

Press **Run** to see it for yourself. Without `.ok_or(…)`, the compiler suggests it:

```
error[E0277]: the `?` operator can only be used on `Result`s, not `Option`s, in a function that returns `Result`
 --> src/main.rs:2:43
  |
1 | fn domain(email: &str) -> Result<String, String> {
  | ------------------------------------------------ this function returns a `Result`
2 |     let (_, after) = email.split_once('@')?;
  |                                           ^ use `.ok_or(...)?` to provide an error compatible with `Result<String, String>`
```

## Try it

A settings file has lines such as `volume=7`: a name, `=`, then a value. Above `show`, write a function starting with this line:

```rust
fn setting(line: &str) -> Result<(String, String), String> {
```

It splits the line at its first `=` and gives `Ok` of the name and the value, each without spaces at its ends. It gives `Err` of:

- `no = sign` for a line with no `=`, using `.ok_or`;
- `the name is empty` when there's nothing but spaces before the `=`;
- `the value is empty` when there's nothing but spaces after it (checked after the name).

`show` and `main` are written, so **Run** shows:

```
volume is 7
theme is dark
skipped mute: no = sign
skipped =4: the name is empty
skipped speed=: the value is empty
```

The check also calls `setting` with other lines. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

Trim the two parts after the split, and test the trimmed ones with `.is_empty()`. A tuple of two `String`s is written `(a.to_string(), b.to_string())`.

## Check

`setting` must be written (else "write the function setting …") and the code must call `.ok_or` (else "turn split_once's Option into a Result with .ok_or …"); `src/main.rs` must print exactly the five lines. Hidden tests compare the whole `Result` with `check_eq`: `width=80` gives (`width`, `80`); `  colour =  sea green ` gives (`colour`, `sea green`); `a=b=c` gives (`a`, `b=c`) (the first `=`); `height` and the empty text give `no = sign`; `=80` and `  =  ` give `the name is empty` (the name comes first); `width=` and `width =   ` give `the value is empty`. Another first line gets the keep message. Measured with cargo 1.90: the Example's output, its E0277 message without `.ok_or` (shown whole, but for the two lines after it), and the solution's five lines. Both Concept snippets were run too: `"a:b"` gives `Ok` and `Some("b")`, `"ab"` gives `Err("no colon")` and `None`.
