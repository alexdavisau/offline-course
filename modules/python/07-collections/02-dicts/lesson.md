+++
key = "dicts"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Dictionaries in Python

## Concept

Write a dict between curly braces, with a colon between each key and its value and a comma between pairs:

```python
ages = {"Ana": 31, "Ben": 27}
```

- `ages["Ana"]` looks up a value by its key: 31. A key that isn't there stops the program with `KeyError`.
- `ages["Cal"] = 40` adds a new pair. Used on a key that's already there, it replaces the value.
- `"Cal" in ages` asks whether a key is there. It gives `True` or `False`, so it can go after `if`.

## Example

```python
ages = {"Ana": 31, "Ben": 27}
ages["Cal"] = 40
ages["Ben"] = ages["Ben"] + 1
print(ages)
print("Dee" in ages)
```

Output:

```
{'Ana': 31, 'Ben': 28, 'Cal': 40}
False
```

Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

`main.py` starts with a dict, `stock`, of how many of each fruit a shop has. Don't change that first line. Below it:

1. Add `plums`, with 12.
2. Add 5 to the number of `pears`, using the value already there (don't type the new number in).
3. Make `has_figs`: `True` if `"figs"` is a key in `stock`, and `False` if it isn't.

Press **Run**, then **Check**. The check also tries other starting dicts. Press **Reset** to go back to the starting file.

## Hint

To add to a value, read it and store it back under the same key: `stock["pears"] = stock["pears"] + 5`.

## Check

The check runs `main.py` with other dicts in place of `stock` (one without `figs`, one with it, and one where `pears` starts at 0), and `stock` must end up with `plums` at 12 and `pears` 5 higher. `has_figs` must be `True` or `False` to match. Typing the new numbers in fails on the other dicts. No message shows a right value.
