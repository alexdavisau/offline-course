+++
key = "try-except"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Catching an error: try and except

## Concept

When you know a line might fail, and you know what to do if it does, put it in a `try` block, and the plan B in an `except` block:

```python
try:
    count = int(text)
except ValueError:
    count = 0
```

Python runs the `try` block. If a `ValueError` is raised in it, Python jumps straight to the `except` block instead of stopping, then carries on after both. If nothing goes wrong, the `except` block is skipped.

Name the kind of error you expect, as above. A bare `except:` catches every error, including your own typing mistakes, and hides them.

## Example

```python
def ratio(a, b):
    try:
        return a / b
    except ZeroDivisionError:
        return None

print(ratio(6, 3))
print(ratio(6, 0))
```

Output:

```
2.0
None
```

Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

Define `to_cents(text)` above the prints. It takes text someone typed, and:

- if `int()` can turn it into a whole number, returns that number;
- if `int()` raises a `ValueError` (the text isn't a whole number), returns `None`.

Use `try` and `except ValueError`. For the starter, **Run** should print `550`, `None` and `None`.

Press **Run**, then **Check**. Press **Reset** to go back to the starting file.

## Hint

`int()` copes with spaces round the digits by itself, so `" 42 "` gives 42. Only the `int(...)` call needs to be inside the `try`.

## Check

`to_cents` must take one parameter. The check calls it with `"550"`, `" 42 "`, `"0"`, `"-15"`, `"abc"`, `""` and `"5.50"`: the first four must give back their whole numbers, and the last three `None`. The file must use `try` with an `except` that names `ValueError`. No message shows a right value.
