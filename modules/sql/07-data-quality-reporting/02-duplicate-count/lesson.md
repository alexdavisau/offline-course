+++
key = "duplicate-count"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q1"]
timeout_secs = 15

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Counting the surplus rows

## Concept

A scorecard wants one number per rule, not a list of repeats. For uniqueness, that number is the **surplus**: the rows beyond the first of each key.

Take the number of rows and subtract the number of different keys. `COUNT(DISTINCT …)`, from **Spotting fan-out with COUNT(DISTINCT)**, counts the different keys:

```sql
SELECT COUNT(*)
  - COUNT(DISTINCT isbn) AS surplus
FROM books;
```

0 means every key is unique.

`COUNT(DISTINCT …)` takes one value. When the key is two columns, join them into one text with `||`, from **Joining text**, with a separator between them:

```sql
COUNT(DISTINCT
  member_id || '-' || year)
```

The separator stops different pairs running together: without it, member 1 in year 23 and member 12 in year 3 would both become `123`.

## Example

The menu has six coffees. How many of their prices are repeats?

```sql
SELECT COUNT(*)
  - COUNT(DISTINCT price) AS surplus
FROM items
WHERE category = 'coffee';
```

Press **Run** to try queries like this one. Output:

```
surplus
-------
      2
```

Six coffees share four different prices, so two prices are repeats. (For prices that's fine; for a key it would be a failure.)

## Try it

In `addresses`, a customer and a kind should be unique together. In `query.sql`, show one number (a whole number): how many surplus rows there are.

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

The key is two columns, the customer and the kind, so count the different pairs, not the different customers.

## Check

The check script grades the whole file as one query. It must return one row holding 1 (15 rows, 14 different customer-and-kind keys). Any separator (`'-'`, `'|'`) or none, either column first, and any alias pass. A typed-in number fails, `FROM` or not (`SELECT 1;`, `SELECT 1 FROM addresses LIMIT 1`): the check runs the query again with every second row of every table deleted, and a right answer that doesn't change fails with "count from the data". Each typical mistake gets its own nudge, and no message prints the answer: one column as the key, or `customer_id + kind` (4: customer, 11: kind), `COUNT(*)` alone (15), the distinct count alone (14), the distinct customers alone (11), and `COUNT(*) - COUNT(*)` or `address_id` as the key (0).
