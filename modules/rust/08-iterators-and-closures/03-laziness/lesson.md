+++
key = "laziness"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Snippet 1"
question = '''
```rust
fn main() {
    let names = vec!["Ada", "Lin", "Bo"];
    names.iter().map(|n| {
        println!("hello {n}");
        n.len()
    });
    println!("done");
}
```
'''
hint = "what consumes the iterator that map makes?"

[[check.items.options]]
text = "`hello Ada`, `hello Lin`, `hello Bo`, then `done`"
why = "That's what it would print if map ran its closure when written, but nothing ever asks this iterator for an item."

[[check.items.options]]
text = "`done`, then `hello Ada`, `hello Lin`, `hello Bo`"

[[check.items.options]]
text = "only `done`"
correct = true
why = "Nothing consumes the iterator, so its closure never runs. It compiles, with the warning \"unused `Map` that must be used\"."

[[check.items.options]]
text = "nothing: it doesn't compile"
why = "An unused iterator is only a warning, not an error."

[[check.items]]
label = "Snippet 2"
question = '''
```rust
fn main() {
    let marks = vec![3, 8, 6];
    let kept: Vec<_> = marks
        .iter()
        .filter(|m| {
            println!("test {m}");
            **m > 5
        })
        .map(|m| {
            println!("keep {m}");
            m * 10
        })
        .collect();
    println!("{:?}", kept);
}
```
'''
hint = "does each item go through the whole chain before the next one starts?"

[[check.items.options]]
text = "`test 3`, `test 8`, `test 6`, `keep 8`, `keep 6`, then `[80, 60]`"
why = "That's each step over the whole list in turn. The items go through the chain one at a time instead."

[[check.items.options]]
text = "`test 3`, `test 8`, `keep 8`, `test 6`, `keep 6`, then `[80, 60]`"
correct = true
why = "Each item goes through filter and then, if it's kept, through map, before the next item starts. 3 is dropped by filter, so map never sees it."

[[check.items.options]]
text = "`test 3`, `keep 3`, `test 8`, `keep 8`, `test 6`, `keep 6`, then `[80, 60]`"
why = "filter drops 3, so it goes no further: map never sees it."

[[check.items.options]]
text = "only `[80, 60]`"

[[check.items]]
label = "Snippet 3"
question = '''
```rust
fn main() {
    let sizes = vec![2, 5];
    let bigger = sizes.iter().map(|s| {
        println!("growing {s}");
        s * 3
    });
    println!("ready");
    let all: Vec<_> = bigger.collect();
    println!("{:?}", all);
}
```
'''
hint = "on which line is the iterator consumed?"

[[check.items.options]]
text = "`growing 2`, `growing 5`, `ready`, then `[6, 15]`"
why = "Making the iterator on line 3 does no work: its closure only runs when collect asks for the items."

[[check.items.options]]
text = "`ready`, then `[6, 15]`"
why = "collect does consume the iterator, so the closure runs, printing as it goes."

[[check.items.options]]
text = "`ready`, `growing 2`, `growing 5`, then `[6, 15]`"
correct = true
why = "`bigger` only describes the work. It runs when `collect` consumes it, after `ready` is printed."
+++
# Iterators are lazy

## Concept

An adaptor such as `map` or `filter` does no work where it's written. It only describes the steps, making an iterator that's **lazy**: nothing happens until something **consumes** it, asking it for its items. `.collect()` consumes one, and so does a `for` loop over it.

An iterator nobody consumes does nothing at all. The compiler warns "unused `Map` that must be used", with the note "iterators are lazy and do nothing unless consumed". It's only a warning: the program still runs.

When an iterator is consumed, the items go through one at a time. The first item passes through every step of the chain, then the second, and so on. An item that `filter` drops goes no further. So the steps' work is interleaved, not done one step at a time over the whole list.

## Example

```rust
fn main() {
    let prices = vec![4, 7];
    for p in prices.iter().map(|p| {
        println!("pricing {p}");
        p + 1
    }) {
        println!("got {p}");
    }
    println!("end");
}
```

Output:

```
pricing 4
got 5
pricing 7
got 8
end
```

The `for` loop asks for one item, `map` works it out, the loop's block runs, then the loop asks for the next.

## Try it

Predict the result. For each of the three snippets, pick what it prints. Then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions. Snippet 1: only `done` (nothing consumes the `map`; measured warning "unused `Map` that must be used" with the note "iterators are lazy and do nothing unless consumed"). Snippet 2: `test 3`, `test 8`, `keep 8`, `test 6`, `keep 6`, `[80, 60]` (items one at a time; a dropped item never reaches `map`), the trap being all tests first. Snippet 3: `ready`, `growing 2`, `growing 5`, `[6, 15]` (making the iterator does nothing; `collect` runs it). Every output, and the Example's, measured with cargo 1.90.
