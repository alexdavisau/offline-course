+++
revision = 2
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# Printing text

## Concept

**Python** is a language for writing programs. A Python program is a text file. Yours is called `main.py`, and it's open in the editor on the right. Each line is one instruction, and Python runs them from the top down.

`print(...)` is the instruction that shows something on the screen. Whatever you put between the brackets is printed.

To print words, put them inside **quotes**: `"like this"`. The quotes tell Python "this is text, show it exactly as written". The quotes themselves are not printed.

A line that starts with `#` is a **comment**: a note for people. Python ignores it.

## Example

This program has two instructions:

```python
print("Good morning")
print("Have a nice day")
```

When it runs, you see:

```
Good morning
Have a nice day
```

Try it yourself: type those two lines into `main.py` and press **Run**. The output appears under the editor.

## Try it

Change `main.py` so that it prints exactly this, and nothing else:

```
Hello, world
```

Press **Run** to see what your program prints. When it looks right, press **Check**. Press Reset to go back to the starting file.

## Hint

Capital letters and punctuation count. Check the comma, and that both quotes are there.

## Check

Running `main.py` must print `Hello, world` and nothing else.
