+++
key = "stack-results"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q1"]
timeout_secs = 15

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# One row per rule with UNION ALL

## Concept

A scorecard has one row per rule. Write each rule as its own `SELECT` of a label and a count, and put `UNION ALL` between them:

```sql
SELECT 'no phone' AS label,
       COUNT(*) AS n
FROM members WHERE phone IS NULL
UNION ALL
SELECT 'no email', COUNT(*)
FROM members WHERE email IS NULL;
```

`UNION ALL` stacks the results into one table, one under the other.

- Every `SELECT` must have the same number of columns, in the same order.
- The column names come from the first `SELECT`.
- A label is just text in quotes: you choose it.
- The whole thing is one query, so there's one `;`, at the very end.

Plain `UNION` exists too, but it quietly merges rows that are exactly the same, so two rules could become one row. Use `UNION ALL`.

## Example

Three rules on `customers`:

```sql
SELECT 'suburb missing' AS rule,
  COUNT(*) AS bad_rows
FROM customers WHERE suburb IS NULL
UNION ALL
SELECT 'email missing', COUNT(*)
FROM customers WHERE email IS NULL
UNION ALL
SELECT 'email has capitals',
  COUNT(*)
FROM customers
WHERE email GLOB '*[A-Z]*';
```

Press **Run** to try queries like this one. Output:

```
       rule         bad_rows
------------------  --------
suburb missing             2
email missing              3
email has capitals         1
```

## Try it

On `addresses`, write one query in `query.sql` that returns three rows, with columns named `rule` and `bad_rows` (each count a whole number). Label the rows exactly like this:

- `postcode missing`: addresses with no postcode;
- `not a home address`: addresses whose `kind` isn't `home`;
- `future date`: addresses updated after `'2026-03-16'`.

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If SQLite says the `SELECT`s don't have the same number of result columns, one `SELECT` is missing its label or its count.

## Check

The check script grades the whole file as one query. Its rows must be the three labels, each with its count (postcode missing 1, not a home address 4, future date 1), in any row order and either column order, with columns named `rule` and `bad_rows`. Labels are compared exactly, capitals and spaces included, and no failure prints the expected rows. `UNION` instead of `UNION ALL` (the rows differ here, so the same result), the rules in any order, `kind <> 'home'` or `!=`, and naming the columns again in later `SELECT`s pass. Each count must come from the data: the query is run again with the last few rows of every table deleted, and a row whose count doesn't change (a typed-in `1 AS bad_rows`) fails with "query the data, don't type the rows in". Mistakes: a label with a capital or a typo (wrong row), no `AS` names (aliases message), one `SELECT` with no label (SQLite's "do not have the same number of result columns"), a `;` between the `SELECT`s ("should be one query"), and `kind = 'home'` (11, with its own nudge).
