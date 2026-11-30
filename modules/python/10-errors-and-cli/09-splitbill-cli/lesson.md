+++
key = "splitbill-cli"
work_area = "editor"
editable = ["main.py", "orders.csv"]
project = true
builds_on = ["bill-from-csv", "csv-module", "what-is-an-exception", "try-except", "exit-codes", "argparse", "main-guard"]

[check]
type = "criteria"

[[check.items]]
name = "the bill for a good file"
[check.items.check]
type = "python"
script = "check.py"
args = ["bill"]
timeout_secs = 15

[[check.items]]
name = "--people and --tip work"
[check.items.check]
type = "python"
script = "check.py"
args = ["options"]
timeout_secs = 15

[[check.items]]
name = "a missing file: a clear message, exit code 1"
[check.items.check]
type = "python"
script = "check.py"
args = ["missing"]
timeout_secs = 15

[[check.items]]
name = "a bad number: names its line, exit code 1"
[check.items.check]
type = "python"
script = "check.py"
args = ["bad-number"]
timeout_secs = 15

[[check.items]]
name = "bad options refused, no traceback"
[check.items.check]
type = "python"
script = "check.py"
args = ["bad-options"]
timeout_secs = 15

[[check.items]]
name = "importing main.py runs nothing"
[check.items.check]
type = "python"
script = "check.py"
args = ["import"]
timeout_secs = 15

[run]
python = "main.py"
+++
# Project: the splitbill command

## Concept

This is the chapter's project. There's no new idea in it. The bill becomes a real command-line program, `splitbill`: give it a CSV of orders and how to split it, and it prints the split. It also has to cope with the mistakes people make when they type a command, with a clear message instead of a traceback.

## Example

One step, on different data: an option that must be at least 1, refused with `argparse`'s own error.

```python
import argparse

parser = argparse.ArgumentParser()
parser.add_argument("--nights", type=int, default=1)
args = parser.parse_args()
if args.nights < 1:
    parser.error("--nights must be 1 or more")
```

`parser.error` prints the usage and the message to standard error, and exits with code 2, as for any argument `argparse` refuses.

## Try it

`main.py` starts with `format_line`, `apply_discount` and `money` (which shows cents as `$76 and 50 cents`). Your lesson folder has the same `orders.csv` as **Project: the bill from a CSV file**. Make `main.py` work as:

```
python3 main.py [ORDERS] [--people N] [--tip PERCENT]
```

(`py main.py` on Windows.)

- `ORDERS`: the CSV file; if it's left out, `orders.csv` (use `nargs="?"` and `default="orders.csv"` in `add_argument`).
- `--people`: a whole number, default 1, refused (with `parser.error`) if less than 1.
- `--tip`: a whole-number percentage, default 0.

It prints, for **Run** (no arguments):

```
2 x Pizza: 3700 cents
1 x Garlic bread: 650 cents
4 x Lemonade: 1700 cents
1 x Ham, cheese and pineapple: 1600 cents
Total: $76 and 50 cents
Discount: 765 cents
Tip: none
To pay: $68 and 85 cents
Each of 1 pays 6885 cents
```

Free items are skipped. The tip is worked out on the amount after the discount, in whole cents, and shown as `Tip: 688 cents` when there is one; `To pay` includes it. Each share is `to_pay // people`.

When something's wrong, print a message to standard error and exit with code 1, never a traceback:

- the file isn't there: a message naming the file;
- a price or quantity isn't a whole number: a message naming its line in the file (the header is line 1).

All of it goes in `main()`, called under `if __name__ == "__main__":`. Goals tick off one at a time. Press **Reset** to go back to the starting files.

## Hint

Count lines as you go through the rows: the first row after the header is line 2. `except FileNotFoundError:` catches the missing file.

## Check

Six named goals, each checked by running `main.py` with arguments, on the check's own CSV files:

- **the bill for a good file:** for the starting orders, a total of exactly $50 with quoted names, and free items only, with no options, the output is exact.
- **--people and --tip work:** with `--people 4 --tip 10`, `--tip 15 --people 3`, and `--people 2` (options in any order), the output is exact, including the `Tip:` line and the share.
- **a missing file: a clear message, exit code 1:** exit code 1, the file's name on standard error, nothing on standard output, no traceback.
- **a bad number: names its line, exit code 1:** a file whose line 3 has the price `abc`, and one whose line 4 has the quantity `2.5`: exit code 1, `line 3` (or `line 4`) on standard error, no traceback.
- **bad options refused, no traceback:** `--people 0`, `--people four` and `--tip lots` each exit with code 2 and no traceback.
- **importing main.py runs nothing:** importing it prints nothing and doesn't read any arguments.

No message shows a right value.

It draws on: Project: the bill from a CSV file; Reading a CSV file: import and the csv module; What an exception is; Catching an error: try and except; Saying it failed: exit codes and error output; Arguments made easy: argparse; and Run it, or use it: if __name__ == "__main__".
