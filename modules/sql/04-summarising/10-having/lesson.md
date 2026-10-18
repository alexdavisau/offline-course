+++
key = "having"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
column_order = "any"
expected = [[3, 7], [4, 10], [6, 7], [10, 7], [12, 10], [17, 8]]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Filtering groups with HAVING

## Concept

`HAVING` goes straight after `GROUP BY`, and before any `ORDER BY`. It's followed by a test on an aggregate:

```sql
SELECT item_id, COUNT(*)
FROM orders
GROUP BY item_id
HAVING COUNT(*) >= 10;
```

Only the groups that pass the test come back.

Use `WHERE` for tests on plain columns, such as `paid_by = 'cash'`, and `HAVING` for tests on aggregates. The two can be in the same query. Watch the edges, as with any test: `>= 7` includes 7, and `> 7` doesn't.

## Example

Which way of paying covers more than 100 items?

```sql
SELECT paid_by, SUM(quantity)
FROM orders
GROUP BY paid_by
HAVING SUM(quantity) > 100;
```

Output:

```
paid_by  SUM(quantity)
-------  -------------
card               180
```

Cash covers only 32 items, so its group is dropped.

## Try it

Which loyalty-card customers are regulars? In `query.sql`, show each `customer_id` and their number of orders (a whole number), for customers with **7 or more** orders. Leave out the walk-ins, who have no `customer_id`.

Press **Run** to see the results, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

The test on `COUNT(*)` belongs in `HAVING`, after `GROUP BY`. Walk-ins form a group of their own with a NULL id: filter them out.

## Check

The query's rows must be customers 3, 4, 6, 10, 12 and 17 with their order counts, in any row order and either column order. `WHERE customer_id IS NOT NULL` with `HAVING COUNT(*) >= 7`, `HAVING customer_id IS NOT NULL AND COUNT(*) >= 7`, and `COUNT(customer_id)` or `> 6` pass. Leaving the walk-ins in (7 rows), `> 7` (3 rows), no `HAVING`, and `COUNT(*)` in a `WHERE` (an error) fail.
