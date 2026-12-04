+++
key = "derive"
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
# Deriving traits

## Concept

Rust can write some traits' code for you: list them in `#[derive(…)]`, on the line above a `struct` or `enum`. You've met `Debug`. The others:

| Trait | What it gives |
| --- | --- |
| `Clone` | `.clone()` |
| `Copy` | `let b = a;` copies, so `a` stays usable (needs `Clone`) |
| `PartialEq` | `==` and `!=` |
| `Eq` and `Hash` | use as a `HashMap` key (`Eq` needs `PartialEq`) |
| `PartialOrd` | `<`, `>`, `<=` and `>=` |
| `Ord` | `.sort()` (needs `Eq` and `PartialOrd`) |

An enum's variants are ordered as written: the first is the smallest. Structs compare field by field, in order.

A derive works only when every field has that trait too: a struct holding a `String` can't be `Copy`. A missing one gives an error that names the trait, such as "doesn't implement `Debug`".

## Example

```rust
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
enum Medal {
    Gold,
    Silver,
    Bronze,
}

fn main() {
    let won = Medal::Silver;
    let kept = won;
    println!("{:?} {:?}", won, kept);
    println!("{}", won == Medal::Gold);
    println!("{}", Medal::Gold < Medal::Bronze);
}
```

Output:

```
Silver Silver
false
true
```

`Gold` is written first, so it's the smallest. Leave `PartialEq` out and the derive line itself is the error: "can't compare `Medal` with `Medal`", because `PartialOrd` needs it. Press **Run** to see it for yourself.

## Try it

`src/main.rs` has an enum `Size` and a `main` that copies, sorts, prints and compares sizes, and counts them in a `HashMap`. It doesn't compile yet. Add one `#[derive(…)]` line above `enum Size`, listing every trait `main` needs, and change nothing else. Then **Run** shows:

```
[Small, Medium, Large, Large]
first was Large
true
true
Some(2)
```

The compiler's messages name each missing trait; some show only once others are added. Press **Run** after each change, then **Check**. Press **Reset** to go back to the starting files.

## Hint

`let first = orders[0];` copies a size out of the vector, which needs `Copy`, and `Copy` needs `Clone`.

## Check

The `#[derive(` line must be there (else "add a #[derive(…)] line …"), and `src/main.rs` must print exactly the five lines. Hidden tests then copy a size and compare it (`Copy`, `PartialEq`), `.clone()` one and show it with `{:?}`, test `!=` and `>`, sort `[Medium, Large, Small, Medium]` into `[Small, Medium, Medium, Large]`, and look `Large` up in a `HashMap<Size, u32>`. Reordered or renamed variants change main's first line, or get the keep message. Measured with cargo 1.90: the Example's output and its "can't compare `Medal` with `Medal`" (E0277 at the derive line); the starter's eight errors (E0277 `Size: Ord`, two `Size` doesn't implement `Debug`, E0369 for `==` and `<`, E0277 `Size: Eq` and `Size: Hash`, E0599 for `get`), and with every derive but `Copy`, E0507 "cannot move out of index of `Vec<Size>`", which shows only once the others are fixed; `Copy` without `Clone` is E0277 "the trait bound `Size: Clone` is not satisfied"; the solution's five lines.
