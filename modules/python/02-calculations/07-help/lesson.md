+++
key = "help"
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# Reading Python's built-in help

## Concept

Python carries its own manual, so you never need the internet to look something up. `help(...)` prints the manual page for whatever you put in the brackets.

To read about a method of text, write `str.` and the method's name, with no round brackets after it: `help(str.title)`. `str` is Python's name for the text type, so `str.title` means "the `title` method of text".

## Example

```python
help(str.title)
```

Press **Run** and the manual page appears in the output. It looks something like this:

```
Help on method_descriptor:

title(self, /)
    Return a version of the string where each word is titlecased.
...
```

The heading and layout differ a little between Python versions. The sentence under the method's name is the part that says what it does.

## Try it

`main.py` already asks for help on `str.zfill`. Press **Run** and read what `zfill` does. The number in its brackets is the width.

Then add a variable called `answer`, holding the text you'd get from `"42".zfill(5)`. Press **Check** when you're done. Press **Reset** to go back to the starting file.

## Hint

Count the characters: the result is exactly as wide as the number in the brackets.

## Check

`answer` must equal what `"42".zfill(5)` returns, `"00042"`.
