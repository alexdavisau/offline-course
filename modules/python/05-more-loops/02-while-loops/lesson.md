+++
key = "while-loops"
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# Repeating with while

## Concept

Python writes a while loop like an `if`:

```python
while fuel < tank:
    fuel = fuel + pump
```

- The first line is `while`, the condition, and a colon `:`.
- The body is indented under it.
- After the last line of the body, Python goes back up and asks the condition again. The loop ends when it's `False`.

Something in the body must change a value the condition uses, so that the condition becomes `False` in the end.

If you write an infinite loop by mistake, **Run** stops the program after a few seconds, and **Check** says your script ran too long.

## Example

```python
seconds = 3
while seconds > 0:
    print(seconds)
    seconds = seconds - 1
print("Go!")
```

Output:

```
3
2
1
Go!
```

Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

You're saving up for something. `main.py` sets the `goal` and how much you save each week (`weekly`), with `saved = 0` and `weeks = 0`, and ends by printing `weeks`.

Write a `while` loop that runs while `saved` is less than `goal`. On each pass, add `weekly` to `saved` and add 1 to `weeks`. For the starter's values, **Run** must print:

```
Weeks: 4
```

Press **Run**, then try other values of `goal` and `weekly`. Then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If **Run** never finishes, `saved` isn't changing inside the loop: check that the line adding `weekly` is indented under the `while`.

## Check

The check runs `main.py` with these `goal` and `weekly` values: 50 and 15 (4 weeks), 45 and 15 (exactly 3 weeks), 10 and 20 (1 week), 0 and 5 (no weeks at all) and 100 and 7 (15 weeks). Each time it must print `Weeks: <weeks>` and nothing else. The file must use a `while` loop.
