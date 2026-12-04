+++
key = "enums"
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
# Enums

## Concept

An **enum** (short for enumeration) is a type whose value is one of a fixed list of **variants**:

```rust
enum Light {
    Red,
    Amber,
    Green,
}
```

Name a variant with the enum's name, `::`, then the variant's: `Light::Amber`.

A variant can also hold data, with its types in brackets, like a tuple's:

```rust
enum Order {
    Pickup,
    Delivery(u32),
}
```

`Order::Delivery(12)` holds 12, the distance in km; `Order::Pickup` holds nothing. Every variant is still an `Order`, so a function returning `Order` may give either one.

`{}` can't show an enum, but `{:?}` can once you write `#[derive(Debug)]` on the line above `enum`. It asks Rust to write the code that shows each variant as it's named: `Pickup`, `Delivery(12)`.

## Example

```rust
#[derive(Debug)]
enum Order {
    Pickup,
    Delivery(u32),
}

fn order_for(km: u32) -> Order {
    if km == 0 {
        Order::Pickup
    } else {
        Order::Delivery(km)
    }
}

fn main() {
    println!("{:?}", order_for(0));
    println!("{:?}", order_for(7));
}
```

Output:

```
Pickup
Delivery(7)
```

Above the output, **Run** also shows a warning, "field `0` is never read": showing a value with `{:?}` doesn't count as using the number inside it. A warning never stops a program, and the next lesson, on `match`, shows how to read that number. Press **Run** to see it for yourself.

## Try it

A server watches how many megabytes (MB) of disk space are free. Above `main`, define an enum `Disk` that `{:?}` can show, with three variants:

- `Fine`, holding nothing;
- `Low(u32)`, holding the free MB;
- `Full`, holding nothing.

Then write the function that picks one, starting with this line:

```rust
fn disk_state(free_mb: u32) -> Disk {
```

0 MB free is `Full`; under 1000 MB is `Low`, holding the free MB; 1000 MB or more is `Fine`. `main` already calls it, so **Run** shows:

```
Fine
Low(350)
Full
```

The check also calls `disk_state` with other amounts, including 1000 exactly. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

Rust tries `if` conditions from the top, and 0 is under 1000 too: test for 0 first.

## Check

`enum Disk` and `fn disk_state` must be written (else "define …" or "write …"), and `src/main.rs` must print exactly the three lines. Hidden tests then call `disk_state` with 1000, 999, 1, 0 and 50000, which must give `Disk::Fine`, `Disk::Low(999)`, `Disk::Low(1)`, `Disk::Full` and `Disk::Fine`. The tests compare with `matches!(value, pattern)`, Rust's true-or-false test of whether a value fits a pattern, so the learner's enum needs no more than `Debug`. Other names get the keep message naming `enum Disk` with `Fine`, `Low(u32)` and `Full` and `fn disk_state(free_mb: u32) -> Disk`. Measured with cargo 1.90: the Example's output and its warning "field `0` is never read" (the learner's `Low(u32)` gets the same), and an enum without `#[derive(Debug)]` printed with `{:?}` is E0277 "`Disk` doesn't implement `Debug`".
