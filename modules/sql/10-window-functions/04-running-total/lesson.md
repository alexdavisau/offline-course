+++
key = "running-total"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
column_order = "any"
columns = ["day", "takings", "running_total"]
expected = [
  ["2026-03-02", 99.5, 99.5],
  ["2026-03-03", 94.0, 193.5],
  ["2026-03-04", 70.0, 263.5],
  ["2026-03-05", 65.0, 328.5],
  ["2026-03-06", 93.5, 422.0],
  ["2026-03-07", 109.0, 531.0],
  ["2026-03-08", 85.0, 616.0],
  ["2026-03-09", 127.5, 743.5],
  ["2026-03-10", 101.5, 845.0],
  ["2026-03-11", 92.0, 937.0],
  ["2026-03-12", 74.0, 1011.0],
  ["2026-03-13", 99.0, 1110.0],
  ["2026-03-14", 73.0, 1183.0],
  ["2026-03-15", 101.0, 1284.0],
]

[run]
sql = "query.sql"
seed = "../../_data/cafe.sql"
+++
# A running total with SUM() OVER

## Concept

`SUM` with an `ORDER BY` inside its `OVER` brackets gives a **running total**: each row shows the sum of its own value and every value before it, in that order.

```sql
SELECT week, km,
  SUM(km) OVER (ORDER BY week) AS km_so_far
FROM training_log;
```

Week 1 shows its own km, week 2 shows weeks 1 and 2 added together, and the last week shows the grand total. With empty brackets, `SUM(km) OVER ()` would show the grand total on every row instead: the `ORDER BY` is what makes it run.

`COUNT`, `AVG`, `MIN` and `MAX` run the same way. Rows that tie in the `ORDER BY` are added in together, so order by something with no ties, such as a date or a time.

## Example

Customer 17's order lines through the fortnight, with the units she has bought so far:

```sql
SELECT ordered_at, quantity,
  SUM(quantity) OVER (ORDER BY ordered_at) AS units_so_far
FROM orders
WHERE customer_id = 17;
```

Press **Run** to try queries like this one. Output:

```
   ordered_at     quantity  units_so_far
----------------  --------  ------------
2026-03-03 10:38         2             2
2026-03-06 10:05         1             3
2026-03-06 14:01         4             7
2026-03-07 07:34         3            10
2026-03-07 12:21         1            11
2026-03-10 13:45         2            13
2026-03-12 11:38         2            15
2026-03-12 12:43         1            16
```

## Try it

In `query.sql`, show each `day` (the date only) of the fortnight, its `takings` (its order lines' `quantity * price` added up, in dollars) and a `running_total` of the takings so far, from the first day. SQLite's dollars need no rounding.

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Work the takings per day out first, as a CTE, the way **Naming a query with WITH** did. Then the main query reads the CTE and adds `SUM(takings) OVER (ORDER BY day)`.

## Check

The rows must be the 14 days with their takings and running totals (2026-03-02 99.5 99.5, 2026-03-03 94.0 193.5, … 2026-03-15 101.0 1284.0), in any row order and any column order, with the columns named `day`, `takings` and `running_total`. A CTE, a derived table, and `SUM(SUM(o.quantity * i.price)) OVER (ORDER BY date(o.ordered_at))` straight on the grouped query pass, as do `substr(ordered_at, 1, 10)` for the date and an `ORDER BY` at the end. Mistakes: `OVER ()` (the grand total on every row), no `GROUP BY` in the CTE (one row), the running total in the wrong order (`DESC`), and adding up `price` without `quantity`.
