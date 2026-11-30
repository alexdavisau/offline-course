+++
key = "counter"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Counting things: collections.Counter

## Concept

Counting how often each value turns up is such a common job that the `collections` module has a type for it. `Counter(values)` counts a list in one step and gives back a kind of dict: each different value is a key, and its count is the value.

- `counts["tea"]` is how many times `"tea"` appeared, and **0** for a value that never did (a plain dict would raise `KeyError`).
- `counts.most_common(3)` gives the three most common, as a list of `(value, count)` tuples, most common first.
- `len(counts)` is how many different values there were.

## Example

```python
from collections import Counter

rolls = [6, 2, 6, 3, 6, 2]
counts = Counter(rolls)
print(counts[6], counts[5])
print(counts.most_common(2))
```

Output:

```
3 0
[(6, 3), (2, 2)]
```

Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

`main.py` starts with `orders`, a list of the drinks ordered this morning. Using `Counter`, make:

1. `counts`: the Counter of `orders`;
2. `top_two`: a list of the **names** of the two most ordered drinks, most ordered first (just the names, not the counts);
3. `chai`: how many Chai orders there were (a whole number, 0 if there were none).

Press **Run**, then **Check**. The check also tries other lists. Press **Reset** to go back to the starting file.

## Hint

`most_common(2)` gives tuples such as `("Latte", 4)`: take the first item of each.

## Check

The check runs `main.py` with other lists in place of `orders` (one with no Chai, and one where Chai is the most ordered), and `counts` must be a Counter of them, `top_two` the two names in order, and `chai` the whole number. No two drinks tie for the top two places. No message shows a right value.
