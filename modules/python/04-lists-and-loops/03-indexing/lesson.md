+++
key = "indexing"
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# Getting one item

## Concept

To get one item from a list, write the list's name and then the item's position in square brackets: `fruit[0]` is the first item of `fruit`, and `fruit[1]` is the second.

The result is the item itself, so you can print it or store it in a variable, like any other value.

A position past the end of the list is an error: Python stops with *IndexError: list index out of range*.

## Example

```python
fruit = ["fig", "kiwi", "lime"]
print(fruit[0])
print(fruit[2])
```

Output:

```
fig
lime
```

`fruit[3]` would be an `IndexError`: the three items are at positions 0, 1 and 2. Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

`main.py` sets `stops`, the stops on a train line, in order. Below it, make two variables:

- `first`: the first stop;
- `third`: the third stop.

Get them from the list: don't type the names in. Press **Run** to see them, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

The third stop is not at position 3. Count from 0: 0 is the first, 1 is the second.

## Check

The check runs `main.py` with `stops` swapped for three lists: `['A', 'B', 'C', 'D']`, `['W', 'X', 'Y', 'Z', 'V']` and the starter's list. Each time, `first` must be the list's first item and `third` its third. Typed-in names pass the starter's list but fail the others.
