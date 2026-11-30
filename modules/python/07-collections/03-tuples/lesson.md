+++
key = "tuples"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Fixed groups: tuples

## Concept

A **tuple** is a small group of values that belong together, written with round brackets: `("Ana", 31)`. You read its items by position, as with a list, but you can't change, add or remove them. That makes it a good fit for one record that shouldn't change, such as a name and a date of birth.

**Unpacking** takes a tuple apart in one line. Put as many names as the tuple has items on the left of `=`:

```python
city, state = ("Hobart", "TAS")
```

Now `city` holds `"Hobart"` and `state` holds `"TAS"`. The number of names must match the number of items, or Python stops with `ValueError: too many values to unpack`.

## Example

```python
book = ("Dune", 1965, 412)
title, year, pages = book
print(f"{title} ({year}) has {pages} pages")
```

Output:

```
Dune (1965) has 412 pages
```

Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

`main.py` starts with `order`, a tuple of an item's name, its price in cents, and the quantity. Below it:

1. Unpack `order` into `name`, `price` and `quantity`, in one line.
2. Make `cost`, the price times the quantity, in cents (a whole number).

The `print` line at the end then shows the order. Press **Run**, then **Check**. The check also tries other orders. Press **Reset** to go back to the starting file.

## Hint

The names on the left go in the same order as the items in the tuple: name first, then price, then quantity.

## Check

The check runs `main.py` with other tuples in place of `order`, and `name`, `price`, `quantity` and `cost` must match each one (`cost` as a whole number, `int`). The three names must come from one unpacking line (`name, price, quantity = order`); reading each item by position gives the right values but fails with a nudge to unpack. No message shows a right value.
