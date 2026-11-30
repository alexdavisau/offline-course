+++
key = "comprehensions"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Building a list in one line: comprehensions

## Concept

A common loop makes a new list from an old one: start empty, loop, `append` something to the new list each pass. A **list comprehension** writes that loop inside square brackets, in one line:

```python
squares = [n * n for n in numbers]
```

Read it as "`n * n`, for each `n` in `numbers`". The part before `for` is what goes into the new list.

Add `if` at the end to keep only some items:

```python
evens = [n for n in numbers if n % 2 == 0]
```

The original list is left alone, and the new list keeps the original order.

## Example

```python
heights = [152, 181, 167, 190]
tall = [h for h in heights if h >= 180]
metres = [h / 100 for h in heights]
print(tall)
print(metres)
```

Output:

```
[181, 190]
[1.52, 1.81, 1.67, 1.9]
```

Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

`main.py` starts with `prices`, a list of prices in cents. Below it, use a list comprehension for each of these:

1. `dear`: only the prices of 500 cents or more, in their original order;
2. `with_gst`: every price with 10% added, as whole cents (`price + price // 10`).

Press **Run**, then **Check**. The check also tries other lists. Press **Reset** to go back to the starting file.

## Hint

The `if` goes at the end, after the list's name: `[p for p in prices if ...]`.

## Check

The check runs `main.py` with other lists in place of `prices` (including an empty one and one with exactly 500), and `dear` and `with_gst` must match, as lists of whole numbers. The file must use a list comprehension; a `for` loop with `append` gives the right lists but fails with a nudge to write a comprehension.
