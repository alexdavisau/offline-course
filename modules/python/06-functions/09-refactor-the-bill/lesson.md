+++
key = "refactor-the-bill"
work_area = "editor"
editable = ["main.py"]
project = true
builds_on = ["bill-with-budget", "while-loops", "decisions-in-loops", "what-is-a-function", "def-and-call", "parameters", "return-vs-print", "return-values", "default-arguments", "what-is-scope", "docstrings"]

[check]
type = "criteria"

[[check.items]]
name = "format_line gives each item's line"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" format"]
timeout_secs = 15

[[check.items]]
name = "apply_discount gives the discount"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" discount"]
timeout_secs = 15

[[check.items]]
name = "fewest_friends finds the fewest friends"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" friends"]
timeout_secs = 15

[[check.items]]
name = "the functions return, they don't print"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" no-print"]
timeout_secs = 15

[[check.items]]
name = "the bill uses the functions"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" uses"]
timeout_secs = 15

[[check.items]]
name = "receipt printed exactly, for every bill"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" receipt"]
timeout_secs = 15

[[check.items]]
name = "every function has a docstring"
optional = true
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" docstrings"]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# Project: refactor the bill

## Concept

This is the chapter's project. There's no new idea in it. Your bill works, but its jobs are all mixed together in one long run of code. Now you'll **refactor** it: change how the code is organised without changing what it does.

`main.py` starts as your finished bill-with-a-budget program. You'll move three of its jobs into functions, each with a name that says what it does, and then call them from the bill. The receipt it prints must not change by a single character.

## Example

One step, on different data: a booking program labels each table by its size, and that decision moves into a function.

```python
def label(size):
    if size >= 10:
        return "function room"
    if size >= 6:
        return "long table"
    return "standard"

for size in [2, 7, 12]:
    name = label(size)
    print(f"Party of {size}: {name}")
```

Output:

```
Party of 2: standard
Party of 7: long table
Party of 12: function room
```

The loop now just asks `label` for the words. There's no need to copy this into `main.py`: your bill is already there, and **Reset** would undo your changes to it.

## Try it

Keep the receipt exactly as it is, and move three jobs into functions. Define them above the code that uses them:

1. **`format_line(quantity, name, cost)`** returns an item's receipt line as text, tag included: `2 x Pizza: 3700 cents`, with ` (many)` or ` (bulk)` on the end when the quantity calls for it.
2. **`apply_discount(total)`** returns the discount for a total, in cents, a whole number (0 when there's no discount).
3. **`fewest_friends(to_pay, max_share=2000)`** returns the fewest friends needed (a whole number, at least 1), with the `while` loop moved inside it.

The functions return their results and don't print. Then change the bill to call them: print what `format_line` gives back, and store what the other two give back in `discount` and `friends`.

**Run** must print the same nine lines as before, ending with `Each of 3 friends pays $18` and `Left over: 45 cents`. The check also tries the other bills from **Project: a bill with a budget**. Goals tick off one at a time. Stretch goal: give each function a docstring. Press **Reset** to go back to the starting file.

## Hint

Change one job at a time and press **Run** after each, so you see straight away if the receipt changes. If a line shows `None`, that function prints instead of returning.

## Check

Six named goals, plus a stretch goal, each checked on its own:

- **format_line gives each item's line:** called with quantities 4, 5, 9 and 10 (either side of each tag), it gives back the right line, tag included.
- **apply_discount gives the discount:** 4999, 5000, 6050 and 18800 give 0, 500, 605 and 1880, as whole numbers (`int`).
- **fewest_friends finds the fewest friends:** 1999, 2000, 2001, 4000, 5445, `(4000, 1500)` and 0 give 1, 1, 2, 2, 3, 3 and 1. `max_share` defaults to 2000, and the `while` loop is inside the `def`.
- **the functions return, they don't print:** none of the three prints anything when it's called.
- **the bill uses the functions:** each of the three is called outside its own `def`.
- **receipt printed exactly, for every bill:** `main.py` is run on bill-with-budget's six bills, with `names`, `prices`, `quantities` and `budget` swapped in, and prints each receipt exactly as before, line for line. Spaces at the ends of lines and blank lines at the end are ignored, as in bill-with-budget.
- **every function has a docstring** (stretch): all three have one.

Any correct way of writing the functions passes: f-strings or `+`, a `return` in each branch, extra helper functions, keyword arguments in the calls. No message shows a right value.

It draws on: Project: a bill with a budget; Repeating with while; Decisions inside a loop; What a function is; Defining and calling a function; Giving a function inputs: parameters; Showing a value or giving it back; Giving back a result: return; Default values for parameters; Where a name lives: scope; and Saying what a function does: docstrings.
