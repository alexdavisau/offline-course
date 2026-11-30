+++
key = "number-ranges"
work_area = "editor"
editable = ["main.py", "members.csv"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Smallest, largest, and values that don't fit

## Concept

For a column that should hold numbers, look at its **range**: the smallest and largest values. A range of ages from 0 to 212, or a price of -40, points straight at a mistake.

The catch is that every value is text. `min()` of text compares it as text, so `"1200"` comes before `"40"`: convert each value with `int()` first. And some values won't convert: `n/a`, `7.5`, `twelve`. Those are worth counting too, because each one is a value a program reading the column will trip over.

`int()` raises `ValueError` for text that isn't a whole number, so `try` and `except ValueError` sort values into the two piles. `int()` ignores spaces around the digits, so `" 7 "` converts.

## Example

```python
good, bad = [], 0
for text in ["40", "1200", "n/a", "-3"]:
    try:
        good.append(int(text))
    except ValueError:
        bad = bad + 1
print(min(good), max(good), bad)
```

Output:

```
-3 1200 1
```

## Try it

`main.py` reads `members.csv` into `records`. Write two functions, each leaving out blank values (empty, or only spaces):

1. `whole_range(records, column)`: a tuple of the smallest and largest of the column's whole-number values, as `int`s, or `None` if it has none;
2. `not_whole(records, column)`: how many of the column's values aren't whole numbers, a whole number.

The starter prints both for each column. Press **Run**, then **Check**. The check also tries its own records. Press **Reset** to go back to the starting files.

## Hint

Sort the values into whole numbers and others in one loop, then both functions can use it.

## Check

The check calls both functions with its own records (negative numbers, a decimal, numbers with spaces around them, text such as `n/a`, a column with no numbers, and an empty list). No message shows a right value.
