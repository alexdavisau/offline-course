+++
key = "monthly-spend"
work_area = "editor"
editable = ["main.py", "spending.json"]
project = true
builds_on = ["dicts", "sorting", "format-specs", "with-open", "writing-files", "from-import", "dates-and-times", "json-module", "counter"]

[check]
type = "criteria"

[[check.items]]
name = "a line per month, in order, with its total"
[check.items.check]
type = "python"
script = "check.py"
args = ["months"]
timeout_secs = 15

[[check.items]]
name = "the chosen offset decides each bill's month"
[check.items.check]
type = "python"
script = "check.py"
args = ["offset"]
timeout_secs = 15

[[check.items]]
name = "the most visited place"
[check.items.check]
type = "python"
script = "check.py"
args = ["place"]
timeout_secs = 15

[[check.items]]
name = "summary.json written"
[check.items.check]
type = "python"
script = "check.py"
args = ["summary"]
timeout_secs = 15

[run]
python = "main.py"
+++
# Project: a monthly spending summary

## Concept

This is the chapter's project. There's no new idea in it. A banking app has exported a log of spending as JSON, with every time in UTC. You'll total it by month, in the time zone you choose, find the place visited most, and save the summary as JSON for another program to read.

## Example

One step, on different data: grouping visits to a library by day, in a zone 8 hours ahead of UTC.

```python
from datetime import datetime, timedelta, timezone

zone = timezone(timedelta(hours=8))
per_day = {}
for when in ["2026-05-01T15:30:00+00:00", "2026-05-01T17:00:00+00:00"]:
    day = datetime.fromisoformat(when).astimezone(zone).strftime("%Y-%m-%d")
    per_day[day] = per_day.get(day, 0) + 1
print(per_day)
```

Output:

```
{'2026-05-01': 1, '2026-05-02': 1}
```

`.get(day, 0)` is a dict's look-up that gives 0, instead of an error, for a key that isn't there yet. The second visit was after midnight in that zone, so it's on the next day.

## Try it

Your lesson folder has `spending.json`: a list of bills, each with `when` (a UTC timestamp), `place` and `cents`. `main.py` starts with `data_file`, `summary_file`, and `offset_hours = 10`, the time zone to report in, which is your setting to choose. Make `main.py`:

1. total each month's spending, by each bill's date in the zone `offset_hours` from UTC;
2. print one line per month, oldest first, as `2026-03: $109.45` (two decimal places);
3. then print the place with the most bills, as `Most visited: Bakery (3 visits)`;
4. write `summary_file` as JSON: an object with `offset_hours`, `months` (an object of each month's total, in cents) and `most_visited` (the place's name).

For the starting file and offset, **Run** should print:

```
2026-03: $109.45
2026-04: $52.30
2026-05: $60.20
Most visited: Bakery (3 visits)
```

The check also tries other files and other offsets. Goals tick off one at a time. Press **Reset** to go back to the starting files.

## Hint

The month is the timestamp's date in your zone: `.astimezone(zone).strftime("%Y-%m")`. Text like `2026-03` sorts into date order, so `sorted()` puts the months in order.

## Check

Four named goals, each checked by running `main.py` with `data_file` pointing at the check's own JSON files and `summary_file` at a new file:

- **a line per month, in order, with its total:** at offset 10, for the starting bills and for a log over three months, the month lines are exact.
- **the chosen offset decides each bill's month:** the same bills at offsets `-5`, `0` and `5.5`, where bills near midnight at the end of a month move between months, give the right lines.
- **the most visited place:** the last line printed names the place with the most bills, and how many. No two places tie.
- **summary.json written:** the file reads back, as JSON, as exactly `offset_hours`, `months` and `most_visited`, with each month's total in cents.

No message shows a right value.

It draws on: Dictionaries in Python; Sorting, and sorting by a key; Widths and decimals in f-strings: format specs; Closing files for you: with; Writing a file; Other ways to import: from and as; Dates, times and time zones: datetime; Reading and writing JSON; and Counting things: collections.Counter.
