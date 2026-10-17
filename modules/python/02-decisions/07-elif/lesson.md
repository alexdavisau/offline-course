+++
key = "elif"
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# More paths: elif

## Concept

`elif` (short for "else if") adds more paths to a decision. Each `elif` has its own condition and its own block, and lines up with the `if`.

```python
if first_condition:
    ...
elif second_condition:
    ...
else:
    ...
```

Python asks the conditions in order, from the top. It runs the block of the **first** condition that's `True` and skips all the others, even if their conditions are `True` too. So the order of the conditions matters. The `else` block runs only if none of them was `True`. You can have as many `elif`s as you need, and the `else` is optional.

Because the first `True` wins, put the strictest condition first.

## Example

```python
speed = 75
if speed > 100:
    print("Far too fast")
elif speed > 60:
    print("Too fast")
else:
    print("Fine")
```

Output:

```
Too fast
```

75 is not more than 100, so Python moves on; 75 is more than 60, so it prints `Too fast` and skips the `else`.

If the two conditions were swapped, a speed of 120 would print `Too fast`, because `speed > 60` would be asked first and would already be `True`.

Copy it into `main.py` and press **Run**. Then try `speed` = 120 and 40.

## Try it

`main.py` sets a `score`. Print exactly one medal:

- `Gold` when `score` is 80 or more;
- `Silver` when `score` is 50 or more (but less than 80);
- `Bronze` otherwise.

Press **Run** and try several scores, including 80 and 50 exactly. Then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If a score of 85 prints `Silver`, the order is wrong: Python stops at the first condition that's `True`, and 85 is also 50 or more.

## Check

The check runs `main.py` with `score` = 0, 49, 50, 79, 80 and 95, and each time it must print only the right medal: `Gold` for 80 or more, `Silver` for 50 to 79, and `Bronze` below 50.
