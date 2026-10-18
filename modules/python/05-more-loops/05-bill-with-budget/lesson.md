+++
key = "bill-with-budget"
work_area = "editor"
editable = ["main.py"]
project = true
builds_on = ["bill-any-items", "for-loops", "loop-by-position", "accumulating", "decisions-in-loops", "while-loops", "break", "continue"]

[check]
type = "criteria"

[[check.items]]
name = "free items skipped"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" free"]
timeout_secs = 15

[[check.items]]
name = "stops at the first item over the budget"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" budget"]
timeout_secs = 15

[[check.items]]
name = "total and costs count only what's on the bill"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" totals"]
timeout_secs = 15

[[check.items]]
name = "fewest friends, nobody over $20"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" friends"]
timeout_secs = 15

[[check.items]]
name = "friends found with a while loop"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" while"]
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
# Project: a bill with a budget

## Concept

This is the chapter's project. There's no new idea in it. Your bill from the last project now has three new rules: the group has a budget, some items are free, and the bill is split between as few friends as it needs.

Tonight not everyone has to pay: friends chip in up to $20 each, and you work out how many need to. So the `Each of` line no longer always says 4.

`main.py` starts as your finished bill-with-any-items program, with three more items in the lists and two new values: `budget` and `max_share`. Money is still in whole **cents**.

## Example

One step, on different data: a shopper stops at the first thing that would take them over a $20 limit.

```python
limit = 2000
spent = 0
for price in [800, 900, 700, 100]:
    if spent + price > limit:
        print(f"Stop: {price} would go over")
        break
    spent = spent + price
print(f"Spent: {spent}")
```

Output:

```
Stop: 700 would go over
Spent: 1700
```

The `100` is never looked at, even though it would fit. There's no need to copy this into `main.py`: your bill is already there, and **Reset** would undo your changes to it.

## Try it

Keep the receipt as it is, and add three rules:

1. **Free items are skipped.** An item with a price of 0 gets no line and adds nothing. Skip it with `continue`.
2. **Stop at the budget.** Before adding an item, check whether its cost would take `total` over `budget`. If it would, print `Over budget: <name> and anything after it left off (items kept: <n>)`, where `<n>` is how many costs are in `costs` so far (use `len`), and stop the loop with `break`, so neither it nor anything after it is added. Exactly reaching the budget is fine.
3. **As few friends as needed.** Instead of always 4 friends, start with `friends = 1`, and use a `while` loop to add one more friend while `to_pay` is more than `friends * max_share`. So nobody pays more than $20 (2000 cents). Then split `to_pay` between them as before.

The tags, the discount and free delivery work as before, on the items that made it onto the bill. For the bill in `main.py`, 3 friends are enough to keep everyone at $20 or less, so the `Each of` line now says 3, not 4. **Run** must print:

```
2 x Pizza: 3700 cents
1 x Garlic bread: 650 cents
4 x Lemonade: 1700 cents
Over budget: Tiramisu and anything after it left off (items kept: 3)
Total: $60 and 50 cents
Discount: 605 cents
To pay: $54 and 45 cents
Each of 3 friends pays $18
Left over: 45 cents
```

The check also tries other bills and budgets. Try `budget = 7250` yourself: Tiramisu then fits exactly, and Mints is left off instead. Put `budget` back to 7000 before you press **Check**. Goals tick off one at a time. Press **Reset** to go back to the starting file.

## Hint

If **Run** never finishes, the `while` loop isn't changing `friends`: the line that adds 1 must be indented under the `while`. If the Mints line appears after the `Over budget` line, the budget test uses `continue` where it needs `break`.

## Check

Six named goals, each checked on its own. All but the while-loop goal run `main.py` on six bills, with `names`, `prices`, `quantities` and `budget` swapped in together: the starter's bill with budgets of 7000 and 7250 (exactly reached), a bill with free items first and last, one that goes over the budget on its second item, one with 4000 cents to pay (exactly two $20 shares), and a five-item bill with a free item, bulk and many tags, and free delivery.

- **free items skipped:** no line for an item whose price is 0.
- **stops at the first item over the budget:** the right `Over budget:` line, with how many items were kept (or none when everything fits), and no item from it onwards on the bill.
- **total and costs count only what's on the bill:** `total` and `costs` leave out free items and everything from the over-budget item on.
- **fewest friends, nobody over $20:** `friends` is the smallest number so that `friends * max_share` is at least `to_pay`, and the `Each of` and `Left over:` lines use it.
- **friends found with a while loop:** `friends` is changed inside a `while` loop, as rule 3 says.
- **receipt printed exactly, for every bill:** the whole receipt, line for line.

A loop that never ends fails every goal with "your script ran for more than 3 s — is there an infinite loop?".

It draws on: Project: a bill with any number of items; Looping over a list; Looping by position; Adding up in a loop; Decisions inside a loop; Repeating with while; Leaving a loop early: break; and Skipping a pass: continue.
