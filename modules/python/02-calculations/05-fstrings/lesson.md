+++
key = "fstrings"
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# Putting variables into text

## Concept

An **f-string** is text with variables slotted into it. Put an `f` just before the opening quote. Then, inside the text, write a variable name in curly braces `{ }`. Python swaps each `{name}` for that variable's value.

The value can be any type. A number is turned into text for you.

## Example

```python
food = "pizza"
slices = 3
message = f"{slices} slices of {food}"
print(message)
```

Output:

```
3 slices of pizza
```

Without the `f`, Python prints the braces as they are: `{slices} slices of {food}`.

Copy it into `main.py` and press **Run** to see both versions for yourself.

## Try it

`main.py` sets `name` and `age`. Make a variable called `summary` with an f-string that uses both of them, so that **Run** prints exactly:

```
Sam is 17 years old.
```

Then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If **Run** shows the braces, the `f` is missing or sits inside the quotes. It goes just before the opening quote.

## Check

`summary` must equal `Sam is 17 years old.`, built by an f-string with a `{}` slot for `name` and another for `age`.
