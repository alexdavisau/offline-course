+++
key = "split-and-join"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Cutting text up and joining it: split and join

## Concept

`split` cuts text at a separator and gives back a list of the pieces:

```python
"Ana,Ben,Cal".split(",")
```

gives `['Ana', 'Ben', 'Cal']`. With no separator, `.split()` cuts at any run of spaces.

`join` goes the other way. It belongs to the text you want **between** the pieces, and takes the list: `", ".join(names)` gives `Ana, Ben, Cal`. Every item must already be text.

The pieces of a split are always text, even when they look like numbers: `"550"` isn't 550. `int("550")` turns text made of digits into a whole number you can do sums with.

## Example

```python
row = "Hobart,14,9"
parts = row.split(",")
spread = int(parts[1]) - int(parts[2])
print(parts[0], spread)
print(" / ".join(["tea", "milk", "sugar"]))
```

Output:

```
Hobart 5
tea / milk / sugar
```

Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

`main.py` starts with `line`, an order written as `name,price in cents,quantity`, and `extras`, a list of what was added to it. Below them, make:

1. `name`: the item's name, from `line`;
2. `cost`: the price times the quantity, in cents (a whole number);
3. `summary`: the name, then ` with `, then the extras joined by ` and `. For the starter that's `Mocha with oat milk and extra shot`.

Press **Run**, then **Check**. The check also tries other orders. Press **Reset** to go back to the starting file.

## Hint

If you see `TypeError: can't multiply sequence by non-int of type 'str'`, the price and quantity are still text: wrap each in `int()`.

## Check

The check runs `main.py` with other values in place of `line` and `extras` (one extra, three extras, a price of 0), and `name` and `summary` must be the right text, and `cost` the right whole number (`int`). No message shows a right value.
