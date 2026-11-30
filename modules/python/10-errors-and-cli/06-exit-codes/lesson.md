+++
key = "exit-codes"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Saying it failed: exit codes and error output

## Concept

Every program ends with an **exit code**, a whole number for whatever started it: `0` means it worked, and anything else means it didn't. Scripts and other programs read it to decide what to do next.

A program also has two outputs. Its results go to **standard output**, what `print` writes to. Its complaints go to **standard error**, so they don't get mixed into results that are saved or passed on. `print(message, file=sys.stderr)` writes there.

`sys.exit()` ends the program on the spot:

- `sys.exit(0)` or `sys.exit()`: success;
- `sys.exit(1)`: failure;
- `sys.exit("message")`: writes the message to standard error and exits with code 1, the usual way to stop with a clear complaint.

An uncaught exception also exits with 1, but shows a traceback, which is meant for programmers, not users.

## Example

```python
import sys

args = sys.argv[1:]
if len(args) != 1:
    sys.exit("usage: main.py MINUTES")
print(f"{int(args[0]) * 60} seconds")
```

`python3 main.py 3` (`py main.py 3` on Windows) prints `180 seconds` and exits with 0. With no arguments, as **Run** starts it, it writes `usage: main.py MINUTES` to standard error and exits with 1.

## Try it

`main.py` sets `to_pay = 5445`, a bill in cents. Make it a command-line program that takes one argument, the number of people:

- with exactly one argument that's a whole number of 1 or more, print `Each of 3 pays 1815 cents` (`to_pay // people`) and exit normally;
- with no argument, or more than one, stop with a usage message on standard error and exit code 1;
- with an argument that isn't a whole number, or is less than 1, stop with a message saying what's allowed, on standard error, and exit code 1. No traceback.

Press **Run** to see the usage message, then **Check**. Press **Reset** to go back to the starting file.

## Hint

Turn the argument into a number inside a `try`, with `except ValueError:` calling `sys.exit("...")`.

## Check

The check runs `main.py` with `3`, `1` and `7` (each must print the one line, exit code 0, nothing on standard error), then with no arguments, `3 4`, `three`, `2.5`, `0` and `-4`: each must exit with code 1, print nothing on standard output, put a message on standard error, and show no traceback.
