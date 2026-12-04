+++
key = "string-and-str"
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
# String and &str

## Concept

A **`&str`** (say "string slice") is a reference to text stored somewhere else. Like every reference, it borrows and never owns.

Text in quotes is a `&str`: `"hello"` points at text stored in the program file.

A `&String` passes where a `&str` is wanted: Rust turns it into a `&str` to the same text. So a function that only reads text should take a `&str`, and it then accepts both kinds:

```rust
fn fits_in_box(words: &str) -> bool {
    words.len() <= 8
}
```

`fits_in_box("hi")` and `fits_in_box(&message)`, with `message` a `String`, both compile. `.push_str` takes a `&str` too, which is why `push_str(&other)` works with another `String`.

`.to_string()` goes the other way: it makes a new `String`, with its own copy of the text, from a `&str`, as in `let mut note = "hi".to_string();`.

## Example

```rust
fn sign_off(name: &str) -> String {
    let mut text = "Cheers, ".to_string();
    text.push_str(name);
    text
}

fn main() {
    let boss = String::from("Priya");
    println!("{}", sign_off(&boss));
    println!("{}", sign_off("the team"));
}
```

Output:

```
Cheers, Priya
Cheers, the team
```

Press **Run** to see it for yourself.

## Try it

`label` puts `Item: ` in front of a name. `main` calls it with a borrowed `String`, then with quoted text, but the second call doesn't compile: `label` only takes a `&String`. Change `label`'s parameter so it takes both, and **Run** shows:

```
Item: mango
Item: kiwi
```

Change `label`, not the calls: the check also calls it both ways, with other names. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

Read the compiler's message: it says which type it expected and which it found.

## Check

`src/main.rs` must compile and print exactly the two lines. Hidden tests then call `label("pear")`, `label(&fig)` with `fig` a `String`, and `label("")`, which must give `Item: pear`, `Item: fig` and `Item: `. A fix in `main` instead (`label(&"kiwi".to_string())` or `label(&String::from("kiwi"))`) keeps `&String`, so the hidden call with quoted text doesn't compile and gets "the parameter should be a `&str` … `fn label(item: &str) -> String`". Measured with cargo 1.90: the starter's `error[E0308]: mismatched types` at line 10, "expected `&String`, found `&str`", and the Example's output.
