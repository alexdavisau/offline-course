+++
key = "default-arguments"
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# Default values for parameters

## Concept

A parameter can have a **default**: a value it takes when the caller leaves that argument out. Write it in the `def` line with `=`:

```python
def scale(size, factor=2):
    return size * factor
```

Now `scale(5)` runs with `factor` holding 2, and `scale(5, 10)` hands over 10 instead. The caller only passes the extra value when it's different from the usual one.

Parameters with a default go after the ones without.

A call can also name the parameter it's filling: `scale(5, factor=10)` does the same as `scale(5, 10)`, and reads more clearly when there are several values.

## Example

```python
def scale(size, factor=2):
    return size * factor

print(scale(7))
print(scale(7, 3))
print(scale(7, factor=5))
```

Output:

```
14
21
35
```

Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

`main.py` prints two calls of a function called `share`. Above them, define `share` with two parameters, `to_pay` (in cents) and then `friends`, which is **4** when the caller leaves it out. It returns each friend's share **in whole dollars**: `to_pay // (friends * 100)`.

Press **Run** to see both results, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If **Run** stops with `missing 1 required positional argument`, `friends` has no default yet: give it one in the `def` line. If a share comes out with a decimal point, use `//`, which keeps whole dollars.

## Check

`share` must take two parameters, and the second must have a default. The check calls `share(5445)`, `share(5445, 3)`, `share(4000)` and `share(4000, 2)`, and each must give back the share in whole dollars as a whole number (`int`). A missing default fails before anything runs; a default other than 4 gives the wrong values; `/` instead of `//` gives a decimal (`float`), which fails as "should be a whole number (int)".
