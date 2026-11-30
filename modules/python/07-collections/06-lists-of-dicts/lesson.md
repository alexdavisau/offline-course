+++
key = "lists-of-dicts"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# A table in Python: a list of dicts

## Concept

A list of dicts is how Python holds a small table. The list is the rows, in order. Each row is a dict, and every row uses the same keys, which play the part of the column names.

```python
trips = [
    {"place": "Broome", "nights": 4},
    {"place": "Mudgee", "nights": 2},
]
```

`trips[0]` is the first row, a whole dict, and `trips[0]["place"]` is one value in it: `"Broome"`. A `for` loop over the list gives you one row at a time, and inside the loop you read the row's values by key.

## Example

```python
trips = [
    {"place": "Broome", "nights": 4},
    {"place": "Mudgee", "nights": 2},
]
nights = 0
for trip in trips:
    print(f"{trip['place']}: {trip['nights']} nights")
    nights = nights + trip["nights"]
print(f"Away for {nights} nights")
```

Output:

```
Broome: 4 nights
Mudgee: 2 nights
Away for 6 nights
```

Inside an f-string in double quotes, write the key in single quotes, as above. Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

`main.py` starts with `orders`, a list of dicts. Each has a `name`, an `item` and its price in `cents`. Print one line per order, as `Latte for Mia`. Then, after the loop, print how many orders cost 500 cents or more, as `Dear orders: 2`.

For the starting list, **Run** should print:

```
Latte for Mia
Scone for Sam
Chai for Ava
Dear orders: 2
```

Press **Run**, then **Check**. The check also tries other lists. Press **Reset** to go back to the starting file.

## Hint

If you see `TypeError: list indices must be integers`, you've used a key on the whole list. Use it on one row, inside the loop.

## Check

The check runs `main.py` with other lists in place of `orders` (including one with an order of exactly 500 cents, and an empty one) and the output must be one `item for name` line per order, in order, then the `Dear orders:` line. A `for` loop is required.
