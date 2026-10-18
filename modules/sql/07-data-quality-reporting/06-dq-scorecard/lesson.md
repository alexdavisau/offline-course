+++
key = "dq-scorecard"
work_area = "editor"
editable = ["scorecard.sql"]
project = true
builds_on = ["address-rules", "missing-values", "allowed-values", "number-ranges", "text-patterns", "orphans", "values-agree", "null-rate", "duplicate-count", "freshness", "impossible-dates", "stack-results"]

[check]
type = "criteria"

[[check.items]]
name = "completeness row"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q1:completeness"]
timeout_secs = 15

[[check.items]]
name = "uniqueness row"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q1:uniqueness"]
timeout_secs = 15

[[check.items]]
name = "validity row"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q1:validity"]
timeout_secs = 15

[[check.items]]
name = "consistency row"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q1:consistency"]
timeout_secs = 15

[[check.items]]
name = "timeliness row"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q1:timeliness"]
timeout_secs = 15

[[check.items]]
name = "five rows, one per dimension"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q1:shape"]
timeout_secs = 15

[[check.items]]
name = "question 2: the missing postcode rate"
optional = true
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q2"]
timeout_secs = 15

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" -cmd \".echo on\" < scorecard.sql"]
+++
# Project: the address data quality scorecard

## Concept

This is the chapter's project. There's no new idea in it: you'll report on the `addresses` table the way a data catalogue's checks do, with one count per quality dimension, all in one table.

In **Project: the address rule pack** you listed the bad rows, rule by rule. Now turn that rule pack into counts, one row per dimension, and add timeliness. The fixed today is `'2026-03-16'`.

`scorecard.sql` holds two questions as comments. Write one query under each, and end each query with `;`. Keep the `-- Question` lines: the check uses them to find your answers.

## Example

One row of a scorecard, for a different table:

```sql
SELECT 'completeness' AS dimension,
  COUNT(*) AS bad_rows
FROM customers
WHERE suburb IS NULL;
```

**Run** shows each query, then its result:

```
 dimension    bad_rows
------------  --------
completeness         2
```

That's the shape of each row: a label, then a count.

## Try it

1. **The scorecard:** one query that returns five rows, with two columns, `dimension` first and then `bad_rows` (each count a whole number). Label the rows exactly as below, and count the addresses that break each rule:
   - `completeness`: addresses with no postcode;
   - `uniqueness`: the surplus rows, when a customer and a kind should be unique together;
   - `validity`: addresses that break any of these: the kind isn't `home`, `work` or `postal`; the postcode isn't exactly four digits; the postcode is outside `'2000'` to `'2999'`. Count each bad address once;
   - `consistency`: addresses whose customer doesn't exist, or that are a `home` address whose suburb differs from the customer's;
   - `timeliness`: addresses updated more than 90 days before `'2026-03-16'` (use `julianday`), or after it.
2. **Stretch:** the percentage of addresses with no postcode, as a number from 0 to 100 rounded to one decimal place.

Press **Run** to see both results, then press **Check**. Each dimension ticks off on its own, so you can check after each row. Press **Reset** to go back to the starting file.

## Hint

Each count can reuse a `WHERE` from your rule pack. For the 90 days, subtract day numbers with `julianday`, as in **Timeliness: how old is the newest row?**, and compare the difference with 90.

## Check

Six named goals on Question 1 and one stretch goal on Question 2. Each finds the query under its `-- Question N` line in `scorecard.sql` and runs it on the café data. Question 1's rows are found by their label, which must be spelt exactly, in lower case; the row order and the column names aren't checked, and no failure prints a count. Every count must come from the data: each goal runs the query again with every second row of every table deleted, and a right count that doesn't change (typed in, as `1 AS bad_rows`) fails with "count from the data". Every right count does change (1, 1, 3, 2, 4 become 0, 0, 1, 6, 3). A `;` between the `SELECT`s gets Question 1's own message, pointing at `UNION ALL`.

- **completeness row:** 1 (address 14).
- **uniqueness row:** 1. The surplus rows (15 rows less 14 different keys) and the number of repeated keys (one: customer 12's home address) are both 1 in this data, so either way of counting passes.
- **validity row:** 3 (addresses 9, 10 and 12). One `WHERE` with three tests joined by `OR` passes, and so does adding three separate counts (no address breaks two tests here). Counting the missing postcode as well (4) fails with its own nudge.
- **consistency row:** 2 (addresses 6 and 11), as in the rule pack's Question 3. An inner join or the orphan test alone (1), no kind test (5) and the kind test in `ON` (6) fail, each with its own nudge.
- **timeliness row:** 4 (addresses 3, 7 and 8 are more than 90 days old, 13 is in the future). `julianday('2026-03-16') - julianday(updated_at) > 90` passes, and so does the same limit written another way, such as `updated_at < '2025-12-16'` (or `>= 90`: no address is exactly 90 days old). Leaving out the future test (3) and a 90-day test that finds nothing, such as the subtraction reversed (1), fail, each with its own nudge.
- **five rows, one per dimension:** two columns, and each of the five labels exactly once, with no other rows.
- **question 2: the missing postcode rate** (stretch): 6.7 (1 of 15 addresses). Unrounded, rounded to two places or to a whole number, the fraction, the inverted rate (93.3) fail, each with its own nudge, and a typed-in 6.7 fails the same data test (it becomes 0).

It draws on: Project: the address rule pack, Completeness: finding missing values, Validity: values outside an allowed list, Validity: values outside a range, Validity: values that don't fit a pattern, Consistency: rows that point at nothing, Consistency: do two tables agree?, Missing values as a percentage, Counting the surplus rows, Timeliness: how old is the newest row?, Timeliness: dates that can't be true, and One row per rule with UNION ALL.
