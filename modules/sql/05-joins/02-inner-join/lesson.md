+++
key = "inner-join"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
column_order = "any"
expected = [
  [3, "Hana Sato"],
  [4, "Aisha Rahman"],
  [5, "Sam Lee"],
  [6, "Chloe Martin"],
  [7, "Sam Lee"],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Joining two tables

## Concept

A **join** lets one query use columns from two tables. (This is a different idea from the joining text of **Missing values and dates**: that glued strings together; this pairs up rows.)

```sql
SELECT loans.loan_id, members.name
FROM loans
JOIN members
  ON loans.member_id =
     members.member_id;
```

- `JOIN` names the second table.
- `ON` says which columns must be equal: the foreign key and the key it points at.
- When both tables have a column of the same name, write `table.column`, so SQL knows which one you mean.

Each result row is one pair of rows whose keys match. A row with no partner on the other side doesn't appear at all. This is called an **inner join**; `JOIN` on its own means the same as `INNER JOIN`.

## Example

The item name for each of the first three orders:

```sql
SELECT orders.order_id, items.name,
  orders.quantity
FROM orders
JOIN items
  ON orders.item_id = items.item_id
WHERE orders.order_id <= 3;
```

Press **Run** to try queries like this one. Output:

```
order_id         name         quantity
--------  ------------------  --------
       1  Bacon and egg roll         4
       2  Blueberry muffin           3
       3  English breakfast          1
```

## Try it

In `query.sql`, show each order's `order_id` and the `name` of the customer who placed it, for the orders numbered 7 or lower (`order_id <= 7`).

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

You get 5 rows, not 7: orders 1 and 2 were walk-ins with no `customer_id`, so they have no partner. If you get far more rows, check the `ON`: it compares the order's `customer_id` with the customer's. (Other ways of writing the same join, such as `JOIN customers USING (customer_id)`, pass too.)

## Check

The query's rows must be orders 3 to 7, each with its customer's name (Sam Lee appears twice: two different customers), in any row order and either column order. `JOIN` or `INNER JOIN`, either side of the `=` first, `order_id < 8`, `ORDER BY`, a comma join (`FROM orders, customers WHERE ...`), `USING (customer_id)` and `NATURAL JOIN` all give the same rows and pass. Mistakes: no `ON` (140 rows, every order with every customer), the wrong columns in `ON` (7 rows of the wrong names), `LEFT JOIN` (7 rows, two with no name), no `WHERE` (112 rows).
