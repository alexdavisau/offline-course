+++
key = "data-profiler"
work_area = "editor"
editable = ["main.py", "members.csv"]
project = true
builds_on = ["with-open", "csv-module", "try-except", "json-module", "reading-an-export", "counting-blanks", "distinct-values", "number-ranges"]

[check]
type = "criteria"

[[check.items]]
name = "a line per column, with its blanks and different values"
[check.items.check]
type = "python"
script = "check.py"
args = ["lines"]
timeout_secs = 20

[[check.items]]
name = "a range for every number column"
[check.items.check]
type = "python"
script = "check.py"
args = ["ranges"]
timeout_secs = 20

[[check.items]]
name = "the record count"
[check.items.check]
type = "python"
script = "check.py"
args = ["count"]
timeout_secs = 20

[[check.items]]
name = "profile.json written"
[check.items.check]
type = "python"
script = "check.py"
args = ["json"]
timeout_secs = 20

[run]
python = "main.py"
+++
# Project: a data profiler

## Concept

This is the chapter's project. There's no new idea in it. A **profiler** is a small program that reads any table and reports what's in each column, so you can see its gaps, repeats and odd values before you build anything on it. Yours will work on any CSV file, whatever its columns.

## Example

One step, on different data: a dict of facts about each column, ready to save as JSON.

```python
import json

facts = {}
for column in ["code", "stock"]:
    facts[column] = {"blank": 0}
print(json.dumps({"records": 2, "columns": facts}, indent=2))
```

`indent=2` lays the JSON out over several lines, two spaces per level, so a person can read the file too.

## Try it

`main.py` starts with `data_file = "members.csv"` and `profile_file = "profile.json"`. Make it:

1. print one line per column, in the file's order: `suburb: 1 blank, 3 different`;
2. for a column whose non-blank values are all whole numbers (at least one), add its range to the line: `postcode: 1 blank, 4 different, 2000 to 2165`;
3. then print `Records: 6`;
4. write `profile_file` as JSON, laid out with `indent=2`: an object with `records` (the count) and `columns`, an object with one entry per column, each an object of `blank`, `different`, `repeated` (the sorted list of non-blank values that turn up more than once), `not_whole` (how many non-blank values aren't whole numbers) and `range` (a list of the smallest and largest whole numbers, or `null` if there are none).

Blank means empty or only spaces, as in "Finding the gaps: counting blanks". For the starting file, **Run** should print:

```
id: 0 blank, 5 different, 101 to 105
name: 1 blank, 5 different
suburb: 1 blank, 3 different
postcode: 1 blank, 4 different, 2000 to 2165
visits: 1 blank, 5 different
Records: 6
```

The check also tries other files. Goals tick off one at a time. Press **Reset** to go back to the starting files.

## Hint

The functions you wrote in the last three lessons do most of the work: copy them in, and loop over the columns.

## Check

Four named goals, each checked by running `main.py` with `data_file` pointing at the check's own CSV files (the starting one, one with different columns, numbers with spaces around them and a negative number, and one with only a header) and `profile_file` at a new file:

- **a line per column, with its blanks and different values:** each column's line starts exactly right.
- **a range for every number column:** the range is on exactly the lines it should be, and right.
- **the record count:** the last line is the record count.
- **profile.json written:** the file reads back as exactly the object described, and its text is laid out over several lines.

No message shows a right value.

It draws on: Closing files for you: with; Reading a CSV file: import and the csv module; Catching an error: try and except; Reading and writing JSON; Reading an export: csv.DictReader; Finding the gaps: counting blanks; Different values, and repeats; and Smallest, largest, and values that don't fit.
