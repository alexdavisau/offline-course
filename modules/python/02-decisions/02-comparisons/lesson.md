+++
key = "comparisons"
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# Comparisons in Python

## Concept

Python has an operator for each comparison from the last lesson:

| Python | Means |
|---|---|
| `a > b` | `a` is more than `b` |
| `a < b` | `a` is less than `b` |
| `a >= b` | `a` is at least `b` (more than, or the same) |
| `a <= b` | `a` is at most `b` (less than, or the same) |
| `a == b` | `a` is the same as `b` |
| `a != b` | `a` is not the same as `b` |

A comparison gives a `bool`: `True` or `False`. You can print it, or store it in a variable like any other value.

`==` has two equals signs. One `=` stores a value in a variable; two `==` asks whether two values are the same.

`>=`, `<=`, `==` and `!=` are each typed as two keys, such as `>` then `=`, with no space between. Some code fonts draw the pair joined up, like `≥`, but it's still two characters.

## Example

```python
score = 7
print(score > 5)
print(score == 10)
passed = score >= 5
print(passed)
```

Output:

```
True
False
True
```

Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

`main.py` sets `age`. Below it, make two variables with comparisons:

- `can_vote`: `True` when `age` is 18 or more
- `is_child`: `True` when `age` is under 13

Press **Run** to see the results. Change `age` to a few different numbers and press **Run** again, to see both answers change. Then press **Check**. Press **Reset** to go back to the starting file.

## Hint

18-year-olds can vote. If `can_vote` is `False` when `age` is 18, you need "at least", not "more than".

## Check

The check tries `age` = 12, 13, 16, 17, 18 and 19. Each time, `can_vote` must be `True` exactly when `age` is 18 or more, and `is_child` must be `True` exactly when `age` is under 13. Both must be `bool` values.
