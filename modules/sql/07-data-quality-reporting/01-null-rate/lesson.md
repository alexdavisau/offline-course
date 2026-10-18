+++
key = "null-rate"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q1"]
timeout_secs = 15

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Missing values as a percentage

## Concept

A count of bad rows is hard to compare between tables: 5 missing out of 40 is worse than 5 out of 4,000. So catalogues often report a **rate**: the bad rows as a percentage of all the rows.

Two pieces make it:

- In SQLite a comparison is a number: true is 1 and false is 0. So `SUM(phone IS NULL)` adds 1 for each row with no phone: it counts the missing values.
- `COUNT(*)` counts all the rows.

```sql
SELECT 100.0 * SUM(phone IS NULL)
  / COUNT(*) AS missing_pct
FROM members;
```

Its other side, 100 minus it, is the completeness rate: the share of rows that do have a value.

Start with `100.0`, not `100`. As **Arithmetic in a query** showed, dividing one whole number by another drops the remainder: `7 / 40` gives `0`. Starting with `100.0` makes the sum a decimal from the first step, so nothing is lost. `ROUND`, from **Rounding numbers**, can tidy the result.

## Example

The percentage of order lines that came from walk-ins, who have no `customer_id`, rounded to one decimal place:

```sql
SELECT ROUND(
  100.0 * SUM(customer_id IS NULL)
    / COUNT(*),
  1) AS walk_in_pct
FROM orders;
```

Press **Run** to try queries like this one. Output:

```
walk_in_pct
-----------
        9.7
```

## Try it

In `query.sql`, show one number: the percentage of customers who have no email. Give it as a percentage, a number from 0 to 100 (for 1 in 8 it would be 12.5); no rounding needed.

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Count the missing emails inside the `SELECT`, with `SUM(email IS NULL)`, not with a `WHERE`: a `WHERE` would leave `COUNT(*)` only the customers with no email to count.

## Check

The check script grades the whole file as one query. It must return one row holding 15 (3 of 20 customers), as `15`, `15.0` or rounded. `100.0 * SUM(email IS NULL) / COUNT(*)`, `100.0 * (COUNT(*) - COUNT(email)) / COUNT(*)`, `AVG(email IS NULL) * 100`, `100 - 100.0 * COUNT(email) / COUNT(*)`, the `CASE WHEN` sum, `ROUND(…, 1)` round any of them, `printf('%.1f', …)`, `printf('%.2f', …)` and `printf('%d', …)` (text such as `'15.0'` compares as the number), and `100 * SUM(...) / COUNT(*)` (whole-number division happens to come out even here) pass. A typed-in number fails, `FROM` or not (`SELECT 15;`, `SELECT 15 FROM customers LIMIT 1`): the check runs the query again with every second row of every table deleted, and a right answer that doesn't change fails with "count from the data". Each typical mistake gets its own nudge, and no message prints the answer: the count (3), the fraction (0.15), the dropped remainder of `SUM(...) / COUNT(*) * 100.0` (0), the inverted rate (85), a `WHERE email IS NULL` or `COUNT(email IS NULL)` (100: the nudge names both, since `COUNT` counts a false comparison too), `COUNT(email)` (17) and `COUNT(*)` (20).
