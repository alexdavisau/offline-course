+++
key = "docstrings"
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# Saying what a function does: docstrings

## Concept

A **docstring** is a string written as the very first line inside a function's body. It says, in plain words, what the function does:

```python
def tip(bill):
    """The tip on a bill: a tenth."""
    return bill // 10
```

It's usually written with three double quotes, `"""`, so it can run over several lines if it needs to. It's indented like the rest of the body.

A docstring isn't a comment. A `#` comment is thrown away when Python reads the file, but a docstring is kept with the function, so `help()` (from **Reading Python's built-in help**) can show it. That's how the manual pages you read there were made.

## Example

```python
def tip(bill):
    """The tip on a bill: a tenth."""
    return bill // 10

help(tip)
```

Output:

```
Help on function tip in module __main__:

tip(bill)
    The tip on a bill: a tenth.
```

Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

`main.py` has a finished function, `cents_to_text`, that turns cents into dollars and cents for a receipt. Press **Run**: `help(cents_to_text)` shows no description yet.

Give `cents_to_text` a docstring that says what it does, in your own words. Don't change its code. Press **Run** again to see your docstring in the help, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

The docstring goes inside the function, on the line straight after `def …:`, indented like the `return` line. A string above the `def`, or a `#` comment, isn't a docstring.

## Check

`cents_to_text` must have a docstring that isn't empty or only spaces. Any words pass. Its code must still work as it did: the check calls it with 5445, 7 and 100 and expects the starter's results. A `#` comment instead of a docstring, or a string above the `def`, fails with a line saying where a docstring goes.
