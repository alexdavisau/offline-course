+++
key = "sorting"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Sorting, and sorting by a key

## Concept

`sorted(values)` gives back a new list in order, smallest first (or A to Z for text), and leaves the original alone. Add `reverse=True` for largest first.

Rows such as dicts can't be compared with each other, so tell `sorted` what to compare: `key=` takes a **function**. `sorted` calls it once per item and sorts by what it gives back. Pass the function's name with no brackets, because `sorted` does the calling:

```python
def by_nights(trip):
    return trip["nights"]

longest_first = sorted(trips, key=by_nights, reverse=True)
```

Items that give back the same value keep their original order.

## Example

```python
words = ["kiwi", "fig", "banana"]
print(sorted(words))
print(sorted(words, key=len))
```

Output:

```
['banana', 'fig', 'kiwi']
['fig', 'kiwi', 'banana']
```

`len` is a function too, so `key=len` sorts by length. Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

`main.py` starts with `orders`, a list of dicts, each with a `name`, an `item` and its price in `cents`. Below it:

1. Define a function, `by_cents`, that takes one order and returns its `cents`.
2. Make `cheapest_first`, the orders sorted by price, cheapest first, using `sorted` with `key=by_cents`.
3. Make `dearest_first`, the same orders, dearest first.

Leave `orders` itself as it is. Press **Run**, then **Check**. The check also tries other lists. Press **Reset** to go back to the starting file.

## Hint

If you see `TypeError: '<' not supported between instances of 'dict' and 'dict'`, the `key=` is missing: `sorted` is trying to compare whole dicts.

## Check

`by_cents` must take one order and return its `cents`. The check runs `main.py` with other lists in place of `orders`, and `cheapest_first` and `dearest_first` must be those orders in price order, each way, with `orders` unchanged. The file must call `sorted` with `key=` (making `dearest_first` by reversing `cheapest_first` also passes).
