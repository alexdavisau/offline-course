+++
key = "reading-an-export"
work_area = "editor"
editable = ["main.py", "members.csv"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Reading an export: csv.DictReader

## Concept

`csv.DictReader(f)` reads an open CSV file one record at a time, each as a dict keyed by the header's names. Its `.fieldnames` attribute is the list of those names, in the file's order, once the reader has started.

`list(reader)` reads every record into a list, which you can then loop over as often as you like, count with `len()`, or index.

Open the file the way "Reading a CSV file: import and the csv module" showed: with `encoding="utf-8"` and `newline=""`, so text in any language, and line breaks inside quoted fields, come through as written.

## Example

```python
import csv

with open("trees.csv", encoding="utf-8", newline="") as f:
    reader = csv.DictReader(f)
    trees = list(reader)
print(reader.fieldnames)
print(len(trees), trees[0]["species"])
```

For a file of 40 trees, that prints the column names, then `40` and the first tree's species.

## Try it

Your lesson folder has `members.csv`, an export from a club's membership system. `main.py` starts with `filename = "members.csv"`. Read the file with `csv.DictReader`, then make:

1. `columns`: the list of column names, in order;
2. `records`: the list of records (one dict each);
3. `count`: how many records there are, a whole number;
4. `names`: a list of each record's `name`, in file order (blank ones included, as `""`).

Press **Run**, then **Check**. The check also tries other files. Press **Reset** to go back to the starting files.

## Hint

Take `reader.fieldnames` while the file is still open, inside the `with` block.

## Check

The check runs `main.py` with `filename` pointing at other exports (one with different columns, one with only a header, one with a name containing a comma in quotes), and the four values must match them. No message shows a right value.
