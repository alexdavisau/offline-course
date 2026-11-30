+++
key = "per-person-split"
work_area = "editor"
editable = ["main.py"]
project = true
builds_on = ["refactor-the-bill", "for-loops", "fstrings", "division", "what-is-a-dict", "dicts", "tuples", "dict-loops", "sorting"]

[check]
type = "criteria"

[[check.items]]
name = "owes adds up each person's orders"
[check.items.check]
type = "python"
script = "check.py"
args = ["owes"]
timeout_secs = 15

[[check.items]]
name = "one line per person, in name order"
[check.items.check]
type = "python"
script = "check.py"
args = ["lines"]
timeout_secs = 15

[[check.items]]
name = "the number of people"
[check.items.check]
type = "python"
script = "check.py"
args = ["people"]
timeout_secs = 15

[[check.items]]
name = "the dearest order named"
[check.items.check]
type = "python"
script = "check.py"
args = ["dearest"]
timeout_secs = 15

[run]
python = "main.py"
+++
# Project: split the bill per person

## Concept

This is the chapter's project. There's no new idea in it. So far the bill has been split evenly between friends. Now each person pays for what they ordered, and a dict keeps the running total for each of them.

## Example

One step, on different data: counting how many books each person borrowed, with a dict of running totals.

```python
loans = [("Ana", "Dune"), ("Ben", "Emma"), ("Ana", "Ulysses")]
counts = {}
for person, title in loans:
    if person not in counts:
        counts[person] = 0
    counts[person] = counts[person] + 1
print(counts)
```

Output:

```
{'Ana': 2, 'Ben': 1}
```

`not in` is the opposite of `in`: the first time a name turns up, it gets a 0 to add to.

## Try it

`main.py` starts with `orders`, a list of tuples. Each is (person, item, price in cents, quantity). Below it:

1. Make `owes`, a dict from each person's name to what their orders cost in all, in cents (a whole number). Someone who only ordered free things still gets an entry, at 0.
2. Print one line per person, in name order (A to Z), as `Ava owes $17 and 0 cents`.
3. Then print how many people ordered, as `People: 3`.
4. Then print the single dearest order (its price times its quantity), as `Dearest order: Pizza for Mia`. No two orders cost the same.

For the starting orders, **Run** should print:

```
Ava owes $17 and 0 cents
Mia owes $25 and 0 cents
Sam owes $20 and 50 cents
People: 3
Dearest order: Pizza for Mia
```

The check also tries other orders. Goals tick off one at a time. Press **Reset** to go back to the starting file.

## Hint

Unpack each order on the `for` line: `for person, item, price, quantity in orders:`. For the dearest order, keep the best one so far in a variable as you loop, or sort with a `key=` function.

## Check

Four named goals, each checked by running `main.py` with other lists in place of `orders` (the starting six orders; two people where one also had something free; one person with only a free item; and four people with six orders):

- **owes adds up each person's orders:** `owes` is a dict of exactly the people who ordered, each with their total in cents (`int`), free-only people at 0.
- **one line per person, in name order:** the first lines are `<name> owes $<dollars> and <cents> cents`, A to Z.
- **the number of people:** the next line is `People: <n>`.
- **the dearest order named:** the next line is `Dearest order: <item> for <person>`, for the order whose price times quantity is the largest.

Any correct approach passes: `if`/`not in`, a set of names, `sorted(owes)` or `sorted(owes.items())`, a loop that keeps the best order so far, or `sorted` with a `key=` function. No message shows a right value.

It draws on: Project: refactor the bill; Looping over a list; Putting variables into text; Whole division and remainders in Python; What a dictionary is; Dictionaries in Python; Fixed groups: tuples; Looping over a dictionary; and Sorting, and sorting by a key.
