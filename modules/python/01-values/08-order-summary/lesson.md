+++
key = "order-summary"
work_area = "editor"
editable = ["main.py"]
project = true
builds_on = ["hello", "variables", "numbers", "booleans"]

[check]
type = "criteria"

[[check.items]]
name = "facts stored with the right types"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" facts"]
timeout_secs = 15

[[check.items]]
name = "summary printed exactly"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" summary"]
timeout_secs = 15

[[check.items]]
name = "summary printed from variables (not typed out)"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" variables"]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# Project: the café order

## Concept

This is the chapter's project. There's no new idea in it. Instead, you'll use the ideas from this chapter together: printing, variables, and the types `str`, `int` and `bool`.

You'll store the facts of a café order, then print a labelled summary of them. Prices are stored in whole **cents**: $4.50 is `450`.

This order is the start of a running project. The next chapter calculates with facts like these, and grows them into a bill splitter.

## Example

A smaller order, for one item and different facts:

```python
item = "Tea"
qty = 3
member = False
print("Item:")
print(item)
print("Quantity:")
print(qty)
print("Member:")
print(member)
```

Output:

```
Item:
Tea
Quantity:
3
Member:
False
```

Each fact gets a label line, then its value on the line below. The label is text in quotes, and the value is a variable with no quotes. Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

`main.py` has an outline of the steps as comments. Write the program under each step.

1. **Store the order.** Use exactly these names and values:

   | Name | Value |
   |---|---|
   | `item_1` | `"Flat white"` |
   | `qty_1` | `2` |
   | `price_1` | `450` |
   | `item_2` | `"Banana bread"` |
   | `qty_2` | `1` |
   | `price_2` | `600` |
   | `loyalty_card` | `True` |

2. **Print the summary.** **Run** must print exactly these lines:

   ```
   Order summary
   Item 1:
   Flat white
   Quantity 1:
   2
   Price 1 in cents:
   450
   Item 2:
   Banana bread
   Quantity 2:
   1
   Price 2 in cents:
   600
   Loyalty card used:
   True
   ```

   Print each value by using its variable, not by typing it out again. The labels are text.

Press **Run** as you go to see what your program prints. Press **Check** to see which goals you've reached; they tick off one at a time. Press **Reset** to go back to the starting file.

## Hint

If a number or `True` shows up with quotes round it in your variable lines, Python stores it as text. Numbers and `True` are written without quotes, and `True` has a capital letter.

## Check

Three named goals, each checked on its own:

- **facts stored with the right types:** `item_1` and `item_2` are the `str` values above, `qty_1`, `price_1`, `qty_2` and `price_2` are the `int` values above, and `loyalty_card` is the `bool` `True`.
- **summary printed exactly:** Run prints the fifteen lines above and nothing else (spaces at the ends of lines and blank lines at the end are ignored).
- **summary printed from variables (not typed out):** the values still print when the variables are given different values, so the program uses the variables rather than typing the values again.

It draws on: Printing text, Variables in Python, Numbers and text in Python, and True and False in Python.
