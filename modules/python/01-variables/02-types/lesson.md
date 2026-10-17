+++
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15
+++
# Variables and types

## Assignment

A variable is a name that points at a value. Every value has a type: `str` (text), `int` (whole number), `float` (decimal) or `bool` (`True` or `False`).

In `main.py`, set:

- `name` to the text `"Sam"`
- `age` to the whole number `17`
- `height` to the decimal `1.65`
- `is_student` to `True`

Save the file, then press Check. Press Reset to start the lesson over.

## Check

Each variable must have the right value and the right type. `17` and `17.0` are different types.
