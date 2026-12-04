+++
key = "methods"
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
# Methods

## Concept

An `impl` block (short for implementation) gives a struct its own functions:

```rust
impl Book {
    fn new(name: &str) -> Self {
        Self { title: name.to_string(), pages: 0 }
    }

    fn is_thick(&self) -> bool {
        self.pages > 400
    }
}
```

Inside it, **`Self`** means the struct the block is for, here `Book`.

A function whose first parameter is `self`, usually `&self`, is a **method**. Call it with a dot, `novel.is_thick()`. With `&self`, `self` is a reference to `novel`, so `self.pages` reads its field, and the method doesn't take ownership: `novel` can still be used afterwards.

A function with no `self`, such as `new`, is an **associated function**: call it on the type, with `::`, as in `Book::new("Emma")`, which starts at 0 pages. You've used one already: `String::from`. `new` is only the usual name for one that makes a value.

## Example

```rust
struct Tank {
    litres: u32,
    capacity: u32,
}

impl Tank {
    fn new(size: u32) -> Self {
        Self { litres: 0, capacity: size }
    }

    fn room(&self) -> u32 {
        self.capacity - self.litres
    }
}

fn main() {
    let mut tank = Tank::new(60);
    tank.litres = 45;
    println!("room for {} litres", tank.room());
    println!("of {}", tank.capacity);
}
```

Output:

```
room for 15 litres
of 60
```

Press **Run** to see it for yourself.

## Try it

`src/main.rs` has a struct `Trip`: where it starts, where it ends, and how far it is. Below the struct, write `impl Trip` with three functions, starting with these lines:

```rust
fn new(from: &str, to: &str, km: u32) -> Self {
fn route(&self) -> String {
fn is_long(&self) -> bool {
```

- `new` makes a `Trip` from its three parts.
- `route` gives the start, then ` to `, then the end: `Sydney to Newcastle`.
- `is_long` is `true` for a trip of 300 km or more.

`main` already uses them, so **Run** shows:

```
Sydney to Newcastle
long: false
Perth to Albany
long: true
```

The check also makes other trips, including one of exactly 300 km. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

`self` is only borrowed, so `self.from` can't be moved into a new `String`: start from a copy of it, made with `.clone()`, then add to that.

## Check

The `impl Trip` block must be there (else "write impl Trip …"), and `src/main.rs` must print exactly the four lines. Hidden tests then call `Trip::new("Hobart", "Launceston", 200)` and check its three fields, then build trips by their fields and call `route` and `is_long`: `Hobart to Launceston`; `Alice Springs to Uluru` (two-word name); 300 km long, 299 km and 0 km not; and the trip is used again after each call. A changed struct or another first line gets the keep message naming the three first lines. `fn route(self)` makes main's later `trip.is_long()` fail to compile. Measured with cargo 1.90: the Example's output; `let mut text = self.from;` inside `route` is E0507 "cannot move out of `self.from` which is behind a shared reference"; `fn route(self)` is E0382 "borrow of moved value: `trip`" at line 28 (main's `trip.is_long()` in the solution), with a note that `Trip::route` "takes ownership of the receiver `self`".
