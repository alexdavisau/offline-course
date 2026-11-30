+++
key = "raise"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Raising your own error: raise

## Concept

Your own functions can refuse bad input the same way Python's do. `raise` stops the function and sends an exception to its caller:

```python
raise ValueError("width must be more than 0")
```

Pick the kind that fits: `ValueError` for a value of the right type but the wrong sort is the usual one. The message in brackets is shown at the bottom of the traceback, so write it for the person who'll read it: say what was wrong and what's allowed.

Raising is better than quietly giving back a made-up answer. A caller who gets a wrong number may never notice; one who gets an exception can't miss it, and can catch it with `try` if they have a plan B.

## Example

```python
def tiles(area, per_tile):
    if per_tile <= 0:
        raise ValueError("per_tile must be more than 0")
    return area // per_tile

print(tiles(120, 8))
print(tiles(120, 0))
```

It prints `15`, then stops with `ValueError: per_tile must be more than 0`.

## Try it

Define `split(total, people)` above the prints. It returns each person's share in whole cents, `total // people`. But first, if `people` is less than 1, it must raise a `ValueError` with a message that says what's allowed.

The starter's last lines call `split(1000, 0)` inside a `try`, and `except ValueError as problem:` catches what you raise: `as problem` names the exception, and printing it shows its message. For the starter, **Run** should print `250`, then `Refused:` and your message.

Press **Run**, then **Check**. Press **Reset** to go back to the starting file.

## Hint

Put the `if` and the `raise` before the `return`, so the bad case never reaches the division.

## Check

`split` must take two parameters. The check calls it: `(1000, 4)`, `(999, 1)` and `(0, 3)` must give back 250, 999 and 0, and `(1000, 0)` and `(1000, -2)` must raise a `ValueError` with a message (not an empty one). Giving back 0 or `None`, printing a warning, or letting Python's own `ZeroDivisionError` happen all fail. No message shows a right value.
