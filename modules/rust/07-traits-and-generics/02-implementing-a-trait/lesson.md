+++
key = "implementing-a-trait"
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
# Implementing a trait

## Concept

A method in a trait can also have a body. That's a **default method**: every type with the trait gets it, unless the type writes its own version, which replaces the default for that type.

```rust
trait Greet {
    fn name(&self) -> String;

    fn hello(&self) -> String {
        format!("Hello, {}", self.name())
    }
}
```

An `impl Greet for …` block must write `name`, which has no body. It may leave `hello` out, and then gets the default.

Leaving out a method with no body is error E0046, "not all trait items implemented, missing: `name`".

## Example

`Member` keeps the default `badge`; `Guest` replaces it.

```rust
trait Badge {
    fn title(&self) -> String;

    fn badge(&self) -> String {
        format!("<{}>", self.title())
    }
}

struct Member {
    name: String,
}

struct Guest {
    visits: u32,
}

impl Badge for Member {
    fn title(&self) -> String {
        self.name.clone()
    }
}

impl Badge for Guest {
    fn title(&self) -> String {
        format!("guest {}", self.visits)
    }

    fn badge(&self) -> String {
        format!("({})", self.title())
    }
}

fn main() {
    let ana = Member { name: String::from("Ana") };
    let visitor = Guest { visits: 3 };
    println!("{}", ana.badge());
    println!("{}", visitor.badge());
}
```

Output:

```
<Ana>
(guest 3)
```

Press **Run** to see it for yourself.

## Try it

`src/main.rs` has a trait `Shipping`, with one method to write, `describe`, and two defaults: `fee` (in dollars) and `line`. Below the two structs, write `impl Shipping for Parcel` and `impl Shipping for Letter`:

- A parcel's `describe` gives `parcel, 3 kg` (its own weight in place of 3). Its `fee` replaces the default: $10 plus $2 for each kg.
- A letter's `describe` gives `letter to Jo` (its own `to`). It keeps the default `fee`.
- Both keep the default `line`.

`main` already uses them, so **Run** shows:

```
parcel, 3 kg: $16
letter to Jo: $10
```

The check also ships other parcels and letters. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

A method written in a type's `impl` block uses that type's own fields with `self`: `self.kg` in `Parcel`'s, `self.to` in `Letter`'s.

## Check

Both `impl` blocks must be there (else "write impl Shipping for …"). `fn fee` may appear only twice (the trait's default and `Parcel`'s), so a `Letter` that writes its own `fee`, even one giving 10, gets "Letter keeps the default fee"; `fn line` only once (the trait's). `src/main.rs` must print exactly the two lines. Hidden tests then build parcels of 0, 12 and 1 kg (`describe`, `fee` 10, 34 and 12, and the default `line`) and letters to `Sam Lee` and `Ana` (`describe`, `fee` 10, `line`). Another trait, struct or first line gets the keep message. Measured with cargo 1.90: the Example's output, the solution's two lines, and E0046 "not all trait items implemented, missing: `describe`" for an `impl Shipping for Letter` with no `describe`.
