+++
key = "csv-module"
work_area = "editor"
editable = ["main.py", "orders.csv"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Reading a CSV file: import and the csv module

## Concept

A **CSV** file is a table as text: one row per line, with commas between the values. The first line is usually a **header** of column names. Splitting on commas breaks when a value has a comma in it, so CSV puts such a value in quotes: `"Ham, cheese and tomato",950`.

Python comes with ready-made code for jobs like this, kept in **modules**. `import csv` at the top of a file loads the `csv` module, and its tools are then used with a dot: `csv.reader`.

`csv.reader(f)` reads an open file and gives each row as a list of text, quotes handled. Open the file with `newline=""` as well as the encoding: that's what `csv` asks for, so line endings inside quoted values come out right.

## Example

```python
import csv

with open("trees.csv", encoding="utf-8", newline="") as f:
    rows = list(csv.reader(f))
header = rows[0]
for row in rows[1:]:
    print(row[0], "is", row[1], "metres")
```

If `trees.csv` is `name,height`, `"Gum, river red",30`, `Wattle,8`, it prints `Gum, river red is 30 metres` and `Wattle is 8 metres`.

## Try it

Your lesson folder has `orders.csv`, with the header `name,item,cents` and one order per line:

```
name,item,cents
Mia,Latte,550
Sam,"Ham, cheese and tomato toastie",950
Ava,Chai,520
```

`main.py` starts with `filename = "orders.csv"`. Read it with the `csv` module and make:

1. `count`: how many orders there are, not counting the header (a whole number);
2. `total`: all the `cents` added up (a whole number, in cents).

Press **Run**, then **Check**. The check also tries other files. Press **Reset** to go back to the starting files.

## Hint

Each value comes out as text: `int(row[2])` turns the cents into a number. `rows[1:]` skips the header.

## Check

The check runs `main.py` with `filename` pointing at other CSV files (one order, items with commas in quotes, an item whose quotes hold a line break, and no orders at all, just the header), and `count` and `total` must match each one, as whole numbers. The file must use `csv.reader` (or `csv.DictReader`); splitting each line on commas breaks on the quoted items. No message shows a right value.
