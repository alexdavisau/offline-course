+++
key = "distinct-values"
work_area = "editor"
editable = ["main.py", "members.csv"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Different values, and repeats

## Concept

Two questions tell you a lot about a column:

- **How many different values does it have?** A column of 6 records with 6 different values could identify each record; one with 2 different values is a category, such as a state or a yes/no.
- **Are any values repeated where they shouldn't be?** An `id` that turns up twice usually means a record was exported twice, or two records got the same number.

A set answers the first: `len(set(values))`. A `Counter` answers the second: any value with a count above 1 is repeated.

Blanks aren't values. Leave them out of both, or every column with gaps gets an extra "different value", `""`.

## Example

```python
from collections import Counter

tags = ["red", "blue", "red", "", "green", "red"]
kept = [t for t in tags if t.strip() != ""]
print(len(set(kept)))
print([t for t, n in Counter(kept).items() if n > 1])
```

Output:

```
3
['red']
```

## Try it

`main.py` reads `members.csv` into `records`. Write two functions, each leaving out blank values (empty, or only spaces):

1. `distinct(records, column)`: how many different values the column has, a whole number;
2. `repeated(records, column)`: a list of the values that turn up more than once, sorted.

Treat values exactly as written: `Hobart` and `hobart` are different. The starter prints both for each column. Press **Run**, then **Check**. The check also tries its own records. Press **Reset** to go back to the starting files.

## Hint

Make the list of non-blank values first; both functions start from it.

## Check

The check calls both functions with its own records (blanks of spaces, values that differ only in capitals, and an empty list), and `distinct` must give back the right whole number and `repeated` the right sorted list. No message shows a right value.
