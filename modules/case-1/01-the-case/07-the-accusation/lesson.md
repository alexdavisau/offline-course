+++
key = "accusation"
work_area = "editor"
editable = ["accusation.sql"]
project = true
builds_on = ["stale-travels", "as-of", "gave-up", "wrong-clock", "the-threshold", "the-mute"]

[check]
type = "criteria"

[[check.items]]
name = "the day the tile is showing named"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$MODULE_DIR/_lib/casecheck.py\" accuse day"]
timeout_secs = 15

[[check.items]]
name = "the job that gave up named"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$MODULE_DIR/_lib/casecheck.py\" accuse job"]
timeout_secs = 15

[[check.items]]
name = "the wrong clock named"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$MODULE_DIR/_lib/casecheck.py\" accuse clock"]
timeout_secs = 15

[[check.items]]
name = "the delaying setting named"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$MODULE_DIR/_lib/casecheck.py\" accuse setting"]
timeout_secs = 15

[[check.items]]
name = "the silencing named"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$MODULE_DIR/_lib/casecheck.py\" accuse silence"]
timeout_secs = 15

[[check.items]]
name = "late deliveries calculated (not typed in)"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$MODULE_DIR/_lib/casecheck.py\" accuse count"]
timeout_secs = 15

[[check.items]]
name = "the on-time rate, Tuesday to Thursday"
optional = true
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$MODULE_DIR/_lib/casecheck.py\" accuse rate"]
timeout_secs = 15

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/dashboard.sql'\" < accusation.sql"]
+++
# The accusation

## Concept

This is the chapter's project. There's no new idea in it. Name what went wrong, link by link, and give the Chief Operating Officer the real number, calculated from the data.

`accusation.sql` has five labelled lines, one for each clue, in order. Write your answer after each colon, on the same line. Then write one query under the "Corrected count" lines. The labels are comments, so **Run** still works: it shows your query's result.

**Reading the SQL.** One piece you haven't met: `SUM(column)` adds up a column over the rows, the way `COUNT(*)` counts them. Inside it you can do arithmetic on each row first: `SUM(a - b)` subtracts `b` from `a` on every row, then adds up the results.

## Example

A different case, at a café. One label filled in:

```sql
-- tile that went stale: specials board
```

And a total calculated from the data, on that café's tables:

```sql
SELECT SUM(cups)
FROM coffee_sales
WHERE day = '2026-10-14';
```

## Try it

Fill in the five lines in `accusation.sql`, then write the corrected count query: how many deliveries were **late** from Tuesday 20 to Thursday 22 October (a whole number), calculated from the data, not typed in.

The truth is in the depot vendor's export, `depot_daily`: one row per depot per day, with `deliveries` and how many were `on_time`. Days are written like `'2026-10-20'`.

The goals tick off one by one when you press **Check**, so you can check as you go. Press **Run** to see your count. Press **Reset** to go back to the starting file.

**Stretch goal:** under the "Stretch" lines, write a second query that calculates the on-time rate for the same three days, as a percentage to one decimal place: the number the COO should give the executive. It's optional, and the case passes without it.

## Hint

Each label matches one clue, in order. The corrected count comes from the depot's own export, not the warehouse, and it starts on the day the scanners went down.

## Check

Criteria, six required goals and one stretch, each `casecheck.py accuse <goal>`. Label values are matched ignoring case, quotes and spaces:

- **the day the tile is showing named:** `2026-10-19`, `19/10`, `19 Oct`, `19 October`, `October 19th`, `Monday` or `Mon`; an answer that also names the 15th, the 22nd or Thursday, or a time such as `19:00`, fails. `2026-10-22`, `Thursday` or `today` get "that's today, which is what the tile wants you to think"; `2026-10-15` gets "has 99.1% too, but it isn't the one the tile picks"; Tuesday or Wednesday get "the scanners went down on Tuesday".
- **the job that gave up named:** `deliveries_load`, `deliveries load` or `the load job`. `build_ontime_daily` gets "succeeded every hour"; `depot_api` gets "which job gave up on it quietly?".
- **the wrong clock named:** contains `built` (`built_at`), `rebuil`, `build time`, `build timestamp`, `load time` or `last run`. `day` gets "that's what it should have measured"; `loaded_at` gets "belongs to the warehouse table"; `age_hours` gets "the check's answer".
- **the delaying setting named:** contains `12`, `twelve` or `threshold`. `mute` gets "that came after"; `retries` gets "the retries are how the job gave up".
- **the silencing named:** contains `mut` (mute, muted) or `suppress`, or `snooze`. `threshold` gets "that delayed the alert".
- **late deliveries calculated (not typed in):** the last query under "Corrected count" must contain `FROM` and return one value, 752. Nudges for 763 ("Monday was a normal day"), 787 (the whole export), NULL (the warehouse has nothing after Monday), 2323 (the on-time count), 3075 (every delivery), 523 (leaves out Thursday), 566 (starts on Wednesday) and 0 (date format); a day-first date such as `'20/10/2026'` gets "year first"; `SELECT 752;` gets "calculate it from the data".
- **stretch, the on-time rate:** one value within 0.05 of 75.54 (`75.5`, `75.54`, unrounded), or the same as a fraction (`0.755`); a trailing `%` is ignored, so `printf('%.1f%%', …)` passes. Nudges for 75 or 0 (whole-number division), 24.5 (the late rate), 99.1 (the tile), 82.1 (from Monday) and 88.2 (the whole export).

It draws on: Stale travels downstream, Clue 1: What day is "today"?, Clue 2: The job that gave up politely, Clue 3: The wrong clock, Clue 4: The alarm that waited, and Clue 5: Hushed.
