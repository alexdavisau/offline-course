+++
key = "def-and-call"
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# Defining and calling a function

## Concept

You define a function with `def`:

```python
def greet():
    print("Hello!")
```

- The first line is `def`, the function's name, round brackets `()` and a colon `:`.
- The steps, called the **body**, are indented under it, like the body of an `if` or a loop.

Defining a function doesn't run its body. Python only remembers the steps under that name. To run them, call the function: its name followed by `()`, as in `greet()`. Each call runs the whole body again.

Python reads the file from the top down, so the `def` must come before the first call. A call written above it stops with an error: `NameError: name 'greet' is not defined`.

## Example

```python
def greet():
    print("Hello!")

greet()
greet()
print("Done")
```

Output:

```
Hello!
Hello!
Done
```

Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

In `main.py`, define a function called `print_header`. It takes no input, and its body prints this one line:

```
=== Receipt ===
```

Then call it twice, below the `def`. **Run** must print:

```
=== Receipt ===
=== Receipt ===
```

Press **Run**, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If **Run** prints nothing, the function is defined but never called. A call needs the round brackets: `print_header` on its own names the function without running it.

## Check

`print_header` must be defined with `def` and take no parameters. Called on its own, it must print exactly `=== Receipt ===`. The file must call it, and running `main.py` must print that line exactly twice and nothing else. A `def` with no call (or a call without `()`) fails with "you defined print_header; now call it with print_header()". A call above the `def` fails with Python's `NameError` line.
