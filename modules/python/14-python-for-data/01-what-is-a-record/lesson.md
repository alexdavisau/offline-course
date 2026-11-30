+++
key = "what-is-a-record"
work_area = "answer"

[check]
type = "answer"
expected = '''\s*["']?33["']?\s*'''
match = "regex"
hint = "every value read from a CSV file is text, even when it looks like a number. What does + do to two pieces of text?"
+++
# What a record is

## Concept

Data exported from a database, a spreadsheet or a web form usually arrives as a table: each row a **record** (one customer, one order) and each column a **field** (their name, their postcode). A CSV file is the commonest way to carry one.

`csv.DictReader` reads such a file as one dict per record, with the header line's names as keys, so `row["postcode"]` reads a field by name instead of by position.

Two things about the values catch everyone out:

- every value is **text**, even `12` or `2026-03-01`: convert it with `int()` before you do arithmetic;
- a field left blank is the empty string `""`, not `None` and not 0. Real exports are full of them.

## Example

```python
import csv
import io

text = "code,stock\nA1,5\nB2,\n"
for row in csv.DictReader(io.StringIO(text)):
    print(repr(row["stock"]))
```

Output:

```
'5'
''
```

`io.StringIO` lets text in a string stand in for a file.

## Try it

A file `stock.csv` has the header `code,stock` and the record `C3,3`. A program reads it with `csv.DictReader` into `row`, then runs:

```python
print(row["stock"] + row["stock"])
```

What does it print? Type it, then press **Check**. Press **Reset** to clear your answer.

## Check

It prints `33`: `row["stock"]` is the text `"3"`, and `+` joins two pieces of text. `int(row["stock"]) + int(row["stock"])` would give 6.
