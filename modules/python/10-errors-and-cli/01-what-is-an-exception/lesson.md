+++
key = "what-is-an-exception"
work_area = "answer"

[check]
type = "answer"
expected = "1"
match = "number"
hint = "when a line fails, the program stops right there. The lines after it never run."
+++
# What an exception is

## Concept

Some lines can't be carried out: turning the text `"ten"` into a whole number, dividing by zero, opening a file that isn't there, looking up a key a dict doesn't have. When that happens, Python raises an **exception**: a signal that says what went wrong.

Unless the program has said what to do about it (the next lessons show how), an exception **stops the program on that line**. The lines after it never run. Python then prints a report of where it stopped, called a **traceback**.

Every exception has a kind, named in the report: `ValueError` for a value of the right type but the wrong sort (`int("ten")`), `ZeroDivisionError`, `FileNotFoundError`, `KeyError`, and so on. The kind is the first clue to what went wrong.

## Example

```python
print("Loading")
rooms = {"blue": 4}
print(rooms["green"])
print("Done")
```

It prints `Loading`, then stops at the third line with `KeyError: 'green'`. `Done` is never printed.

## Try it

Predict the result.

```python
print("Start")
price = int("ten")
print(price)
print("End")
```

How many lines does it print before it stops? Count only what the program prints, not Python's error report. Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 1: `Start` is printed, then `int("ten")` raises a `ValueError` and the program stops, so neither `print(price)` nor `End` runs. `3` is the slip of thinking the program carries on past the error. Number words (`one`) pass.
