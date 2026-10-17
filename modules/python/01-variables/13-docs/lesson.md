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
# Reading Python's built-in help

## Concept

Python carries its own manual, so you never need the internet to look something up. `help(...)` prints the manual page for whatever you put in the brackets.

Text values come with their own tools, called **methods**. You use one with a dot after the value: `"hello".title()` uses the `title` method on `"hello"`. To read about a method, ask for help on `str.` followed by its name. Leave off the round brackets after the method name.

## Example

```python
help(str.title)
```

Press **Run** and the manual page appears in the output:

```
Help on method descriptor title:

title(self, /) unbound builtins.str method
    Return a version of the string where each word is titlecased.
...
```

The line under the heading says what the method does.

## Try it

`main.py` already asks for help on `str.upper`. Press **Run** and read what `upper` does.

Then add a variable called `answer`, holding the text you'd get from `"abc".upper()`. Press **Check** when you're done. Press Reset to go back to the starting file.

## Hint

The answer is text, so it needs quotes.

## Check

`answer` must equal what `"abc".upper()` returns.
