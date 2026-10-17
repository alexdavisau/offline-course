+++
key = "split-the-bill"
work_area = "editor"
editable = ["main.py"]
project = true
builds_on = ["variables", "numbers", "arithmetic", "division", "fstrings"]

[check]
type = "criteria"

[[check.items]]
name = "items stored with the right types"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" items"]
timeout_secs = 15

[[check.items]]
name = "total calculated (not typed in)"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" total"]
timeout_secs = 15

[[check.items]]
name = "each share and the leftover calculated"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" split"]
timeout_secs = 15

[[check.items]]
name = "receipt printed exactly"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" receipt"]
timeout_secs = 15

[[check.items]]
name = "receipt built with f-strings"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" fstrings"]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# Project: split the bill

## Concept

This is the chapter's project. There's no new idea in it. Instead, you'll use the ideas from this chapter together to build something real: a receipt for a meal shared by four friends, and how much each of them pays.

You'll draw on these lessons:

- **Variables in Python**, to store each item.
- **Numbers and text in Python**, to give each value the right type.
- **Arithmetic in Python**, to work out the costs and the total.
- **Whole division and remainders in Python**, to split the total.
- **Putting variables into text**, to print the receipt.

Every price is stored as a whole number of **cents**: $18.50 is `1850`. Whole numbers keep every sum exact, and `//` and `%` work neatly on them.

This receipt is the start of a running project. Later chapters grow it into a full bill splitter that makes decisions, repeats steps for any number of items, and reads the bill from a file.

## Example

A much smaller receipt, for one item:

```python
item = "Muffin"
price = 375
qty = 2
cost = price * qty
dollars = cost // 100
cents = cost % 100
print(f"{qty} x {item}: {cost} cents")
print(f"Total: ${dollars} and {cents} cents")
```

Output:

```
2 x Muffin: 750 cents
Total: $7 and 50 cents
```

`cost // 100` counts the whole dollars in 750 cents, and `cost % 100` is the cents left after them. Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

`main.py` has an outline of the steps as comments. Write the program under each step.

1. **Store the three items.** Use exactly these names and values. Names are text, and prices (in cents) and quantities are whole numbers:

   | Name | Price | Quantity |
   |---|---|---|
   | `item_1 = "Pizza"` | `price_1 = 1850` | `qty_1 = 2` |
   | `item_2 = "Garlic bread"` | `price_2 = 650` | `qty_2 = 1` |
   | `item_3 = "Lemonade"` | `price_3 = 425` | `qty_3 = 4` |

2. **Work out the total** in cents, and store it in `total`. Let Python do the sums from the variables above.
3. **Split it.** Store `friends = 4`. Each friend pays the same number of **whole dollars**, so make two variables:
   - `each`: the whole dollars each friend pays. One dollar from every friend is `friends * 100` cents, so whole division by that gives the dollars each.
   - `left_over`: the cents still to pay after that, using a remainder.
4. **Print the receipt.** Run must print exactly these six lines:

   ```
   2 x Pizza: 3700 cents
   1 x Garlic bread: 650 cents
   4 x Lemonade: 1700 cents
   Total: $60 and 50 cents
   Each of 4 friends pays $15
   Left over: 50 cents
   ```

   Print each line with an f-string, as in *Putting variables into text*. Each `{ }` slot holds a variable name, so store every number you print (such as each item's cost) in a variable first.

Press **Run** as you go to see what your program prints. Press **Check** to see which goals you've reached; they tick off one at a time. Press Reset to go back to the starting file.

## Hint

If `each` comes out far too big, Python divided first and multiplied afterwards. Brackets make it work out `friends * 100` first (see *Arithmetic operators*).

## Check

Five named goals, each checked on its own:

- **items stored with the right types:** `item_1`–`item_3` are the `str` values above, and `price_1`–`price_3` and `qty_1`–`qty_3` are the `int` values above.
- **total calculated (not typed in):** `total` is the int `6050`, worked out with an expression.
- **each share and the leftover calculated:** `friends` is `4`, and `each` (`15`) and `left_over` (`50`) are worked out with expressions.
- **receipt printed exactly:** Run prints the six receipt lines above and nothing else.
- **receipt built with f-strings:** the file has at least six f-strings with a `{}` slot.

It draws on: Variables in Python, Numbers and text in Python, Arithmetic in Python, Whole division and remainders in Python, Putting variables into text, and Printing text.
