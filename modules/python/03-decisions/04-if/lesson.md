+++
key = "if"
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# Making a decision with if

## Concept

Python writes a decision with `if`:

```python
if temperature > 30:
    print("Take a hat")
```

- The first line is `if`, then the condition, then a colon `:`. The condition is usually a comparison.
- The step to run when the condition is true goes on the next line, **indented**: it starts with four spaces.

When the condition is `True`, Python runs the indented line. When it's `False`, Python skips it.

The next lesson looks at indenting more closely. For now, start each line that belongs to the `if` with four spaces.

## Example

```python
temperature = 34
if temperature > 30:
    print("Take a hat")
```

Output:

```
Take a hat
```

Copy it into `main.py` and press **Run** to see it for yourself. Then change `temperature` to `20` and press **Run** again: nothing is printed, because 20 is not more than 30.

## Try it

A movie ticket costs $15. `main.py` sets `money`. Write an `if` that prints exactly this when `money` is 15 or more, and prints nothing otherwise:

```
You can buy a ticket
```

Press **Run** to test it. Change `money` to a smaller number, such as 9, and press **Run** again: nothing should be printed. Then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If Python says *expected ':'*, the `if` line needs a colon at the end. If it says *expected an indented block*, start the `print` line with four spaces.

## Check

The check runs `main.py` with `money` = 9, 14, 15 and 20. With 15 or more it must print `You can buy a ticket` and nothing else; with less, it must print nothing.
