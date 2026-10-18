+++
key = "break"
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# Leaving a loop early: break

## Concept

`break` stops a loop straight away, even if a `for` loop still has items left or a `while` loop's condition is still `True`. Python skips the rest of the body and carries on with the first line after the loop.

`break` almost always sits inside an `if`, so the loop stops only when something happens: "stop at the first one that …". A `break` that isn't inside an `if` stops the loop on its very first pass.

## Example

```python
names = ["Ana", "Ben", "Cal", "Dee"]
for name in names:
    if name == "Cal":
        print("Found Cal")
        break
    print(f"Not {name}")
print("Search over")
```

Output:

```
Not Ana
Not Ben
Found Cal
Search over
```

`Dee` is never looked at: the loop stopped at `Cal`. Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

`main.py` sets a list of sensor `readings` and a `limit`. Loop over the readings:

- for a reading of `limit` or less, print `Reading: <reading>`;
- at the **first** reading above `limit`, print `Too high: <reading>` and stop the loop with `break`.

After the loop, print `Done` once. For the starter's values, **Run** must print:

```
Reading: 3
Reading: 8
Too high: 12
Done
```

Press **Run**, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If only the first reading prints, the `break` is outside the `if`: indent it under the `if`, below the `Too high` line.

## Check

The check runs `main.py` with several `readings` and `limit` values: the starter's; none above the limit (`[1, 2, 3]`); the first one above it (`[15, 1]`); a reading exactly at the limit (`[10, 11, 4]`); and a different limit (`[5, 6, 7]` with `limit = 5`). Each time it must print the right lines in order, then `Done`. The file must use `break`.
