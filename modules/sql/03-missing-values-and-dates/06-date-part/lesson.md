+++
key = "date-part"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
column_order = "any"
expected = [
  [41, "2026-03-07"],
  [55, "2026-03-08"],
  [62, "2026-03-09"],
  [118, "2026-03-15"],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Picking out the date

## Concept

SQLite stores dates and times as text, written biggest part first: `2026-03-02 07:07` is 7:07 in the morning on 2 March 2026. The café's `ordered_at` holds the day and the time together.

When a question is about days, the time gets in the way. The `date` function keeps just the day part:

```sql
date(ordered_at)
```

turns `2026-03-02 07:07` into `2026-03-02`. Like any function, it works in the `SELECT` list and in a `WHERE`.

You may also see `substr(ordered_at, 1, 10)`, which keeps the first 10 characters, or `strftime('%Y-%m-%d', ordered_at)`. For these values all three give the same answer.

## Example

```sql
SELECT order_id,
  date(ordered_at) AS day
FROM orders
WHERE order_id = 1 OR order_id = 40
  OR order_id = 124;
```

Output:

```
order_id     day
--------  ----------
       1  2026-03-02
      40  2026-03-06
     124  2026-03-15
```

## Try it

In `query.sql`, show the `order_id` and the date (just the day, not the time) of every order paid by `cash` for **3 or more** items.

Press **Run** to see the results, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

The `WHERE` needs two conditions joined with `AND`: one for the payment and one for the quantity. Check whether "3 or more" includes 3.

## Check

The query's rows must be orders 41, 55, 62 and 118 with their dates (`2026-03-07` for order 41), in any row order and either column order. `date(ordered_at)`, `substr(ordered_at, 1, 10)` and `strftime('%Y-%m-%d', ordered_at)` all pass, as does `quantity > 2`. The full `ordered_at`, or `quantity > 3` (no rows), fails.
