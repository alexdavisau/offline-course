+++
key = "loop-by-position"
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# Looping by position

## Concept

Sometimes two lists line up: the first city goes with the first postcode, the second with the second, and so on. To use both, loop over the **positions** instead of the items.

`range(len(cities))` gives every position in `cities`: 0, 1, 2 and so on, stopping before the length. Inside the loop, `cities[i]` and `postcodes[i]` are a matching pair, because they share the same position `i`.

## Example

```python
fruit = ["fig", "kiwi"]
cost = [3, 5]
for i in range(len(fruit)):
    print(f"{fruit[i]} costs {cost[i]}")
```

Output:

```
fig costs 3
kiwi costs 5
```

Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

`main.py` sets two lists that line up: `drinks` and `prices` (in dollars). Print one line per drink, with its price, like this:

```
tea: $4
coffee: $5
juice: $6
```

Use the lists, so that a drink and price added to the end of both lists also prints. Press **Run**, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If every line shows the same price, the body uses a fixed position such as `prices[0]`. Use the loop's position instead.

## Check

The check runs `main.py` with `drinks` and `prices` swapped together for lists of 1, 2, 3 and 4 pairs. Each time it must print one `<drink>: $<price>` line per pair, in order, and nothing else.
