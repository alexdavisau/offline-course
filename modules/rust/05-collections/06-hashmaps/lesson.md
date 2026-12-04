+++
key = "hashmaps"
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
# HashMap

## Concept

A **`HashMap<K, V>`** stores values of type `V` under **keys** of type `K`, each key once. A `HashMap<String, u32>` could keep each guest's age under their name.

It isn't available by default: `use std::collections::HashMap;` at the top of the file brings the name into **scope**, so the code below can say `HashMap`.

```rust
let mut ages: HashMap<String, u32> = HashMap::new();
ages.insert(String::from("Ana"), 34);
```

`.insert(k, v)` stores `v` under `k`, replacing a value already there. `.get(&k)` gives an `Option<&V>`: `Some` of a reference to the value, or `None` when the key is missing. With `String` keys, a `&str` works: `ages.get("Ana")`. `.contains_key("Ana")` gives a `bool`, and `.len()` the number of keys.

`for (name, age) in &ages` visits every key and value, in **no fixed order**: it can change from one run to the next.

## Example

```rust
use std::collections::HashMap;

fn main() {
    let mut stock: HashMap<String, u32> = HashMap::new();
    stock.insert(String::from("pens"), 12);
    stock.insert(String::from("tape"), 3);
    stock.insert(String::from("pens"), 15);
    println!("{:?}", stock.get("pens"));
    println!("{:?}", stock.get("glue"));
    if stock.contains_key("tape") {
        println!("tape in stock");
    }
}
```

Output:

```
Some(15)
None
tape in stock
```

Press **Run** to see it for yourself.

## Try it

A café keeps its prices, in cents, in a map from each item's name. In `src/main.rs`:

1. At the top, bring `HashMap` into scope.
2. In `main`, insert three prices into `menu`: `flat white` 550, `muffin` 480 and `tea` 400.
3. Above `main`, write two functions, starting with these lines:

```rust
fn price_of(prices: &HashMap<String, u32>, item: &str) -> u32 {
fn order_total(prices: &HashMap<String, u32>, items: &[&str]) -> u32 {
```

- `price_of` gives the item's price, or 0 when the map doesn't have it.
- `order_total` adds up the prices of every item in `items`, with `price_of`.

`main` already calls them, so **Run** shows:

```
400
0
1430
```

The check also calls them with other maps and orders. Press **Run**, then **Check**. Press **Reset** to go back to the starting files.

## Hint

`.get` gives a reference to the price, inside `Some`: `match` it, and dereference the price with `*` to give it back.

## Check

Both functions must be written (else "write the function …"), and `src/main.rs` must print exactly the three lines. Hidden tests then build a map of `scone` 450 and `chai` 520: `price_of` of `scone` gives 450, of `Scone` 0 (keys match exactly) and of `cake` 0; `order_total` of `[]` gives 0, of `["chai", "chai", "scone"]` 1490 (a repeated item counts each time), and of `["cake", "chai"]` 520. `prices[item]` in place of `.get` panics for a missing item; returning inside the loop of `order_total` counts only the first item. Another first line gets the keep message naming both. Right variants tried: `if let Some(p) = prices.get(item)`, `prices.contains_key(item)` then `prices[item]`, and `order_total` adding `price_of(prices, item)` for `item` a `&&str`. Measured with cargo 1.90: the Example's output; a `for` over a two-key map printed `tape 3` first on one of three runs and `pens 15` first on the other two; `stock.insert("a", 1)` on a `HashMap<String, u32>` is E0308 "expected `String`, found `&str`".
