+++
key = "trait-bounds"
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
# Trait bounds

## Concept

A bound can name any trait, your own too. Then the body may call that trait's methods on a `T`:

```rust
fn fits<T: Volume>(item: &T, space: u32) -> bool {
    item.litres() <= space
}
```

Without `: Volume`, `item.litres()` is error E0599, "no method named `litres` found for reference `&T`".

Long bounds can move to a **`where` clause**, after the return type and before the `{`:

```rust
fn show<T>(item: &T) -> String
where
    T: Volume + fmt::Display,
{
```

For a parameter, **`impl Trait`** is a shorter way to say the same: a parameter `item: &impl Volume` takes a reference to a value of any type with `Volume`, with no `<T>`.

All three forms make the same kind of function: the bounds say which methods the body can use.

## Example

```rust
use std::fmt;

trait Volume {
    fn litres(&self) -> u32;
}

struct Jug {
    cups: u32,
}

impl Volume for Jug {
    fn litres(&self) -> u32 {
        self.cups / 4
    }
}

impl fmt::Display for Jug {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "a jug of {} cups", self.cups)
    }
}

fn fits<T: Volume>(item: &T, space: u32) -> bool {
    item.litres() <= space
}

fn show<T>(item: &T) -> String
where
    T: Volume + fmt::Display,
{
    format!("{item} holds {} L", item.litres())
}

fn is_empty(item: &impl Volume) -> bool {
    item.litres() == 0
}

fn main() {
    let jug = Jug { cups: 12 };
    println!("{}", fits(&jug, 2));
    println!("{}", show(&jug));
    println!("{}", is_empty(&Jug { cups: 3 }));
}
```

Output:

```
false
a jug of 12 cups holds 3 L
true
```

Press **Run** to see it for yourself.

## Try it

`src/main.rs` has a trait `Weight` (a weight in grams), with `Apple` and `Bag` implementing it, and `Display` for both. Above `main`, write three generic functions, one in each form:

- `fn total<T: …>(items: &[T]) -> u32`: the grams of all the items added up, with the bound after `T`.
- `fn label<T>(item: &T) -> String`, with a `where` clause holding two bounds: the item as `{}` shows it, then `: `, its grams and ` g`, as in `apple: 180 g`.
- `fn is_heavy(item: &impl …) -> bool`: `true` for 1000 g or more.

`main` already calls them, so **Run** shows:

```
330
1500
apple: 180 g
bag of 6 apples: 900 g
false
true
```

The check also calls them with a type of its own that has `Weight` and `Display`. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

`label` shows the item with `{}`, which needs `Display`, and asks for its grams, which needs `Weight`: one bound each, joined with `+`.

## Check

The three functions must be written (else "write the function …"), `label` with a `where` and `is_heavy` with `&impl Weight` (else a message naming the form), and `src/main.rs` must print exactly the six lines. Hidden tests then call them with other apples and bags, and with `Melon`, a type the check defines with `Weight` (1000 g per kg) and `Display` (`melon`), so a function written for `Apple` only, or with the wrong bounds, doesn't compile and gets the keep message: `total` of one apple, of no bags (0), of three bags and of two melons; `label` of an apple, two bags and a melon; `is_heavy` at 1000, 999, 0 and 2500 g (1000 with `>` gets "use >="), six bags and a 1 kg melon. Measured with cargo 1.90: the Example's output; E0599 "no method named `grams` found for reference `&T` in the current scope" for `fn total<T>` with no bound; the solution's six lines.
