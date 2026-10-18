+++
key = "arithmetic"
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# Arithmetic in Python

## Concept

Python uses the same four operators, `+ - * /`, with the same order: `*` and `/` before `+` and `-`, brackets first.

You can use variables in a calculation, and store the result in another variable. Python looks up each variable's value, works out the sum, then stores the answer.

In Python, `/` always gives a `float`, even when the division comes out even: `6 / 2` is `3.0`, not `3`.

## Example

```python
width = 4
height = 3
area = width * height
half = area / 2
print(area)
print(half)
```

Output:

```
12
6.0
```

Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

Three prices are set at the top of `main.py`. Below them, make two variables:

- `total`: the three prices added together
- `average`: `total` divided by 3, as a decimal (don't round it)

Let Python do the sums: use the variable names, not numbers you've worked out yourself.

Press **Run** to see the results, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

`average` needs `total` to exist already, so make `total` first. Python runs from the top down.

## Check

`total` must be 29 and `average` must be 29 / 3 (a float). Both must be calculated, not typed in.
