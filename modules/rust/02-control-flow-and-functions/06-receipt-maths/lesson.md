+++
key = "receipt-maths"
work_area = "editor"
editable = ["src/main.rs", "Cargo.toml"]
needs_setup = "get-set-up"
project = true
builds_on = ["expressions-and-statements", "if-expression", "functions", "tuples"]

[check]
type = "criteria"

[[check.items]]
name = "line_cost multiplies price by quantity"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "line_cost"]
timeout_secs = 20

[[check.items]]
name = "discount is 10% from 5000 cents"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "discount"]
timeout_secs = 20

[[check.items]]
name = "split gives dollars each and cents left over"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "split"]
timeout_secs = 20

[[check.items]]
name = "receipt printed exactly"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "receipt"]
timeout_secs = 20

[[check.items]]
name = "other bills worked out"
[check.items.check]
type = "command"
run = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--manifest-path", "$MODULE_DIR/_lib/checkkit/Cargo.toml", "--", "$LESSON_DIR", "bills"]
timeout_secs = 20

[run]
cmd = ["cargo", "run", "--offline", "-q", "--config", 'build.target-dir="../.rust-target"', "--config", "profile.dev.debug=0"]
timeout_secs = 30
+++
# Project: receipt maths

## Concept

This is the chapter's project. There's no new idea in it: you'll use functions, `if` and tuples to print a restaurant bill, split between friends. It's the bill from the Python course's projects, in Rust; you don't need to have done that course.

Money is in whole **cents**, as `u32` values, so every sum stays exact: 1850 cents is $18.50.

## Example

One step of a different bill: a delivery fee, free for orders of 3000 cents or more.

```rust
fn delivery(total: u32) -> u32 {
    if total >= 3000 {
        0
    } else {
        500
    }
}

fn main() {
    let order = 2480;
    let fee = delivery(order);
    if fee == 0 {
        println!("Delivery: free");
    } else {
        println!("Delivery: {fee} cents");
    }
    println!("Order: ${} and {} cents", order / 100, order % 100);
}
```

Output:

```
Delivery: 500 cents
Order: $24 and 80 cents
```

Press **Run** to see it for yourself.

## Try it

`src/main.rs` stores three items, each with a name, a price in cents and a quantity, and the number of friends. Keep those lines as they are. Above `main`, write three functions, starting with these lines:

```rust
fn line_cost(price: u32, qty: u32) -> u32 {
fn discount(total: u32) -> u32 {
fn split(to_pay: u32, friends: u32) -> (u32, u32) {
```

- `line_cost` gives the price times the quantity.
- `discount` gives 10% of the total, rounded down to whole cents, when the total is 5000 cents or more; otherwise 0.
- `split` shares what's left to pay: the whole dollars each friend pays, then the cents left over.

Then use them in `main` to print the receipt. For the bill in `src/main.rs`, **Run** must print exactly:

```
2 x Pizza: 3700 cents
1 x Garlic bread: 650 cents
4 x Lemonade: 1700 cents
Total: $60 and 50 cents
Discount: 605 cents
To pay: $54 and 45 cents
Each of 4 friends pays $13
Left over: 245 cents
```

With no discount, the line is `Discount: none`. The check also calls your functions with other values, and tries other bills: change the quantities and press **Run** to test them yourself.

Press **Run** as you go, and **Check** whenever you like: each goal ticks off on its own. Press **Reset** to go back to the starting files.

## Hint

In `split`, each friend pays whole dollars, so one round of paying takes `friends * 100` cents. `/` and `%` do the rest.

## Check

Five goals. A compiler error fails them all with its message. The function goals run hidden tests with `u32` values; a function that isn't written yet gets "write the function …"; one with another first line gets the keep-the-first-line message.

- **line_cost multiplies price by quantity:** `line_cost` of (1850, 2), (425, 4), (999, 1) and (0, 5) gives 3700, 1700, 999 and 0.
- **discount is 10% from 5000 cents:** 4999 gives 0, 5000 gives 500, 6050 gives 605, 5009 gives 500 (rounded down), 0 gives 0. 4999 giving a discount, or 5000 not, gets a message about "or more".
- **split gives dollars each and cents left over:** (5445, 4) gives (13, 245), (4500, 4) gives (11, 100), (399, 4) gives (0, 399), (1000, 3) gives (3, 100), (100, 1) gives (1, 0).
- **receipt printed exactly:** the eight lines above, and nothing more.
- **other bills worked out:** copies with `qty_1 = 1, qty_3 = 1` (total 2925, `Discount: none`), `qty_2 = 2, qty_3 = 0` (total exactly 5000, discount 500) and `qty_1 = 4, friends = 3` (total 9750, three friends) must print their receipts exactly, worked out.

It draws on: Blocks have values; if, else if, else; Functions; and Tuples: two values in one. Its money in cents and its receipt are those of the Python course's split-the-bill and bill-discount projects.
