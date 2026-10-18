+++
key = "decisions-in-loops"
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# Decisions inside a loop

## Concept

A loop body can hold any steps, including an `if`. The `if` line is indented under the `for`, and its own block is indented one level further, so it starts with eight spaces.

The decision is made fresh on every pass, for that pass's item. So one loop can treat some items one way and the rest another way.

## Example

```python
ages = [9, 21, 16, 40]
adults = 0
for age in ages:
    if age >= 18:
        adults = adults + 1
print(adults)
```

Output:

```
2
```

The `if` asks its question four times, once per age, and counts only the two that are 18 or more. Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

`main.py` sets `temps`, a week of top temperatures, and `hot_days = 0`, and ends with `print(hot_days)`. In between, use a `for` loop and an `if` to count the **hot days**: the days at 30 or above. For the starter's list, **Run** must print:

```
3
```

Press **Run**, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If a day of exactly 30 isn't counted, the comparison needs "at least": `>=`, not `>`.

## Check

The check runs `main.py` with `temps` swapped for `[]`, `[30]`, `[29]`, `[30, 31, 12]` and the starter's list. Each time it must print one line: the number of temperatures that are 30 or more. The file must use a `for` loop.
