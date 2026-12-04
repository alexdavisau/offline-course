+++
key = "module-files"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = '''
`src/main.rs` starts with this line:

```rust
mod invoice;
```

Which files can hold the module `invoice`?
'''
hint = "the file is found from the module's name, inside `src`."

[[check.items.options]]
text = "`src/invoice.rs`"
correct = true
why = "The usual place: the module's name with `.rs`, next to `src/main.rs`."

[[check.items.options]]
text = "`src/mod/invoice.rs`"

[[check.items.options]]
text = "`src/invoice/mod.rs`"
correct = true
why = "The older style, still allowed: a folder named after the module, holding `mod.rs`."

[[check.items.options]]
text = "`invoice.rs`, next to `Cargo.toml`"
why = "Rust looks inside `src`, next to `src/main.rs`, not next to `Cargo.toml`."

[[check.items]]
label = "Item 2"
question = '''
`src/main.rs`:

```rust
mod invoice;

fn main() {
    println!("{}", invoice::total(1200, 3));
}
```

`src/invoice.rs`:

```rust
fn total(cents: u32, count: u32) -> u32 {
    cents * count
}
```

What happens?
'''
hint = "a module in its own file keeps the same privacy rules."

[[check.items.options]]
text = "it prints `3600`"
why = "It would, with `pub` before `fn total`."

[[check.items.options]]
text = "it doesn't compile: E0603, function `total` is private"
correct = true
why = "`total` has no `pub`, so `main`, outside the module, can't call it: the file changes nothing about privacy."

[[check.items.options]]
text = "it doesn't compile: E0425, cannot find function `total`"

[[check.items.options]]
text = "it doesn't compile: E0583, file not found for module"

[[check.items]]
label = "Item 3"
question = '''
`src/main.rs` is the same as in Item 2. `src/invoice.rs` now holds:

```rust
mod invoice {
    pub fn total(cents: u32, count: u32) -> u32 {
        cents * count
    }
}
```

What happens?
'''
hint = "what does the file already stand for, before its first line?"

[[check.items.options]]
text = "it prints `3600`"
why = "The file is already the module `invoice`, so the `mod invoice` inside it makes a second module, inside the first."

[[check.items.options]]
text = "it doesn't compile: E0603, function `total` is private"

[[check.items.options]]
text = "it doesn't compile: E0425, cannot find function `total`"
correct = true
why = "The file is already the module `invoice`, so `total` is in a second module inside it, `invoice::invoice`, which is private. `invoice::total` isn't found."

[[check.items.options]]
text = "it doesn't compile: E0583, file not found for module"

[[check.items]]
label = "Item 4"
question = '''
`src/main.rs` is the same as in Item 2. There are two files, `src/invoice.rs` and `src/invoice/mod.rs`, each holding:

```rust
pub fn total(cents: u32, count: u32) -> u32 {
    cents * count
}
```

What happens?
'''
hint = "the two places are alternatives."

[[check.items.options]]
text = "it prints `3600`"

[[check.items.options]]
text = "it doesn't compile: E0761, file for module found at both"
correct = true
why = "Rust won't choose between the two places: delete one of them."

[[check.items.options]]
text = "it doesn't compile: E0583, file not found for module"

[[check.items.options]]
text = "it doesn't compile: E0603, function `total` is private"
+++
# Modules in their own files

## Concept

In a bigger program, each module gets a file of its own. `mod weather;`, with a `;` where the braces would be, tells Rust to load the module's code from a file named after it:

- `src/weather.rs`, or
- `src/weather/mod.rs`, the older style, still allowed,

but not both: two is error E0761. With neither, it's E0583, "file not found for module".

The file holds only what would go between the braces. The file is the module, so it has no `mod weather {` line of its own.

Privacy works as before: a function in `src/weather.rs` that `main` calls as `weather::feels_like` needs `pub`.

## Example

`src/main.rs`:

```rust
mod weather;

fn main() {
    println!("{}", weather::feels_like(30, 60));
}
```

`src/weather.rs`:

```rust
pub fn feels_like(temp: i32, humidity: i32) -> i32 {
    if humidity > 50 { temp + 3 } else { temp }
}
```

Output:

```
33
```

## Try it

Predict the result. For each item, pick the answer, then press **Check**. Press **Reset** to clear your picks.

## Check

Four questions. Item 1: `src/invoice.rs` and `src/invoice/mod.rs` (both must be picked). Item 2: E0603, `total` is private. Item 3: E0425, the trap for a learner who wraps a file's code in `mod invoice { … }` again (the function is then `invoice::invoice::total`, in a private inner module). Item 4: E0761. Measured with cargo 1.90, in a crate with these files: Item 2 gives `error[E0603]: function `total` is private`; Item 3 gives `error[E0425]: cannot find function `total` in module `invoice``; Item 4 gives `error[E0761]: file for module `invoice` found at both "src/invoice.rs" and "src/invoice/mod.rs"`; `src/invoice/mod.rs` alone with `pub` prints `3600`. The Example prints `33`; without its `src/weather.rs` it gives E0583 "file not found for module `weather`", with the help "create file "src/weather.rs" or "src/weather/mod.rs"". The app's editor shows only `src/main.rs`, so this is an answer lesson: the course's own lessons keep modules inline.
