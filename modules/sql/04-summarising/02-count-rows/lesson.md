+++
key = "count-rows"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
expected = [[20]]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Counting rows with COUNT(*)

## Concept

`COUNT(*)` goes in the `SELECT` list, where the column names usually go:

```sql
SELECT COUNT(*)
FROM orders;
```

The `*` here means "rows", not any particular column, so `COUNT(*)` counts every row the query keeps. Add a `WHERE` to count only the rows that match it.

The result is one row holding one number.

## Example

How many customers live in Glebe?

```sql
SELECT COUNT(*)
FROM customers
WHERE suburb = 'Glebe';
```

Output:

```
COUNT(*)
--------
       3
```

## Try it

How many orders were paid for in cash? In `query.sql`, write a query that shows that one number (a whole number).

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

`COUNT(*)` goes where the column names went. The `WHERE` picks the cash orders, as in chapter 1.

## Check

The query must return one row with the number 20. `COUNT(order_id)`, `COUNT(1)` and an alias pass. Without the `WHERE` it shows 124, and `SUM(quantity)` shows 32; both fail.
