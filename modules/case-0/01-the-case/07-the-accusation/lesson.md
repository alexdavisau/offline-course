+++
key = "accusation"
work_area = "editor"
editable = ["accusation.sql"]
project = true
builds_on = ["reading-lineage", "upstream", "fresh-but-frozen", "counted-twice", "empty-inbox", "who-was-told"]

[check]
type = "criteria"

[[check.items]]
name = "the deprecated table named"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$MODULE_DIR/_lib/casecheck.py\" accuse deprecated"]
timeout_secs = 15

[[check.items]]
name = "the frozen column named"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$MODULE_DIR/_lib/casecheck.py\" accuse frozen"]
timeout_secs = 15

[[check.items]]
name = "the doubling table named"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$MODULE_DIR/_lib/casecheck.py\" accuse doubling"]
timeout_secs = 15

[[check.items]]
name = "the dead inbox named"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$MODULE_DIR/_lib/casecheck.py\" accuse inbox"]
timeout_secs = 15

[[check.items]]
name = "the owner who was never told named"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$MODULE_DIR/_lib/casecheck.py\" accuse owner"]
timeout_secs = 15

[[check.items]]
name = "corrected count calculated (not typed in)"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$MODULE_DIR/_lib/casecheck.py\" accuse count"]
timeout_secs = 15

[[check.items]]
name = "the corrected slide, by region"
optional = true
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$MODULE_DIR/_lib/casecheck.py\" accuse region"]
timeout_secs = 15

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/boardpack.sql'\" < accusation.sql"]
+++
# The accusation

## Concept

This is the chapter's project. There's no new idea in it. Name what went wrong, link by link, and give the Chief Data Officer the right number, calculated from the data.

`accusation.sql` has five labelled lines, one for each clue, in order. Write your answer after each colon, on the same line. Then write one query under the "Corrected count" lines. The labels are comments, so **Run** still works: it shows your query's result.

## Example

A different case, at a café. One label filled in:

```sql
-- old table still in use: menu_old
```

And a count calculated from the data, on that café's tables:

```sql
SELECT COUNT(*)
FROM menu
WHERE on_sale = 1;
```

## Try it

Fill in the five lines in `accusation.sql`, then write the corrected count query: the true number of active customers (a whole number), calculated from the data, not typed in.

The goals tick off one by one when you press **Check**, so you can check as you go. Press **Run** to see your count. Press **Reset** to go back to the starting file.

**Stretch goal:** under the "Stretch" lines, write a second query that shows the corrected slide: the number of active customers in each region (whole numbers). It's optional, and the case passes without it.

## Hint

Each label matches one clue, in order. Your clue 2 and clue 3 results tell you why the true count isn't 63.

## Check

Criteria, six required goals and one stretch, each `casecheck.py accuse <goal>`. Label values are matched ignoring case, quotes and spaces:

- **the deprecated table named:** contains `customers_v1` (or `customers v1`). `customers` gets "that's the current list".
- **the frozen column named:** contains `status`. `last_refreshed` gets "right up to date, which is why the table looked healthy".
- **the doubling table named:** contains `address`. `board_pack_customers` gets "that's where the doubling shows".
- **the dead inbox named:** contains `crm-migration`. `data-alerts` gets "that inbox is read".
- **the owner who was never told named:** contains `reporting`, `pack owner` or `slide owner` (Finance reporting lead or Reporting analyst: neither is subscribed). `data engineer` gets "got both notices".
- **corrected count calculated (not typed in):** the last query under "Corrected count" must contain `FROM` and return one value, 40. Nudges for 63 (the pack's number), 45 (closed accounts still count), 54 (the join still doubles) and 48 (includes closed accounts); `SELECT 40;` gets "calculate it from the data".
- **stretch, the corrected slide by region:** Central Coast 13, Hunter 10, Illawarra 9, Blue Mountains 8, any order. Nudges for a Sydney row and for the pack's own figures.

It draws on: Reading lineage, Clue 1: Upstream, Clue 2: Fresh but frozen, Clue 3: Counted twice, Clue 4: The alarm in an empty room, and Clue 5: Who was told.
