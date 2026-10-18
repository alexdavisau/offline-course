+++
key = "wrong-clock"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$MODULE_DIR/_lib/casecheck.py\" rows wrong-clock"]
timeout_secs = 15

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/dashboard.sql'\" < query.sql"]
+++
# Clue 3: The wrong clock

## What you found

Clue 2 found that `deliveries_load` gave up 16 times in a row, from Tuesday 02:00, and logged every one at `INFO`, the routine level nobody on call watches. Yet the tile kept its green 99%. Something should have noticed that its data was getting old: `ontime_daily` has a **freshness check**, an automatic test that the table is up to date.

## Concept

**Question:** when was `ontime_daily` last rebuilt, and what is the newest day it has numbers for?

A table holding dated figures has two kinds of time:

- **Load time:** when a job last wrote the table.
- **Data time:** the moment the data describes, such as the day the deliveries happened.

A freshness check pointed at load time passes for as long as the job keeps running, even if each run only rewrites the same old data.

**Reading the query.** `MAX(price)` finds the largest value in a column. Dates and times written `YYYY-MM-DD HH:MM` sort in time order, so their `MAX` is the latest one. A `SELECT` can show several values side by side, separated by commas.

## Example

The freshness check's three most recent results:

```sql
SELECT checked_at, measured_column, age_hours, result
FROM freshness_checks
ORDER BY checked_at DESC
LIMIT 3;
```

Output:

```
   checked_at     measured_column  age_hours  result
----------------  ---------------  ---------  ------
2026-10-22 14:30  built_at               0.5  pass
2026-10-22 10:30  built_at               0.5  pass
2026-10-22 06:30  built_at               0.5  pass
```

Each check measured `built_at` and found it half an hour old: a pass. All 22 checks this week passed.

## Try it

The starter in `query.sql` asks when `ontime_daily` was last rebuilt. Press **Run** to see it.

Add a second column: the newest `day` in the table.

Press **Run** to see the results, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

`built_at` says when the table was rebuilt. Which column says what day the numbers are about?

## Check

`casecheck.py rows wrong-clock` runs the query on a fresh seed. It passes one row, `(2026-10-22 14:00, 2026-10-19)`, in either column order. `SELECT built_at, day FROM ontime_daily ORDER BY day DESC LIMIT 1` and aliases pass; `MAX(built_at) AS day, MAX(day) AS built_at` fails ("the column named day holds built_at's values"). Nudges: `MAX(loaded_at) FROM wh_depot_daily` ("the warehouse table"); `MIN(day)`, or a bare `day` next to `MAX(built_at)` (both give 2026-10-15: "the oldest day"); one column ("the answer has 2"); all 3 rows.
