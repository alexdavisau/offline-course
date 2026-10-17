+++
key = "else"
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# The other path: else

## Concept

`else` gives a decision its second path: a block that runs only when the condition is `False`.

```python
if condition:
    print("the condition was True")
else:
    print("the condition was False")
```

- `else` has no condition of its own, just a colon.
- It lines up with its `if`: same indentation, not indented under it.
- Its block is indented, like the `if` block.

Exactly one of the two blocks runs, never both and never neither.

## Example

```python
temperature = 18
if temperature > 30:
    print("Take a hat")
else:
    print("Take a jumper")
```

Output:

```
Take a jumper
```

Copy it into `main.py` and press **Run**. Then change `temperature` to `34` and press **Run** again.

## Try it

`main.py` sets `points` for a quiz. The pass mark is 50. Make the program print exactly one line:

- `Pass` when `points` is 50 or more;
- `Not yet` otherwise.

Press **Run**, then try a few other values of `points` and press **Run** each time. Then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If both lines print, `print("Not yet")` isn't in an `else` block. Write `else:` lined up with the `if`, and indent the `print` under it.

## Check

The check runs `main.py` with `points` = 0, 49, 50 and 72. With 50 or more it must print only `Pass`; with less, only `Not yet`.
