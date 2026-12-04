+++
key = "modules"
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
# Modules

## Concept

A **module** groups related code under one name: `mod shapes { … }`. Everything inside is **private** by default: only code in that module, or in modules inside it, can use it. Write `pub` (public) before each thing other code may use: a function, a struct, each of the struct's fields, an enum.

```rust
mod shapes {
    pub struct Square {
        pub side: u32,
    }

    pub fn area(sq: &Square) -> u32 {
        sq.side * sq.side
    }
}
```

Outside, name them by their **path**: `shapes::area(&sq)`. `use shapes::area;` brings the name into scope, so `area(&sq)` works too.

Inside a module, the names around it aren't in scope, but they can be used, private or not: `super::` reaches the module around it, as in `super::helper()`. A `use` at the top of the file doesn't reach inside a module either: write it inside.

## Example

```rust
const SPACING: u32 = 30;

mod garden {
    pub struct Bed {
        pub name: String,
        pub metres: u32,
    }

    pub fn plants(bed: &Bed) -> u32 {
        bed.metres * 100 / super::SPACING
    }
}

use garden::plants;

fn main() {
    let bed = garden::Bed { name: String::from("herbs"), metres: 3 };
    println!("{}: {} plants", bed.name, plants(&bed));
}
```

Output:

```
herbs: 10 plants
```

Press **Run** to see it for yourself.

## Try it

`main` in `src/main.rs` already calls `till::label` and `till::total`, so it doesn't compile yet. Put the struct `Item` and the functions `label` and `total` in a module named `till`, and give `pub` to everything `main` uses. `with_gst` stays where it is, outside the module: call it from inside `till` with `super::`.

Then **Run** shows:

```
bread 450c
milk 320c
total with GST: 847c
```

The check calls `till::label` and `till::total` with other items. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

Read the compiler's errors one at a time: each names the thing that's private or not found. A struct's fields need a `pub` each, as well as the struct.

## Check

`mod till` must be there (else "put Item, label and total inside a module …"), and the program must print exactly the three lines. `with_gst` must be reached with `super::` (or `crate::`, which the compiler's own help suggests), else "keep with_gst outside the module …". Hidden tests, in a module of their own outside `till`, build `till::Item` values by their fields and call `till::label` (`tea 300c`) and `till::total` (600, 1000 and 95 cents give 1864; no items give 0) and the top-level `with_gst(100)` (110), so moving `with_gst` into `till` (with `use super::*;`) fails, so a private struct, field or function fails to compile with the keep message. Measured with cargo 1.90: the Example's output and the solution's three lines; the starter's first error is E0433 "failed to resolve: use of unresolved module or unlinked crate `till`"; with the module but no `pub`, E0425 "cannot find function `with_gst` in this scope" (help: `use crate::with_gst;`) and E0603 "struct `Item` is private", "function `label` is private", "function `total` is private"; with a `pub struct` but private fields, E0451 "fields `name` and `cents` of struct `Item` are private". A `use std::collections::HashMap;` at the top of a file doesn't reach into a module: E0412 "cannot find type `HashMap` in this scope" (measured, said in the Concept).
