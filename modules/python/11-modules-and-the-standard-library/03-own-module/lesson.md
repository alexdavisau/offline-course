+++
key = "own-module"
work_area = "editor"
editable = ["main.py", "money.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Your own module

## Concept

Any `.py` file is a module. Put functions you use in several programs in a file of their own, and each program can import them, by the file's name without `.py`: `money.py` is imported as `money`.

Python looks for the file in the folder of the program being run, before the standard library. So `from money import dollars` in `main.py` finds `money.py` beside it.

Two things follow from that:

- Never name your own file after a standard module, such as `csv.py`: your file would be found first, and the real one hidden.
- A module should only define things. Code at its top level runs when it's imported (the reason for `if __name__ == "__main__":`).

## Example

A file `units.py`:

```python
def km(metres):
    return metres / 1000
```

and in `main.py`, beside it:

```python
from units import km

print(km(4200))
```

**Run** prints `4.2`.

## Try it

Your lesson folder has a module, `money.py`, that someone wrote earlier:

```python
"""Helpers for showing money."""


def dollars(cents):
    """Cents as dollars, with a dollar sign and two decimal places: 1850 gives $18.50."""
    return f"${cents / 100:.2f}"
```

`main.py` starts with `prices`, a list of prices in cents. Import `dollars` from `money`, then print each price as dollars, one per line, then the total as `Total: $43.70`. Use `dollars` for all of them; don't write your own copy of it in `main.py`.

For the starter, **Run** should print:

```
$18.50
$4.20
$21.00
Total: $43.70
```

Press **Run**, then **Check**. The check also tries other lists. Press **Reset** to go back to the starting files.

## Hint

Put `from money import dollars` at the top of `main.py`. If you see `ModuleNotFoundError: No module named 'money'`, check the spelling: no `.py` in the import.

## Check

The check runs `main.py` with other lists in place of `prices` (one price, a price of 0, and five prices), and the output must be one dollar line per price, then the total line. `main.py` must import from `money` and must not define its own `dollars`.
