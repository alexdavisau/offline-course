+++
key = "methods"
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# Methods

## Concept

Values come with their own tools, called **methods**. A text value has methods for changing its capitals, trimming spaces, and more.

To use a method, write the value, a dot, the method's name, and round brackets: `"hello".title()`. The brackets mean "do it now". Without them, Python only names the method and doesn't run it.

A method gives back a new value and leaves the original alone. You can print the new value straight away, or store it in a variable.

## Example

```python
word = "hello"
print(word.title())
print("GOOD NIGHT".lower())
```

Output:

```
Hello
good night
```

Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

Print the text `hi` in capitals by using the `upper` method on `"hi"`. **Run** should print:

```
HI
```

Then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If **Run** prints something like `<built-in method upper of str object at 0x…>`, the round brackets after `upper` are missing.

## Check

Running `main.py` must print `HI`, and the code must call the `upper` method.
