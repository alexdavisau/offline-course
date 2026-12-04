+++
key = "borrow-rules"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Snippet 1"
question = '''
```rust
fn main() {
    let mut song = String::from("Waltzing");
    let a = &song;
    let b = &song;
    println!("{a} {b}");
    song.push_str(" Matilda");
    println!("{song}");
}
```
'''
hint = "how many & borrows may share a value, and where does each one end?"

[[check.items.options]]
text = "it compiles"
correct = true
why = "Two `&` borrows may share `song`, and both end at their last use, the first `println!`, before `push_str` borrows it with `&mut`."

[[check.items.options]]
text = "it doesn't compile: two `&mut` borrows at once"

[[check.items.options]]
text = "it doesn't compile: a `&` and a `&mut` borrow at once"
why = "`a` and `b` are last used before `push_str`, so their borrows have ended by then."

[[check.items]]
label = "Snippet 2"
question = '''
```rust
fn main() {
    let mut list = String::from("eggs");
    let first = &mut list;
    let second = &mut list;
    first.push_str(", milk");
    second.push_str(", flour");
    println!("{list}");
}
```
'''
hint = "is `first` still used after `second` is made?"

[[check.items.options]]
text = "it compiles"
why = "`first` is used again after `second` is made, so both `&mut` borrows are alive at once."

[[check.items.options]]
text = "it doesn't compile: two `&mut` borrows at once"
correct = true
why = "`first` is still used on the line after `second` is made: error E0499, at `&mut list` on line 4."

[[check.items.options]]
text = "it doesn't compile: a `&` and a `&mut` borrow at once"

[[check.items]]
label = "Snippet 3"
question = '''
```rust
fn main() {
    let mut title = String::from("Chapter");
    let look = &title;
    title.push_str(" 1");
    println!("{look}");
}
```
'''
hint = "`push_str` borrows too. What kind of borrow, and is `look` still in use?"

[[check.items.options]]
text = "it compiles"
why = "`look` is used after `push_str`, so its `&` borrow is still alive when `push_str` borrows with `&mut`."

[[check.items.options]]
text = "it doesn't compile: two `&mut` borrows at once"

[[check.items.options]]
text = "it doesn't compile: a `&` and a `&mut` borrow at once"
correct = true
why = "`push_str` borrows `title` with `&mut` while `look`, used on the next line, still borrows it with `&`: error E0502."

[[check.items]]
label = "Snippet 4"
question = '''
```rust
fn main() {
    let mut note = String::from("Call Jo");
    let change = &mut note;
    change.push_str(" at 5");
    let read = &note;
    println!("{read}");
}
```
'''
hint = "where is `change` last used?"

[[check.items.options]]
text = "it compiles"
correct = true
why = "`change` is last used on line 4, so its `&mut` borrow has ended before `read` borrows with `&`. It prints `Call Jo at 5`."

[[check.items.options]]
text = "it doesn't compile: two `&mut` borrows at once"

[[check.items.options]]
text = "it doesn't compile: a `&` and a `&mut` borrow at once"
why = "The borrows take turns: `change` is finished before `read` is made."
+++
# The borrowing rules

## Concept

The compiler checks one rule for borrows. At any moment, a value can have **either**:

- any number of `&` references, **or**
- exactly one `&mut` reference,

never both. Readers can share; a writer works alone, so nothing is read while it's being changed.

A borrow lasts from where it's made to the **last line that uses it**, not to the end of the block. Calling `.push_str` on a variable borrows it with `&mut` for that call.

Breaking the rule is an error:

| Error | Meaning |
| --- | --- |
| E0499 | two `&mut` borrows at once |
| E0502 | a `&` and a `&mut` borrow at once |

## Example

```rust
fn main() {
    let mut menu = String::from("soup");
    let edit = &mut menu;
    edit.push_str(", bread");
    let view = &menu;
    edit.push_str(", butter");
    println!("{view}");
}
```

It doesn't compile:

```
error[E0502]: cannot borrow `menu` as immutable because it is also borrowed as mutable
 --> src/main.rs:5:16
  |
3 |     let edit = &mut menu;
  |                --------- mutable borrow occurs here
4 |     edit.push_str(", bread");
5 |     let view = &menu;
  |                ^^^^^ immutable borrow occurs here
6 |     edit.push_str(", butter");
  |     ---- mutable borrow later used here
```

"Immutable" means a `&` borrow, "mutable" a `&mut` one. `edit` is used again on line 6, so its `&mut` borrow is still alive when `view` borrows on line 5. Move `edit.push_str(", butter");` up, above `let view`, and it compiles and prints `soup, bread, butter`: `edit` is finished before `view` is made.

## Try it

Predict the result. For each of the four snippets, pick whether it compiles, and if not, which rule it breaks. Then press **Check**. Press **Reset** to clear your picks.

## Check

Four questions, three options each. Snippet 1 compiles (two `&` borrows, both finished before `push_str`; prints `Waltzing Waltzing` then `Waltzing Matilda`). Snippet 2 breaks the two-`&mut` rule (E0499 at 4:18). Snippet 3 breaks the `&`-with-`&mut` rule (E0502 at 4:5, the `push_str` line). Snippet 4 compiles (the `&mut` borrow ends before the `&` one; prints `Call Jo at 5`), the trap for a learner who thinks a borrow lasts to the end of the block. Every verdict, and the Example's message and its reordered version (which compiles and prints `soup, bread, butter`), were measured with cargo 1.90.
