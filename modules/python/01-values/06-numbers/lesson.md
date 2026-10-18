+++
key = "numbers"
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# Numbers and text in Python

## Concept

Python has a short name for each type you met in the last lesson:

- `str` is text (short for *string*, as in a string of letters).
- `int` is a whole number (short for *integer*).
- `float` is a decimal number. A number with a dot in it, like `1.5` or `3.0`, is a float.

Numbers are written without quotes. `17` is an `int`, but `"17"` is a `str`.

`type(...)` tells you the type of a value. Put it inside `print(...)` to see the answer.

## Example

```python
score = 42
price = 3.5
label = "42"
print(type(score))
print(type(price))
print(type(label))
```

Output:

```
<class 'int'>
<class 'float'>
<class 'str'>
```

Press **Run** on your own code to see the types of your variables.

## Try it

In `main.py`, set `age` to the whole number `17` and `height` to the decimal `1.65`. The two `print` lines at the bottom are already there.

When **Run** prints `<class 'int'>` and then `<class 'float'>`, press **Check**. Press **Reset** to go back to the starting file.

## Hint

If **Run** says `<class 'str'>`, there are quotes around the number. If it says *age is not defined*, the variable is missing or spelt differently.

## Check

`age` must be the int `17` and `height` must be the float `1.65`.
