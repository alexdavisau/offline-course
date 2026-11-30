+++
key = "counting-blanks"
work_area = "editor"
editable = ["main.py", "members.csv"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Finding the gaps: counting blanks

## Concept

Before you trust a column, find out how much of it is missing. A blank can hide in more than one shape: the empty string `""`, or a value of only spaces, `"  "`, which looks empty but isn't equal to `""`. `value.strip() == ""` catches both.

The share of a column that's blank is often more telling than the count: 3 blanks in 6 records is half the column. Work it out as a percentage, `blanks * 100 / total`, and decide whether the column is usable.

Some exports write a missing value as a word, such as `NULL` or `n/a`. Treat those as data until you've looked at the file and decided otherwise: it's a choice, not a rule.

## Example

```python
values = ["Hobart", "  ", "", "Perth"]
empty = 0
for value in values:
    if value.strip() == "":
        empty = empty + 1
print(empty, empty * 100 / len(values))
```

Output:

```
2 50.0
```

## Try it

`main.py` reads `members.csv` into `records`. Write a function `blanks(records, column)` that gives back how many records have a blank `column`: empty, or only spaces. Then write `blank_share(records, column)`, which gives back the percentage of records with that column blank, as a number rounded to one decimal place with `round(x, 1)`, or `0` for no records at all.

The starter prints both for each column. Press **Run**, then **Check**. The check also tries its own records. Press **Reset** to go back to the starting files.

## Hint

`blank_share` can call `blanks`. Check for an empty list before dividing.

## Check

The check calls both functions with its own records (blanks of spaces, values that are only a word such as `n/a`, and an empty list) and they must give back the right numbers. No message shows a right value.
