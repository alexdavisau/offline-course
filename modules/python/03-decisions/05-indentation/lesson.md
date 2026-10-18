+++
key = "indentation"
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# Blocks and indentation

## Concept

The indented lines under an `if` are its **block**: the steps that run only when the condition is true. A block can be as many lines as you like.

Python knows which lines are in the block from their **indentation**, the spaces at the start of each line. Many languages use brackets for this; Python uses only the spaces.

- Every line in a block starts with the same number of spaces. Four is the standard.
- The block ends at the first line that isn't indented. That line is outside the `if`, so it always runs, whether the condition was true or false.

Getting the spaces wrong gives an error before anything runs:

- *unexpected indent*: a line is indented more than it should be, for example with no `if` above it.
- *expected an indented block*: an `if` has nothing indented under it.
- *unindent does not match any outer indentation level*: a line steps back out, but not to the same place as the lines it lines up with.

## Example

```python
cups = 5
if cups > 4:
    print("That's a big order")
    print("Here's a free biscuit")
print("Thanks for visiting")
```

Output:

```
That's a big order
Here's a free biscuit
Thanks for visiting
```

The two indented lines are the block. With `cups = 2`, the block is skipped and only `Thanks for visiting` is printed, because that line isn't indented.

Copy it into `main.py` and press **Run** to see it for yourself. Then try `cups = 2`.

## Try it

`main.py` is a cinema's ticket check, but one line is in the wrong place. Change only the indentation so that:

- `You can watch this film.` and `Show your ID at the door.` print only when `age` is 18 or more;
- `Enjoy the show!` always prints.

Press **Run**, then change `age` to 15 and press **Run** again to test both cases. Then press **Check**. Press **Reset** to go back to the starting file.

## Hint

A line belongs to the `if` when it starts with the same four spaces as the line just under the `if`.

## Check

The check runs `main.py` with `age` = 15, 18 and 20. With 18 or more it must print the three lines in order; with 15 it must print only `Enjoy the show!`.
