+++
key = "bill-from-csv"
work_area = "editor"
editable = ["main.py", "orders.csv"]
project = true
builds_on = ["refactor-the-bill", "continue", "split-and-join", "open-and-read", "with-open", "writing-files", "csv-module"]

[check]
type = "criteria"

[[check.items]]
name = "a line per paid item, in order"
[check.items.check]
type = "python"
script = "check.py"
args = ["items"]
timeout_secs = 15

[[check.items]]
name = "total, discount and to pay lines"
[check.items.check]
type = "python"
script = "check.py"
args = ["totals"]
timeout_secs = 15

[[check.items]]
name = "receipt.txt written, one line each"
[check.items.check]
type = "python"
script = "check.py"
args = ["file"]
timeout_secs = 15

[[check.items]]
name = "Run says how many lines were written"
[check.items.check]
type = "python"
script = "check.py"
args = ["printed"]
timeout_secs = 15

[[check.items]]
name = "every file opened with with"
optional = true
[check.items.check]
type = "python"
script = "check.py"
args = ["with"]
timeout_secs = 15

[run]
python = "main.py"
+++
# Project: the bill from a CSV file

## Concept

This is the chapter's project. There's no new idea in it. Until now the bill's items were typed into `main.py`. Now they come from a CSV file, the kind a till or a spreadsheet saves, and the receipt goes into a file of its own instead of the screen.

## Example

One step, on different data: reading a CSV of rainfall and writing a one-line summary file.

```python
import csv

with open("rain.csv", encoding="utf-8", newline="") as f:
    rows = list(csv.reader(f))
wettest = rows[1]
for row in rows[1:]:
    if int(row[1]) > int(wettest[1]):
        wettest = row
with open("summary.txt", "w", encoding="utf-8") as f:
    f.write(f"Wettest: {wettest[0]}\n")
```

## Try it

Your lesson folder has `orders.csv`, with the header `name,price,quantity` (price in cents):

```
name,price,quantity
Pizza,1850,2
Tap water,0,4
Garlic bread,650,1
Lemonade,425,4
"Ham, cheese and pineapple",1600,1
```

`main.py` starts with `orders_file`, `receipt_file`, and `format_line` and `apply_discount` from **Project: refactor the bill**. Below them:

1. Read `orders_file` with the `csv` module. Skip the header, and skip free items (price 0), as the bill always has.
2. Write `receipt_file`, one line each: the item lines from `format_line`, then `Total: $76 and 50 cents`, then `Discount: 765 cents` (or `Discount: none`), then `To pay: $68 and 85 cents`.
3. Print only `Wrote 7 lines` (with the right number).

For the starting file, `receipt.txt` should be:

```
2 x Pizza: 3700 cents
1 x Garlic bread: 650 cents
4 x Lemonade: 1700 cents
1 x Ham, cheese and pineapple: 1600 cents
Total: $76 and 50 cents
Discount: 765 cents
To pay: $68 and 85 cents
```

The check also tries other CSV files, and reads back the file your program writes. Goals tick off one at a time. Stretch goal: open every file with `with`. Press **Reset** to go back to the starting files.

## Hint

Build the receipt as a list of lines first, then write them all in one `with` block, each with `\n` on the end. `len()` of that list is the number to print.

## Check

Four named goals, plus a stretch goal, each checked by running `main.py` with `orders_file` pointing at other CSV files (the starting one; a total of exactly $50 with quoted names; free items only; and eight items with bulk and many tags) and `receipt_file` at a new file:

- **a line per paid item, in order:** the file's first lines are `format_line`'s lines for the paid items, in the CSV's order.
- **total, discount and to pay lines:** the last three lines, with the bill's discount rule (10% off at $50 or more, `Discount: none` below it).
- **receipt.txt written, one line each:** the whole file is exactly those lines, each ending in a newline, and nothing else.
- **Run says how many lines were written:** Run prints exactly `Wrote N lines`.
- **every file opened with with** (stretch): every `open` is in a `with` block.

No message shows a right value.

It draws on: Project: refactor the bill; Skipping a pass: continue; Cutting text up and joining it: split and join; Opening and reading a file; Closing files for you: with; Writing a file; and Reading a CSV file: import and the csv module.
