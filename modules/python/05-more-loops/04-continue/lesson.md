+++
key = "continue"
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# Skipping a pass: continue

## Concept

`continue` skips the rest of the body for this pass only, and goes straight on to the next pass: the next item in a `for` loop, or the condition again in a `while` loop. The loop itself keeps going. That's the difference from `break`, which ends the loop.

Like `break`, it usually sits inside an `if`: "skip the ones that …". Everything below it in the body is skipped for that pass, so put the steps you still want for skipped items above it.

## Example

```python
orders = [2, 0, 5]
for cups in orders:
    if cups == 0:
        continue
    print(f"Make {cups} cups")
print("All made")
```

Output:

```
Make 2 cups
Make 5 cups
All made
```

The `0` order is skipped, and the loop carries on to the `5`. Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

`main.py` sets a player's `scores`, one per round. A score of `-1` means they missed that round. It also sets `played = 0` and ends by printing it.

Loop over the scores. Skip each `-1` with `continue`. For every other score, print `Score: <score>` and add 1 to `played`. For the starter's list, **Run** must print:

```
Score: 7
Score: 9
Score: 4
Rounds played: 3
```

Press **Run**, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If the output stops at the first `-1`, that's `break`, not `continue`. If `Rounds played` counts the missed rounds too, the line adding 1 is above the `continue`. In a `while` loop, the step that moves the loop on must come before `continue`, or it's skipped too and the loop never ends.

## Check

The check runs `main.py` with `scores` swapped for the starter's list, `[-1]`, `[]`, `[5]` and `[0, -1, 3]` (0 is a real score). Each time it must print a `Score:` line for every score that isn't `-1`, in order, then `Rounds played:` with how many there were. The file must use `continue`.
