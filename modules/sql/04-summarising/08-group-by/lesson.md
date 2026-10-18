+++
key = "group-by"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
column_order = "any"
expected = [
  [1, 34], [2, 22], [3, 14], [4, 20], [5, 5], [6, 7],
  [7, 8], [8, 10], [9, 15], [10, 2], [11, 7], [12, 5],
  [13, 15], [14, 8], [15, 5], [16, 12], [17, 13], [18, 10],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Grouping with GROUP BY

## Concept

`GROUP BY column` makes one group for each different value in the column. It goes after `WHERE`, so the clauses come in this order:

`SELECT`, `FROM`, `WHERE`, `GROUP BY`, `ORDER BY`, `LIMIT`.

```sql
SELECT paid_by, COUNT(*)
FROM orders
GROUP BY paid_by;
```

Put the grouping column in the `SELECT` list too, so each result row says which group it's for. Every other column there should be an aggregate. A plain column that isn't in the `GROUP BY` has many values in one group, and SQLite quietly shows one of them, which is rarely what you meant.

## Example

Customers per suburb:

```sql
SELECT suburb, COUNT(*)
FROM customers
GROUP BY suburb;
```

Output:

```
   suburb     COUNT(*)
------------  --------
NULL                 2
Camperdown           2
Enmore               2
Erskineville         2
Glebe                3
Marrickville         3
Newtown              4
Stanmore             2
```

The two customers with no suburb form a group of their own.

## Try it

How many of each item has the café sold? In `query.sql`, show each `item_id` with the total `quantity` ordered of it (a whole number).

Press **Run** to see the results, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Group by the thing you want one row for. The total is a `SUM`, not a `COUNT`.

## Check

The query's rows must be the 18 items that have been ordered, each with its total quantity (item 1 has 34), in any row order and either column order. Item 19 was never ordered, so it has no group. `GROUP BY 1`, `ORDER BY` and an alias pass. No `GROUP BY` (1 row), `GROUP BY order_id` (124 rows), `COUNT(*)` instead of `SUM(quantity)`, and grouping by two columns fail.
