+++
key = "min-and-max"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
column_order = "any"
expected = [["2026-03-02 10:45", "2026-03-15 14:09"]]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Smallest and largest with MIN and MAX

## Concept

`MIN(column)` gives the smallest value in a column, and `MAX(column)` the largest.

They work on more than numbers:

- on text, `MIN` is the first in A to Z order and `MAX` the last;
- on dates written year, month, day, `MIN` is the earliest and `MAX` the latest.

So they answer "when was the first one, and when was the last?" in one query, without sorting.

## Example

The cheapest and dearest food:

```sql
SELECT MIN(price), MAX(price)
FROM items
WHERE category = 'food';
```

Output:

```
MIN(price)  MAX(price)
----------  ----------
       5.0        16.0
```

## Try it

When did the café take its first and its last cash payment? In `query.sql`, show the earliest and the latest `ordered_at` among the orders paid by `cash`.

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

You need two aggregates in one `SELECT`, with a comma between them, and a `WHERE` for the cash orders.

## Check

The query must return one row: `2026-03-02 10:45` and `2026-03-15 14:09`. Either column order and aliases pass. Without the `WHERE` the times are for every order and fail; `MIN(order_id)` shows order numbers and fails; `ORDER BY ... LIMIT 1` gives only one value and fails.
