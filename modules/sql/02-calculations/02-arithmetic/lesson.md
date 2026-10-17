+++
key = "arithmetic"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
column_order = "any"
expected = [
  ["Iced coffee", 40],
  ["Fresh orange juice", 37],
  ["Lemon lime bitters", 34],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Arithmetic in a query

## Concept

SQL calculates with four signs:

| You write | It means |
|---|---|
| `+` and `-` | add, take away |
| `*` | times |
| `/` | divide |

Use them in the `SELECT` list, with column names and numbers: `price * 6`, `quantity + 1`.

As in a sum on paper, `*` and `/` are worked out before `+` and `-`, and brackets go first of all. So `quantity * 2 + 1` is "quantity times 2, then add 1", while `quantity * (2 + 1)` is "quantity times 3".

The new column's heading is the expression itself.

One trap: dividing one whole number by another drops the remainder, so `7 / 2` gives `3`. Prices are stored as decimals, so they divide properly.

## Example

```sql
SELECT order_id, quantity * 2
FROM orders
WHERE order_id <= 3;
```

Output:

```
order_id  quantity * 2
--------  ------------
       1             8
       2             6
       3             2
```

Copy it into `query.sql` and press **Run** to see it for yourself.

## Try it

The café sells cold drinks by the tray: 6 drinks, with $2 off the whole tray. In `query.sql`, show each cold drink's `name` and the price of its tray (`price` times 6, minus 2, in dollars as SQLite gives it; no rounding needed), for every item in the `cold drinks` category.

Press **Run** to see the results, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Check which part the brackets cover, if you used any. `*` is worked out before `-` on its own, so you may not need brackets at all.

## Check

The query's rows must be the three cold drinks' names with their tray prices (40, 37 and 34), in any row order and either column order. `6 * price - 2`, `(price * 6) - 2` and an alias all pass. `(price - 2) * 6` and leaving out the `- 2` fail on the values.
