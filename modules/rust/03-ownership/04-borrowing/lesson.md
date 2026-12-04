+++
key = "borrowing"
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
# Borrowing

## Concept

A **reference** lets code use a value without owning it. `&memo` makes one: it **borrows** `memo`'s value, and `memo` stays the owner. A reference is only a pointer, so lending is cheap: nothing is copied.

A function that only needs to read a `String` takes a `&String`:

```rust
fn is_blank(note: &String) -> bool {
    note.len() == 0
}
```

Call it with `&`, as in `is_blank(&memo)`. Inside, use the reference as you would the value: `.len()`, or `{}` in `println!`. When the function ends, the borrow ends, and nothing is dropped, because the reference never owned the value. So `memo` can still be used after the call.

Passing the `String` itself, `is_blank(memo)`, would move it into the function, which drops it at its end.

## Example

```rust
fn is_short(word: &String) -> bool {
    word.len() < 5
}

fn main() {
    let pet = String::from("Biscuit");
    let short = is_short(&pet);
    println!("{pet}: {short}");
}
```

Output:

```
Biscuit: false
```

Press **Run** to see it for yourself.

## Try it

`fits_on_tag` says whether a name fits on a name tag: 10 bytes or fewer. `main` calls it, then prints the name, but it doesn't compile: the call moves `guest` into the function. Change `fits_on_tag` so it borrows the name, and the call so it lends it, so that **Run** shows:

```
Charlotte fits: true
```

Borrow, don't clone: the check lends `fits_on_tag` other names and uses them again after each call, and also tries another `guest`. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

The compiler's `note:` line points at the parameter that takes ownership. Its `help:` line suggests `.clone()`, which this lesson doesn't want.

## Check

`src/main.rs` must print exactly `Charlotte fits: true`. A copy with `guest = String::from("Bartholomew")` must print `Bartholomew fits: false`, so a typed-in line fails. Hidden tests then lend `fits_on_tag` the names `Maximiliano` (false), `Bo`, `Antoinette` (10 bytes) and the empty text (all true), each as `&name`, and use `name` after the call. That only compiles when the parameter is a reference: a fix with `.clone()` in `main` keeps `name: String` and gets "the parameter should be a `&String` … `fn fits_on_tag(name: &String) -> bool`". A `&str` parameter is also accepted, since a `&String` passes where one is wanted. The starter's E0382 message (with the `note:` about the parameter and the `.clone()` help) and the Example's output were measured with cargo 1.90.
