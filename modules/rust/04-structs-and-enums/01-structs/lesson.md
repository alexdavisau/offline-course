+++
key = "structs"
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
# Structs

## Concept

A **struct** groups named values, its **fields**, into a new type of your own. Define it outside `main`, with each field's type:

```rust
struct Book {
    title: String,
    pages: u32,
}
```

To make one, name the struct and give every field a value, in any order:

```rust
let novel = Book { title: String::from("Emma"), pages: 474 };
```

`novel.pages` reads a field: a dot, then the field's name. Changing a field needs `let mut`: `novel.pages = 480;`.

A function borrows a struct as it would a `String`: `fn is_thick(book: &Book) -> bool`, called as `is_thick(&novel)`. Inside, `book.pages` reads through the reference.

`{}` can't show a whole struct, and a name inside the braces must be a plain variable, so write `println!("{}", novel.title)`.

## Example

```rust
struct Parcel {
    to: String,
    grams: u32,
}

fn postage(parcel: &Parcel) -> u32 {
    if parcel.grams > 500 {
        1500
    } else {
        900
    }
}

fn main() {
    let first = Parcel { to: String::from("Hobart"), grams: 750 };
    let mut second = Parcel { grams: 900, to: String::from("Darwin") };
    second.grams = 480;
    println!("{}: {} cents", first.to, postage(&first));
    println!("{}: {} cents", second.to, postage(&second));
}
```

Output:

```
Hobart: 1500 cents
Darwin: 900 cents
```

Press **Run** to see it for yourself.

## Try it

A café pays its staff by the hour. Above `main`, define a struct `Shift` with three fields:

- `worker`, the person's name, a `String`;
- `hours`, the hours worked, a `u32`;
- `rate`, the pay for one hour in dollars, a `u32`.

Then write the function that works out a shift's pay, the hours times the rate, starting with this line:

```rust
fn pay(shift: &Shift) -> u32 {
```

In `main`, make `shift`: Mia works 6 hours at $32 an hour. The `println!` line is already there, so **Run** shows:

```
Mia earns $192
```

The check also makes other shifts and calls `pay` with them. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

Every field needs a value when you make `shift`, and `worker` is a `String`, so quoted text needs `String::from` around it.

## Check

`struct Shift` and `fn pay` must be written (else "define …" or "write …"), and `src/main.rs` must print exactly `Mia earns $192`. Hidden tests then build shifts by their fields, `Shift { worker: String::from("Tom"), hours: 0, rate: 30 }` and others, and call `pay(&shift)`: (0, 30), (8, 25), (1, 45) and (12, 31) hours and rate must give 0, 200, 45 and 372, and the shift is used again after the call. A struct with other field names or types, or `pay` with another first line, gets the keep message naming `struct Shift` with `worker: String`, `hours: u32`, `rate: u32` and `fn pay(shift: &Shift) -> u32`. Measured with cargo 1.90: the Example's output; `println!("{novel.title}")` is "invalid format string: field access isn't supported", and `println!("{}", novel)` is E0277 "`Book` doesn't implement `std::fmt::Display`".
