+++
key = "mutable-borrowing"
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
# Mutable borrowing

## Concept

A `&` reference can only read. To let a function **change** a value it borrows, lend it with `&mut`, a **mutable reference**:

```rust
fn add_milk(order: &mut String) {
    order.push_str(" with milk");
}
```

`.push_str("…")` adds text to the end of a `String`. It changes the `String`, so it needs to borrow it with `&mut`.

Both ends must say the value may change. The owner is made with `let mut`, and the call lends with `&mut`:

```rust
let mut drink = String::from("tea");
add_milk(&mut drink);
```

`drink` is now `tea with milk`. Without `let mut`, the call is error E0596, "cannot borrow `drink` as mutable, as it is not declared as mutable". A function with no `->` gives nothing back: here its work is the change it made to `drink`.

## Example

```rust
fn add_tip(bill: &mut String) {
    bill.push_str(" + tip");
}

fn main() {
    let mut total = String::from("$40");
    add_tip(&mut total);
    add_tip(&mut total);
    println!("{total}");
}
```

Output:

```
$40 + tip + tip
```

Press **Run** to see it for yourself.

## Try it

A review shows its rating as stars. Above `main`, write the function that adds one `*` to the end of the text for each star, starting with this line:

```rust
fn add_stars(text: &mut String, stars: u32) {
```

`main` already calls it, but `review` must be allowed to change, so fix the `let` that makes it too. Then **Run** shows:

```
Pizza: ****
```

The check also calls `add_stars` with other text and other numbers of stars, from 0 up. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

A `for` loop over a range runs once for each star. The compiler may warn that the loop's variable is never used: that's only a warning.

## Check

`add_stars` must be written (else "write the function add_stars above main, starting with the line …"). `src/main.rs` must compile and print exactly `Pizza: ****`: without `let mut review` it's error E0596 on line 5, reported with its line. Hidden tests then lend `add_stars` Strings with `&mut` and look at them afterwards: `"Soup: "` with 0 stars stays `"Soup: "`, `"Pie: "` with 1 gives `"Pie: *"`, `""` with 3 gives `"***"`, `"Tea "` with 5 gives `"Tea *****"`, and `"Cake: *"` with 2 gives `"Cake: ***"` (stars added to what's there). A first line with another type (a `String` returned instead, or `i32` stars) gets the keep-the-first-line message. Measured with cargo 1.90: the Example's output; E0596 "cannot borrow `review` as mutable, as it is not declared as mutable" with `help:` suggesting `let mut review`; and the `unused variable` warning for `for n in 1..=stars`.
