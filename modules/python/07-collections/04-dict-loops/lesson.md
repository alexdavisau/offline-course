+++
key = "dict-loops"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Looping over a dictionary

## Concept

A `for` loop over a dict gives you its **keys**, in the order they were added:

```python
for city in temps:
    print(city, temps[city])
```

To get each key and its value together, loop over `.items()`. It gives one `(key, value)` tuple per pair, and you unpack it straight into two names on the `for` line:

```python
for city, temp in temps.items():
    print(city, temp)
```

Both loops visit every pair once. An empty dict, `{}`, runs the loop body no times at all.

## Example

```python
temps = {"Darwin": 33, "Hobart": 14}
hottest = 0
for city, temp in temps.items():
    print(f"{city} is {temp} degrees")
    if temp > hottest:
        hottest = temp
print(f"Hottest: {hottest}")
```

Output:

```
Darwin is 33 degrees
Hobart is 14 degrees
Hottest: 33
```

Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

`main.py` starts with `scores`, a dict of each team's points. Loop over it and print one line per team, in the dict's order, as `Owls: 4`. After the loop, print the total of all the points as `Total: 10`.

For the starting dict, **Run** should print:

```
Owls: 4
Bats: 6
Foxes: 0
Total: 10
```

Press **Run**, then **Check**. The check also tries other dicts, including an empty one. Press **Reset** to go back to the starting file.

## Hint

Start a running total at 0 before the loop, add each team's points inside it, and print the total once, after the loop (not indented).

## Check

The check runs `main.py` with other dicts in place of `scores` (three teams, one team, an empty dict, and four teams) and the output must be one `Team: points` line per team, in order, then the `Total:` line. A `for` loop is required. Typed-in lines fail on the other dicts.
