+++
key = "iter-and-into-iter"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Snippet 1"
question = '''
```rust
fn main() {
    let mut names = vec![String::from("Ivy"), String::from("Oz")];
    let sizes: Vec<usize> = names.iter().map(|n| n.len()).collect();
    names.push(String::from("Bea"));
    println!("{:?} {}", sizes, names.len());
}
```
'''
hint = "does `.iter()` borrow or move, and is the borrow still in use at `push`?"

[[check.items.options]]
text = "it compiles"
correct = true
why = "`.iter()` only borrows `names`, and `sizes` holds numbers, not references, so the borrow is over before `push`. It prints `[3, 2] 3`."

[[check.items.options]]
text = "it doesn't compile: the `Vec` was moved (E0382)"
why = "`.iter()` borrows; only `.into_iter()` moves."

[[check.items.options]]
text = "it doesn't compile: the `Vec` isn't `mut` (E0596)"

[[check.items.options]]
text = "it doesn't compile: it changes an item through a `&` reference (E0594)"

[[check.items]]
label = "Snippet 2"
question = '''
```rust
fn main() {
    let names = vec![String::from("Ivy"), String::from("Oz")];
    for n in names.into_iter() {
        println!("{n}");
    }
    println!("{}", names.len());
}
```
'''
hint = "what happens to `names` when `.into_iter()` is called?"

[[check.items.options]]
text = "it compiles"
why = "`.into_iter()` moves `names`, so the last line uses a moved value."

[[check.items.options]]
text = "it doesn't compile: the `Vec` was moved (E0382)"
correct = true
why = "`.into_iter()` takes `names` by value, so `names.len()` on line 6 is \"borrow of moved value\"."

[[check.items.options]]
text = "it doesn't compile: the `Vec` isn't `mut` (E0596)"

[[check.items.options]]
text = "it doesn't compile: it changes an item through a `&` reference (E0594)"

[[check.items]]
label = "Snippet 3"
question = '''
```rust
fn main() {
    let scores = vec![4, 7];
    for s in scores.iter_mut() {
        *s += 1;
    }
    println!("{:?}", scores);
}
```
'''
hint = "what does `.iter_mut()` need from the `let`?"

[[check.items.options]]
text = "it compiles"
why = "`.iter_mut()` borrows the `Vec` to change it, which needs `let mut scores`."

[[check.items.options]]
text = "it doesn't compile: the `Vec` was moved (E0382)"

[[check.items.options]]
text = "it doesn't compile: the `Vec` isn't `mut` (E0596)"
correct = true
why = "`scores` is made with `let`, not `let mut`, so it can't be borrowed to change: \"cannot borrow `scores` as mutable\"."

[[check.items.options]]
text = "it doesn't compile: it changes an item through a `&` reference (E0594)"
why = "`.iter_mut()` gives `&mut` references; the trouble is the `let` without `mut`."

[[check.items]]
label = "Snippet 4"
question = '''
```rust
fn main() {
    let names = vec![String::from("Ivy"), String::from("Oz")];
    for n in &names {
        println!("{n}");
    }
    println!("{}", names.len());
}
```
'''
hint = "what does the `&` in `&names` do to the loop?"

[[check.items.options]]
text = "it compiles"
correct = true
why = "`for n in &names` loops over a borrow, so `names` isn't moved and is still usable. It prints `Ivy`, `Oz`, then `2`."

[[check.items.options]]
text = "it doesn't compile: the `Vec` was moved (E0382)"
why = "Only `for n in names` moves the `Vec`; with `&names`, the loop borrows it."

[[check.items.options]]
text = "it doesn't compile: the `Vec` isn't `mut` (E0596)"

[[check.items.options]]
text = "it doesn't compile: it changes an item through a `&` reference (E0594)"

[[check.items]]
label = "Snippet 5"
question = '''
```rust
fn main() {
    let mut scores = vec![4, 7];
    for s in scores.iter() {
        *s += 1;
    }
    println!("{:?}", scores);
}
```
'''
hint = "what kind of reference does `.iter()` give?"

[[check.items.options]]
text = "it compiles"
why = "`.iter()` gives `&` references, which can only read."

[[check.items.options]]
text = "it doesn't compile: the `Vec` was moved (E0382)"

[[check.items.options]]
text = "it doesn't compile: the `Vec` isn't `mut` (E0596)"
why = "`scores` is `mut` here; the items come as `&` references all the same."

[[check.items.options]]
text = "it doesn't compile: it changes an item through a `&` reference (E0594)"
correct = true
why = "`.iter()` gives `&` references, so `*s += 1` is E0594. The compiler suggests `.iter_mut()`."
+++
# iter, iter_mut and into_iter

## Concept

Three methods make an iterator over a `Vec`. They differ in how they hold it, as in **Ownership**:

| Method | Items | The `Vec` afterwards |
| --- | --- | --- |
| `.iter()` | `&T`, borrowed to read | still usable |
| `.iter_mut()` | `&mut T`, borrowed to change | still usable; it needs `let mut` |
| `.into_iter()` | `T`, the values themselves | moved: it can't be used again |

With `.iter_mut()`, change an item through its reference with `*`, as in `*x += 1`. Without `let mut` on the `Vec`, it's error E0596. Changing an item through `.iter()`'s `&` references is error E0594.

`.into_iter()` hands over the values, so the closure owns each one. Using the `Vec` after it is E0382, "borrow of moved value". A `for x in v` loop calls `.into_iter()` for you, which is why it moves `v`.

## Example

```rust
fn main() {
    let mut cups = vec![1, 2, 3];
    for c in cups.iter_mut() {
        *c += 10;
    }
    println!("{:?}", cups);
    let lids = vec![String::from("red"), String::from("blue")];
    let total: usize = lids.iter().map(|l| l.len()).sum();
    println!("{total} {}", lids.len());
    let caps: Vec<String> = lids.into_iter().map(|l| l.to_uppercase()).collect();
    println!("{:?}", caps);
}
```

Output:

```
[11, 12, 13]
7 2
["RED", "BLUE"]
```

`lids` is used after `.iter()`, then moved by `.into_iter()` on its last use.

## Try it

Predict the result. For each of the five snippets, pick whether it compiles, and if not, why. Then press **Check**. Press **Reset** to clear your picks.

## Check

Five questions, four options each. Snippet 1 compiles (`.iter()` borrows, and the borrow ends at `collect` because `sizes` holds `usize` values; prints `[3, 2] 3`). Snippet 2: E0382 "borrow of moved value: `names`" at 6:20, after `.into_iter()`. Snippet 3: E0596 "cannot borrow `scores` as mutable, as it is not declared as mutable". Snippet 4 compiles (`for n in &names` borrows; prints `Ivy`, `Oz`, `2`), the contrast with snippet 2's move. Snippet 5: E0594 "cannot assign to `*s`, which is behind a `&` reference", with the help "use mutable method: `iter_mut()`". Every verdict and the Example's output were measured with cargo 1.90.
