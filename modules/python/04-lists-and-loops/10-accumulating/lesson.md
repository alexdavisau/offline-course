+++
key = "accumulating"
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# Adding up in a loop

## Concept

To add up a list in Python, write the running total in three parts:

1. **Before** the loop, set the starting value: `result = 0`.
2. **In** the loop body, add the current item: `result = result + number`.
3. **After** the loop, unindented, use the result: it now holds the sum.

This works for a list of any length. For an empty list the body never runs, so `result` stays 0.

## Example

```python
coins = [20, 50, 10]
pile = 0
for coin in coins:
    pile = pile + coin
print(pile)
```

Output:

```
80
```

Copy it into `main.py` and press **Run**. Then indent `print(pile)` and press **Run** again, to see it print on every pass.

## Try it

`main.py` sets `prices` and ends with `print(total)`. Above that line, make `total` the sum of `prices`, using a `for` loop. For the starter's list, **Run** must print exactly one line:

```
28
```

Press **Run**, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If **Run** prints only the last price, `total = 0` is inside the loop, so it's set back to 0 on every pass. Move it above the `for` line.

## Check

The check runs `main.py` with `prices` swapped for `[8, 3, 12, 5]`, `[1]`, `[10, 20]`, `[7, 7, 7, 7, 7]` and the empty list `[]`. Each time it must print one line: the sum. The file must add up the prices in a `for` loop and must not call `sum()` anywhere: it would give the same answer, but this lesson is practice at writing the loop.
