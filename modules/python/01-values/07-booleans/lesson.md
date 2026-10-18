+++
key = "booleans"
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# True and False in Python

## Concept

Python's type for true-or-false values is `bool` (short for *Boolean*, after the mathematician George Boole).

There are only two `bool` values: `True` and `False`. They start with a capital letter and have no quotes. `"True"` with quotes is text, and `true` in lower case is an error.

## Example

```python
is_open = True
print(is_open)
print(type(is_open))
```

Output:

```
True
<class 'bool'>
```

Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

In `main.py`, set `is_student` to true and `has_car` to false, using Python's `bool` values.

Press **Run**. It should print `True` and then `False`. Then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If **Run** says *name 'true' is not defined*, use a capital letter: `True`.

## Check

`is_student` must be the bool `True` and `has_car` must be the bool `False`.
