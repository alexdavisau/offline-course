+++
key = "variables"
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# Variables in Python

## Concept

Python makes a variable the way you saw in the last lesson: the name, then `=`, then the value.

```python
food = "pizza"
```

A variable name has no quotes. Use letters, numbers and `_`, and start with a letter. Python cares about capitals, so `food` and `Food` are two different names.

To use the value, write the name. `print(food)` prints what is stored in `food`. But `print("food")` prints the word *food*, because quotes always mean "this exact text".

## Example

```python
food = "pizza"
print(food)
print("food")
```

Output:

```
pizza
food
```

Copy it into `main.py` and press **Run** to see for yourself.

## Try it

In `main.py`, make a variable called `name` that holds the text `Sam`. Then print it, using the variable.

Press **Run** to check the output, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If it says *name is not defined*, look at the spelling and capitals. If it prints `name` rather than `Sam`, take the quotes off the name inside `print(...)`.

## Check

`name` must hold the text `Sam`, and the program must print `Sam` by passing `name` to `print`.
