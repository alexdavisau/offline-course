+++
key = "bill-any-items"
work_area = "editor"
editable = ["main.py"]
project = true
builds_on = ["bill-discount", "elif", "build-a-list", "indexing", "len", "for-loops", "range", "loop-by-position", "accumulating", "decisions-in-loops"]

[check]
type = "criteria"

[[check.items]]
name = "items kept in three lists"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" lists"]
timeout_secs = 15

[[check.items]]
name = "one line for every item, however many"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" lines"]
timeout_secs = 15

[[check.items]]
name = "bulk and many tags"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" tags"]
timeout_secs = 15

[[check.items]]
name = "total right for any bill"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" total"]
timeout_secs = 15

[[check.items]]
name = "line costs kept in a list"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" costs"]
timeout_secs = 15

[[check.items]]
name = "discount and free delivery still right"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" rules"]
timeout_secs = 15

[[check.items]]
name = "receipt printed exactly, for every bill"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" receipt"]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# Project: a bill with any number of items

## Concept

This is the chapter's project. There's no new idea in it. Your bill from the last chapter has exactly three items, because it has nine separate variables for them. With lists and a loop, the same program can handle any number of items, and the discount and delivery rules stay exactly as they were.

`main.py` starts as your finished bill-with-a-discount program. Money is still in whole **cents**.

## Example

One step, on different data: a restaurant tags each booking by its size, inside a loop over a list.

```python
groups = [3, 8, 15]
for size in groups:
    if size >= 10:
        label = "large party"
    elif size >= 6:
        label = "party"
    else:
        label = "small"
    print(f"{size} guests: {label}")
```

Output:

```
3 guests: small
8 guests: party
15 guests: large party
```

There's no need to copy this into `main.py`: your bill is already there, and **Reset** would undo your changes to it.

## Try it

Keep the same bill and the same receipt. Change the program so that:

1. **The items live in three lists**, in the same order: `names` (`"Pizza"`, `"Garlic bread"`, `"Lemonade"`), `prices` (1850, 650, 425) and `quantities` (2, 1, 4). The nine item variables go.
2. **One loop over the positions** prints a line for each item, `<qty> x <name>: <cost> cents`, adds the cost to `total` (start `total` at 0), and appends the cost to a list called `costs`, so that after the loop the program still has every line's cost, not only the last one.
3. **Big quantities get a tag** after `cents`: ` (bulk)` for a quantity of 10 or more, ` (many)` for 5 to 9, and nothing otherwise. For example: `10 x Water: 1000 cents (bulk)`.
4. **After the loop, everything works as before:** the `Total` line, 10% off from 5000 cents, `To pay`, `Free delivery` only when the total is over 8000 cents (before the discount), the split between 4 friends, and `Left over`.

For the bill in `main.py`, **Run** must print the same eight lines as in the last project:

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

The check also tries bills of 1 to 6 items. To test a bigger bill yourself, add items to all three lists (keep them the same length) and press **Run**. With these lists:

```python
names = ["Pasta", "Water", "Juice", "Gum"]
prices = [1200, 100, 500, 10]
quantities = [5, 10, 2, 1]
```

**Run** must print:

```
5 x Pasta: 6000 cents (many)
10 x Water: 1000 cents (bulk)
2 x Juice: 1000 cents
1 x Gum: 10 cents
Total: $80 and 10 cents
Discount: 801 cents
To pay: $72 and 9 cents
Free delivery
Each of 4 friends pays $18
Left over: 9 cents
```

Put the starting bill back before you press **Check**. Goals tick off one at a time. Press **Reset** to go back to the starting file.

## Hint

Set `total = 0` and `costs = []` before the loop, and put the item lines inside it. If `Total` shows only the last item's cost, `total = 0` is inside the loop.

## Check

Seven named goals, each checked on its own. Most run `main.py` on seven bills, with `names`, `prices` and `quantities` swapped in together: 1 to 6 items, totals of 4500, 5000, 6050, 8000, 8010, 18800 and 7000 cents, and quantities of 4, 5, 9 and 10.

- **items kept in three lists:** `names`, `prices` and `quantities` hold the starting bill.
- **one line for every item, however many:** the item lines (tags aside) are right for every bill. Too few lines says to check the loop covers every position.
- **bulk and many tags:** the item lines with their tags are right; quantities 4, 5, 9 and 10 pin both boundaries. `elif`, two `if`s or `and` all pass.
- **total right for any bill:** `total` is the bill's sum. A loop or `sum()` both pass.
- **line costs kept in a list:** `costs` holds each item's cost, in order.
- **discount and free delivery still right:** one right `Discount:` line, and `Free delivery` only over 8000 cents before the discount.
- **receipt printed exactly, for every bill:** the whole receipt, line for line.

It draws on: Project: the bill with a discount; More paths: elif; Building a list; Getting one item; Counting items; Looping over a list; Counting with range; Looping by position; Adding up in a loop; and Decisions inside a loop.
