+++
key = "sets"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# No repeats: sets

## Concept

A **set** holds values with no repeats and no order. Add a value that's already in it and nothing changes.

- `set(names)` makes a set from a list, dropping the repeats.
- `colours = {"red", "blue"}` writes one out with curly braces, but no colons. An empty set is `set()`, because `{}` is an empty dict.
- `colours.add("green")` adds a value.
- `len(colours)` counts the values, and `"red" in colours` asks whether one is there.

Because a set has no order, Python may print its values in any order. Don't rely on it: if you need them in order, sort them later.

## Example

```python
rolls = [3, 6, 3, 1, 6, 6]
seen = set(rolls)
print(len(seen))
print(4 in seen)
```

Output:

```
3
False
```

Six rolls, but only three different numbers: 1, 3 and 6. Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

`main.py` starts with `visitors`, a list of the names signed in at a library desk today. Some people signed in more than once. Below it, make:

1. `unique`, a set of the different names;
2. `count`, how many different people came (a whole number).

Press **Run**, then **Check**. The check also tries other lists, including an empty one. Press **Reset** to go back to the starting file.

## Hint

`set(visitors)` gives the set in one step, and `len()` counts it.

## Check

The check runs `main.py` with other lists in place of `visitors` (with repeats, without, and empty), and `unique` must be a set of exactly the different names, with `count` as a whole number (`int`). A list of the names, even without repeats, fails with "unique should be a set". No message shows a right value.
