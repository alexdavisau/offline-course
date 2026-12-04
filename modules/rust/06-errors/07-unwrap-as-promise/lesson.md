+++
key = "unwrap-as-promise"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Snippet 1"
question = '''
```rust
fn main() {
    let text = "port=8080";
    if text.contains('=') {
        let (name, value) = text.split_once('=').unwrap();
        println!("{name}: {value}");
    }
}
```
'''
hint = "can `split_once('=')` give `None` inside that `if`?"

[[check.items.options]]
text = "it runs to the end"
correct = true
why = "The `if` has just made sure there's an `=`, so `split_once` gives `Some`: the promise holds. It prints `port: 8080`."

[[check.items.options]]
text = "it panics on line 3"

[[check.items.options]]
text = "it panics on line 4"
why = "Line 4 only runs when the text holds an `=`, so `split_once` can't give `None` there."

[[check.items]]
label = "Snippet 2"
question = '''
```rust
fn main() {
    let sizes = vec![3, 8];
    let first = sizes.get(0).unwrap();
    let third = sizes.get(2).expect("three sizes");
    println!("{first} {third}");
}
```
'''
hint = "how many values does the vector hold, and which index does each line ask for?"

[[check.items.options]]
text = "it runs to the end"

[[check.items.options]]
text = "it panics on line 3"
why = "Index 0 is the first of the two values, so `get(0)` gives `Some`."

[[check.items.options]]
text = "it panics on line 4"
correct = true
why = "Index 2 would be a third value, and there are two, so `get(2)` is `None` and `expect` panics with `three sizes`."

[[check.items]]
label = "Snippet 3"
question = '''
```rust
fn main() {
    let typed = " 7";
    let extra: u32 = typed.parse().unwrap();
    let count: u32 = "12".parse().unwrap();
    println!("{}", count + extra);
}
```
'''
hint = "look closely at the text on line 2."

[[check.items.options]]
text = "it runs to the end"

[[check.items.options]]
text = "it panics on line 3"
correct = true
why = "`\" 7\"` starts with a space, which isn't a digit, so `parse` gives `Err` and `unwrap` panics: ``called `Result::unwrap()` on an `Err` value``."

[[check.items.options]]
text = "it panics on line 4"
why = "`\"12\"` is fixed text that always parses, but line 4 never runs: line 3 panics first."

[[check.items]]
label = "Snippet 4"
question = '''
```rust
fn half(n: u32) -> Option<u32> {
    if n % 2 == 0 { Some(n / 2) } else { None }
}

fn main() {
    let pairs = 5;
    let socks = pairs * 2;
    println!("{}", half(socks).unwrap());
    println!("{}", half(socks + 2).expect("an even number"));
}
```
'''
hint = "`pairs` is odd, but which numbers does `half` actually get?"

[[check.items.options]]
text = "it runs to the end"
correct = true
why = "`socks` is 10 and `socks + 2` is 12, both even, so both promises hold. It prints `5` and `6`."

[[check.items.options]]
text = "it panics on line 8"

[[check.items.options]]
text = "it panics on line 9"
why = "`half` never sees the odd `pairs`: it gets 10, then 12."
+++
# unwrap and expect: a promise

## Concept

Sometimes you know an `Option` or a `Result` can't hold the failure. Two methods take the value straight out:

- **`.unwrap()`** gives the value inside `Some` or `Ok`. On `None` or `Err` it **panics**.
- **`.expect("…")`** does the same, but its panic shows your message first, then the error for an `Err`.

Each one is a **promise**: "this can't fail here". The promise holds when the code has just made sure, such as `.get(0)` on a vector just checked with `.is_empty()`, or for text written into the program, such as `"3".parse()`. It doesn't hold for anything a person typed or a file held: there, a bad line stops the whole program, so use `match`, `if let` or `?` instead.

`expect` is the better promise: its message says what you were sure of, so a broken promise is easy to find.

## Example

```rust
fn main() {
    let rooms = vec!["kitchen", "hall"];
    println!("{}", rooms.get(1).unwrap());
    let floor: u32 = "2".parse().expect("the floor is a number");
    println!("floor {floor}");
    let lift: u32 = "two".parse().expect("the lift number is a number");
    println!("lift {lift}");
}
```

The first two promises hold, the third doesn't:

```
hall
floor 2

thread 'main' panicked at src/main.rs:6:35:
the lift number is a number: ParseIntError { kind: InvalidDigit }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

`rooms.get(5).unwrap()` would panic with:

```
called `Option::unwrap()` on a `None` value
```

## Try it

Predict the result. For each of the four snippets, pick whether it runs to the end or panics, and on which line. Then press **Check**. Press **Reset** to clear your picks.

## Check

Four questions, three options each, every verdict measured with cargo 1.90. Snippet 1 runs (the `if` makes sure of the `=`; prints `port: 8080`). Snippet 2 panics on line 4 (`panicked at src/main.rs:4:30`, message `three sizes`). Snippet 3 panics on line 3 (`3:36`, ``called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }``), the trap being the space in `" 7"`; line 4's fixed `"12"` never runs. Snippet 4 runs (prints `5` and `6`), the trap being the odd `pairs`, which `half` never gets. The Example's output and the `get(5).unwrap()` message (at 3:33) were measured too.
