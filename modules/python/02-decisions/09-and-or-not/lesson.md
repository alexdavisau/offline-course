+++
key = "and-or-not"
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# and, or and not in Python

## Concept

Python spells the three joining words just as they are, in lower case: `and`, `or` and `not`. They work on `bool` values and give a `bool`.

```python
age >= 8 and height >= 120
age < 5 or age > 75
not is_raining
```

Python works out the comparisons first, then joins them, so you don't need brackets around each comparison. Each side of `and` and `or` must be a whole condition: write `age < 5 or age > 75`, not `age < 5 or > 75`.

You can use a joined condition anywhere a condition goes: stored in a variable, or after `if`.

## Example

```python
age = 80
is_member = False
free_entry = age < 5 or age > 75
print(free_entry)
print(not is_member)
```

Output:

```
True
True
```

Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

`main.py` sets a rider's `height` (in cm) and `age`. Make three variables:

- `can_ride`: `True` when `height` is at least 120 **and** `age` is at least 8;
- `half_price`: `True` when `age` is under 12 **or** `age` is 65 or more;
- `full_price`: `True` when the rider doesn't get half price. Use `not`.

Press **Run** and try a few heights and ages. Then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If `can_ride` is `True` for a 7-year-old, check the joining word: `or` needs only one part to be true.

## Check

The check runs `main.py` with several heights and ages, including the edges (119 and 120 cm; ages 7, 8, 11, 12, 64 and 65). Each time, `can_ride`, `half_price` and `full_price` must be the right `bool` values, following the rules above.
