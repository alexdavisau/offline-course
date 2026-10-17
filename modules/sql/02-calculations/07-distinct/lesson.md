+++
key = "distinct"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
expected = [[1], [3], [4], [5], [6], [9], [10], [13], [14], [15], [18]]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Each value once with DISTINCT

## Concept

A column often holds the same value many times: 124 orders, but only two ways to pay. `DISTINCT`, straight after `SELECT`, removes the repeats, so each different row comes back once:

```sql
SELECT DISTINCT paid_by
FROM orders;
```

That gives two rows, `card` and `cash`.

`DISTINCT` works on the **whole row**, not on one column. With two columns, `SELECT DISTINCT paid_by, quantity` keeps each different pair once: `card` with 1, `card` with 2, and so on.

The `WHERE` still runs first, so only the rows it keeps are de-duplicated.

## Example

```sql
SELECT DISTINCT paid_by, quantity
FROM orders
ORDER BY paid_by, quantity;
```

Output:

```
paid_by  quantity
-------  --------
card            1
card            2
card            3
card            4
cash            1
cash            2
cash            3
```

Seven rows from 124 orders: nobody paid cash for 4 of anything.

## Try it

Which items have ever been paid for in cash? In `query.sql`, show each `item_id` from the cash orders, once each.

Press **Run** to see the results, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If an `item_id` comes back more than once, `DISTINCT` is missing. It goes straight after `SELECT`, before the column.

## Check

The query's rows must be the 11 different `item_id` values among the cash orders, each once, in any order. Without `DISTINCT` there are 20 rows, so it fails. `DISTINCT item_id, quantity` fails too, because it keeps each pair.
