+++
key = "sales-pack"
work_area = "editor"
editable = ["sales.sql"]
project = true
builds_on = ["aliases", "is-null", "date-part", "what-is-aggregation", "count-rows", "sum-and-avg", "nulls-and-counting", "count-a-column", "what-is-a-group", "group-by", "where-or-having", "having"]

[check]
type = "criteria"

[[check.items]]
name = "question 1: sales by day"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q1"]
timeout_secs = 15

[[check.items]]
name = "question 2: the busy days"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q2"]
timeout_secs = 15

[[check.items]]
name = "question 3: the walk-in days"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q3"]
timeout_secs = 15

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" -cmd \".echo on\" < sales.sql"]
+++
# Project: the café sales pack

## Concept

This is the chapter's project. There's no new idea in it: you'll count, add up, group and filter groups, all together, to summarise the café's fortnight of orders (2 to 15 March 2026).

`sales.sql` holds three questions as comments. Write one query under each, and end each query with `;`. Keep the `-- Question` lines: the check uses them to find your answers. The questions name the columns they want, so use those names with `AS`.

Money totals wait for a later chapter: the prices live in a different table from the orders.

## Example

One step of the pattern, on different data: the items sold by each way of paying.

```sql
SELECT paid_by AS method,
  SUM(quantity) AS units
FROM orders
GROUP BY paid_by;
```

**Run** shows each query, then its result:

```
method  units
------  -----
card      180
cash       32
```

## Try it

Answer the three questions in `sales.sql`, one query each:

1. **Sales by day:** one row per day, with `day` (the date), `orders` (how many orders) and `units` (the total quantity), both whole numbers.
2. **The busy days:** the days on which **16 or more** units were sold, with `day` and `units` (a whole number).
3. **The walk-in days:** the days with **2 or more** walk-in orders (orders with no customer), with `day` and `walk_ins` (a whole number).

Press **Run** to see all three results, then press **Check**. Each goal ticks off on its own, so you can check after each question. Press **Reset** to go back to the starting file.

## Hint

Group by the date, not the date and time: `date(ordered_at)`. For question 3, think about which orders have a NULL `customer_id`.

## Check

Three named goals, one per question. Each finds the query under its `-- Question N` line in `sales.sql`, runs it on the café data and compares the rows in any order. Capitals, spacing, a missing `;` and the order of the columns don't matter.

- **question 1: sales by day:** 14 rows, one per day, with the order count and total quantity, named `day`, `orders` and `units`, with `orders` on the `COUNT` and `units` on `SUM(quantity)`. `GROUP BY date(ordered_at)`, `GROUP BY day` and `substr(ordered_at, 1, 10)` pass. Grouping by `ordered_at` (124 rows) or not grouping (1 row) fails.
- **question 2: the busy days:** the 6 days with 16 or more units (two have exactly 16), named `day` and `units`. `HAVING SUM(quantity) > 15` passes; `> 16` (4 rows) and no `HAVING` (14 rows) fail.
- **question 3: the walk-in days:** 2, 4, 11 and 15 March, each with 2 walk-ins, named `day` and `walk_ins`. `WHERE customer_id IS NULL` with `HAVING COUNT(*) >= 2`, and `HAVING COUNT(*) - COUNT(customer_id) >= 2`, pass. `COUNT(customer_id)` counts the card holders instead and fails, as does `> 2` (no rows).

It draws on: Naming columns with AS, Finding NULLs with IS NULL, Picking out the date, What aggregation is, Counting rows with COUNT(*), Adding up with SUM and AVG, Aggregates skip NULL, Counting values with COUNT(column), What a group is, Grouping with GROUP BY, WHERE or HAVING, and Filtering groups with HAVING.
