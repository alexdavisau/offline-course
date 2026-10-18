+++
key = "parameters"
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# Giving a function inputs: parameters

## Concept

A function gets its inputs through **parameters**: names written inside the brackets of the `def` line, separated by commas.

```python
def greet(person, time):
    print(f"Good {time}, {person}")
```

When you call it, you put values in the brackets, the **arguments**. They're handed over in order: the first value goes into the first parameter, the second into the second. So `greet("Ana", "morning")` runs the body with `person` holding `"Ana"` and `time` holding `"morning"`.

Inside the body, a parameter works like any variable. Each call can hand over different values, so one function does the same job for many inputs.

## Example

```python
def greet(person, time):
    print(f"Good {time}, {person}")

greet("Ana", "morning")
greet("Raj", "evening")
```

Output:

```
Good morning, Ana
Good evening, Raj
```

Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

`main.py` already calls a function called `show_price` twice, but the function isn't there yet. Above the calls, define `show_price` with two parameters, `name` and then `cents`. Its body prints one line: the name, a colon and a space, the number of cents, then ` cents`. **Run** must print:

```
Flat white: 500 cents
Mocha: 550 cents
```

Press **Run**, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Use the parameters in the f-string, not the words and numbers from the calls. The check calls `show_price` with an item that isn't in `main.py`.

## Check

`show_price` must be defined with two parameters. The check calls it with `("Tea", 450)` and `("Mocha", 550)` and each time it must print exactly one line, `<name>: <cents> cents`, for the values it was given. Any parameter names pass. A body that types in `Flat white`, or parameters in the other order, fails with a line naming the call that went wrong.
