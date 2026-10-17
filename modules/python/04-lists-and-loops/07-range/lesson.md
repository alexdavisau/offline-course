+++
key = "range"
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# Counting with range

## Concept

`range` gives a row of whole numbers to loop over, without writing a list.

- `range(5)` gives 0, 1, 2, 3 and 4: five numbers, starting at 0 and stopping **before** 5.
- `range(2, 5)` gives 2, 3 and 4: from the first number, up to but **not including** the second.

The end is never included, so `range(n)` gives exactly `n` numbers. Use it in a `for` loop to repeat something a set number of times, or to count.

## Example

```python
for lap in range(3):
    print(f"Lap {lap}")
```

Output:

```
Lap 0
Lap 1
Lap 2
```

Copy it into `main.py` and press **Run**. Then try `range(1, 4)` and press **Run** again.

## Try it

`main.py` sets `last = 4`. Print the whole numbers from 1 up to and including `last`, one per line:

```
1
2
3
4
```

Use `last` in your loop, so that changing it to 7 prints 1 to 7. Press **Run** and try a few values of `last`. Then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If the last number is missing, remember that the end of a `range` is not included: you need to stop one after `last`.

## Check

The check runs `main.py` with `last` = 1, 4, 7 and 10. Each time it must print the numbers from 1 to `last`, one per line, and nothing else. The file must use a `for` loop.
