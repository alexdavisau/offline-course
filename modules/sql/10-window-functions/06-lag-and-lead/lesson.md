+++
key = "lag-and-lead"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
column_order = "any"
columns = ["day", "order_lines", "next_day_lines"]
expected = [
  ["2026-03-02", 7, 8],
  ["2026-03-03", 8, 7],
  ["2026-03-04", 7, 9],
  ["2026-03-05", 9, 9],
  ["2026-03-06", 9, 9],
  ["2026-03-07", 9, 9],
  ["2026-03-08", 9, 10],
  ["2026-03-09", 10, 10],
  ["2026-03-10", 10, 10],
  ["2026-03-11", 10, 10],
  ["2026-03-12", 10, 10],
  ["2026-03-13", 10, 7],
  ["2026-03-14", 7, 9],
  ["2026-03-15", 9, "NULL"],
]

[run]
sql = "query.sql"
seed = "../../_data/cafe.sql"
+++
# The row before and after: LAG and LEAD

## Concept

`LAG(col)` reads `col` from the row **before** this one, and `LEAD(col)` from the row **after** it, in the order inside `OVER`:

```sql
SELECT week, km,
  LAG(km) OVER (ORDER BY week) AS last_week_km
FROM training_log;
```

Each week shows its own km and the week before's, side by side, so you can compare them on one row: `km - LAG(km) OVER (ORDER BY week)` is the change since last week.

The first row has no row before it, so its `LAG` is NULL; the last row's `LEAD` is NULL for the same reason. A NULL there is right: there's nothing to compare with.

## Example

The food items from cheapest to dearest, each with the price of the next-cheapest:

```sql
SELECT name, price,
  LAG(price) OVER (ORDER BY price) AS cheaper_price
FROM items
WHERE category = 'food';
```

Press **Run** to try queries like this one. Output:

```
          name            price  cheaper_price
------------------------  -----  -------------
Blueberry muffin            5.0  NULL
Nan's banana bread          6.5            5.0
Almond croissant            7.0            6.5
Ham and cheese croissant    8.5            7.0
Bacon and egg roll         12.5            8.5
Avocado toast              16.0           12.5
```

## Try it

The café plans its staff from how busy each day is. In `query.sql`, show each `day` (the date only), its `order_lines` (how many order lines it had, a whole number) and `next_day_lines`: the **next** day's order lines, so each row shows tomorrow's beside today's. The last day has no next day.

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Count the order lines per day in a CTE first. The next day's count comes from the row after: `LEAD`, ordered by day.

## Check

The rows must be the 14 days with their order lines and the next day's (2026-03-02 7 8, … 2026-03-14 7 9, and 2026-03-15 9 with a NULL), in any row order and any column order, with the columns named `day`, `order_lines` and `next_day_lines`. A CTE, a derived table, and `LEAD(COUNT(*)) OVER (ORDER BY date(ordered_at))` straight on the grouped query pass, as does `substr(ordered_at, 1, 10)`. Mistakes: `LAG` (the day before, with the NULL on the first day), `LEAD` ordered `DESC` (the same as `LAG`), and the last day's NULL turned into 0 with `COALESCE` (0 isn't a count of a day that hasn't happened).
