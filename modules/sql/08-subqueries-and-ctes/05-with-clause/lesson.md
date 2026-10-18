+++
key = "with-clause"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
column_order = "any"
columns = ["day", "takings"]
expected = [
  ["2026-03-07", 109.0],
  ["2026-03-09", 127.5],
  ["2026-03-10", 101.5],
  ["2026-03-15", 101.0],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Naming a query with WITH

## Concept

A derived table works, but the inner query sits in the middle of the outer one, so you read from the inside out. `WITH` lets you write the steps in order instead. It names a query first, then the main query reads it like a table:

```sql
WITH loan_counts AS (
  SELECT member_id,
    COUNT(*) AS loans
  FROM loans
  GROUP BY member_id
)
SELECT member_id, loans
FROM loan_counts
WHERE loans >= 3;
```

The named query is called a **CTE**, short for common table expression. It lasts only for this one query, and nothing is saved in the database.

Read it as two steps: first count each member's loans, then keep the busy members. Choose a name that says what the step makes.

## Example

The categories with more than 50 units sold:

```sql
WITH category_units AS (
  SELECT i.category,
    SUM(o.quantity) AS units
  FROM orders AS o
  JOIN items AS i
    ON o.item_id = i.item_id
  GROUP BY i.category
)
SELECT category, units
FROM category_units
WHERE units > 50;
```

Press **Run** to try queries like this one. Output:

```
category  units
--------  -----
coffee      102
food         63
```

## Try it

In `query.sql`, show the `day` (the date only, without the time) and the `takings` of every day whose takings are more than $100. A day's takings are its order lines' `quantity * price` added up, in dollars as SQLite gives it (no rounding needed). Use a CTE for the takings per day.

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

In the CTE, join `orders` to `items` for the price, and group by `date(ordered_at)` so each day is one row. Then the main query keeps the days over 100. If you get one row, the CTE is missing its `GROUP BY`.

## Check

The query's rows must be the four days with takings over $100 (2026-03-07 109.0, 2026-03-09 127.5, 2026-03-10 101.5 and 2026-03-15 101.0), in any row order and either column order, with the columns named `day` and `takings`. A CTE, a derived table, and `GROUP BY … HAVING` with no CTE all pass (any correct query does; the Try it names the taught way), and so do `substr(ordered_at, 1, 10)` for the date and `>= 100` (no day takes exactly $100: the nearest are 99.5 and 99.0). Mistakes: no `GROUP BY` (1 row, the whole fortnight), adding up `price` without `quantity` (wrong rows), and grouping by `ordered_at` with its time (single lines, none over 100).
