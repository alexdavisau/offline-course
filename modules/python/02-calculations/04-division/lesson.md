+++
key = "division"
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# Whole division and remainders in Python

## Concept

Python has an operator for each idea from the last lesson:

- `//` is whole division: `23 // 5` is `4`.
- `%` is the remainder: `23 % 5` is `3`. Here `%` has nothing to do with percentages.

With two whole numbers, both give an `int`, not a `float`.

## Example

```python
biscuits = 23
pack = 5
print(biscuits // pack)
print(biscuits % pack)
```

Output:

```
4
3
```

Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

`main.py` sets `eggs` and `box_size`. Make two variables:

- `boxes`: how many full boxes the eggs fill
- `left_over`: how many eggs are left over

Calculate them from `eggs` and `box_size`; each answer is a whole number (an `int`). Press **Run** to see the results, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If `boxes` prints `7.25`, you used `/`. Whole division is two slashes.

## Check

`boxes` must be the int 7 and `left_over` the int 1, both calculated rather than typed in.
