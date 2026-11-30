+++
key = "aligned-receipt"
work_area = "editor"
editable = ["main.py"]
project = true
builds_on = ["methods", "for-loops", "accumulating", "slicing", "split-and-join", "strip-and-replace", "what-is-a-width", "format-specs"]

[check]
type = "criteria"

[[check.items]]
name = "names tidied and cut to fit"
[check.items.check]
type = "python"
script = "check.py"
args = ["names"]
timeout_secs = 15

[[check.items]]
name = "costs in dollars, two decimal places"
[check.items.check]
type = "python"
script = "check.py"
args = ["costs"]
timeout_secs = 15

[[check.items]]
name = "columns lined up, 30 characters wide"
[check.items.check]
type = "python"
script = "check.py"
args = ["columns"]
timeout_secs = 15

[[check.items]]
name = "header, rules and total"
[check.items.check]
type = "python"
script = "check.py"
args = ["frame"]
timeout_secs = 15

[run]
python = "main.py"
+++
# Project: an aligned receipt

## Concept

This is the chapter's project. There's no new idea in it. The orders arrive as lines of text, typed by different people, with stray spaces and odd capitals. You'll turn them into a receipt whose columns line up, the way a printed till receipt does.

## Example

One step, on different data: one line of a timetable, read from text and laid out in columns.

```python
raw = "  central ,14,0715"
parts = raw.split(",")
station = parts[0].strip().title()
platform = int(parts[1])
print(f"{station:<12}{platform:>4}{parts[2]:>6}")
```

Output:

```
Central       14  0715
```

## Try it

`main.py` starts with `lines`: one order per line, as `name,price in cents,quantity`. Print this receipt from them:

```
Item              Qty     Cost
------------------------------
Pizza Margherita    2    37.00
Garlic Bread        1     6.50
Lemonade            4    17.00
Tiramisu            1    12.00
------------------------------
Total                    72.50
```

1. **Names:** spaces at the ends removed, a capital at the start of each word, and cut to their first 16 characters if they're longer.
2. **Columns:** the name left-aligned in 16, the quantity right-aligned in 5, the cost (price times quantity) in dollars right-aligned in 9 with two decimal places. Every line is 30 characters.
3. **Frame:** the header line, a rule of 30 dashes, the items, another rule, then `Total` left-aligned in 21 and the total in dollars right-aligned in 9, with two decimal places.

The check also tries other orders. Goals tick off one at a time. Press **Reset** to go back to the starting file.

## Hint

Build one item line at a time and press **Run** after each change. The header is an f-string too: `f"{'Item':<16}..."`, with the words in single quotes inside the double-quoted f-string.

## Check

Four named goals, each checked by running `main.py` with other lists in place of `lines` (the starting four; a 30-character name and a free item in capitals; one line with a tab and a newline in it; and five orders that come to more than $1,000):

- **names tidied and cut to fit:** each item line starts with the stripped, title-cased name, cut to 16 characters, padded to 16.
- **costs in dollars, two decimal places:** each item line ends with its cost in dollars, two decimal places.
- **columns lined up, 30 characters wide:** each item line is exact, and every line is 30 characters (spaces at the ends of lines are ignored).
- **header, rules and total:** the header, both rules, and the total line are exact, and the items come between the rules.

No message shows a right value.

It draws on: Methods; Looping over a list; Adding up in a loop; Slicing text in Python; Cutting text up and joining it: split and join; Tidying text: strip and replace; What a width is; and Widths and decimals in f-strings: format specs.
