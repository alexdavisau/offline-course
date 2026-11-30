+++
key = "sys-argv"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Command-line arguments: sys.argv

## Concept

A **command-line program** is started by typing its name in a terminal, with extra words after it: `python3 main.py Ana Ben` (`py main.py Ana Ben` on Windows). Those extra words are its **arguments**, and they let one program do different jobs without anyone editing it.

The `sys` module holds them. After `import sys`, `sys.argv` is a list of text:

- `sys.argv[0]` is the program's own file name;
- `sys.argv[1:]` is the arguments, in the order they were typed. It's an empty list when there are none.

They're always text, even `4`: use `int()` for a number.

**Run** in this app starts `main.py` with no arguments, as typing just `python3 main.py` (`py main.py` on Windows) would. **Check** runs it with arguments for you.

## Example

```python
import sys

words = sys.argv[1:]
if len(words) == 0:
    print("Usage: main.py WORD...")
for word in words:
    print(word.upper())
```

`python3 main.py hi there` prints `HI` and `THERE`. With no arguments, as **Run** starts it, it prints the usage line.

## Try it

Write `main.py` so it greets everyone named in its arguments, one line each, in order: `python3 main.py Ana Ben` prints `Hello, Ana!` then `Hello, Ben!`.

With no arguments it prints exactly `Usage: main.py NAME...` instead, and nothing else. That's what **Run** shows.

Press **Run** to see the usage line, then **Check**. Press **Reset** to go back to the starting file.

## Hint

`sys.argv[1:]` is just a list, so the `for` loop and `len()` work on it as on any list.

## Check

The check runs `main.py` with no arguments, then with `Ana`, then with `Ana Ben Cal`, then with `Mary Jane` (two arguments) and `"Mary Jane"` (one argument with a space in it), and the output must be the usage line, or one `Hello, <name>!` line per argument, in order. No message shows a right value.
