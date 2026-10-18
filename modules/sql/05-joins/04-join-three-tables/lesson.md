+++
key = "join-three-tables"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
column_order = "any"
expected = [
  [11, "Sam Lee", "Peppermint tea"],
  [12, "Mateo Garcia", "Long black"],
  [13, "Isla Chen", "Long black"],
  [14, "Lucas Rossi", "Almond croissant"],
  [15, "Grace Kim", "Ham and cheese croissant"],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Joining three tables

## Concept

Each `JOIN` adds one more table, and each needs its own `ON`:

```sql
SELECT l.loan_id, m.name AS member,
  b.title AS book
FROM loans AS l
JOIN members AS m
  ON l.member_id = m.member_id
JOIN books AS b
  ON l.book_id = b.book_id;
```

Here `loans` sits in the middle: it holds two foreign keys, one pointing at `members` and one at `books`. Each `ON` matches one of them with the key it points at.

As in **Joining two tables**, a column name that two of the tables share needs its table in front (`m.name`). With two `name` columns in the result, name them with `AS` so the result says which is which.

## Example

```sql
SELECT o.order_id,
  c.name AS customer,
  i.name AS item
FROM orders AS o
JOIN customers AS c
  ON o.customer_id = c.customer_id
JOIN items AS i
  ON o.item_id = i.item_id
WHERE o.order_id >= 8
  AND o.order_id <= 10;
```

Output:

```
order_id     customer             item
--------  ---------------  ------------------
       8  Ethan Brown      English breakfast
       9  Priya Natarajan  Bacon and egg roll
      10  Ethan Brown      Latte
```

## Try it

In `query.sql`, show the `order_id`, the customer's name and the item's name for orders 11 to 15.

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

`customers` and `items` both have a column called `name`, so a bare `name` is ambiguous: say which one with its table's alias.

## Check

The query's rows must be orders 11 to 15, each with its customer's and its item's name, in any row order and any column order. Joining `items` before `customers`, either side of each `=` first, `BETWEEN 11 AND 15` and `> 10 AND < 16`, with or without `AS` on the columns, all pass. Mistakes: a bare `name` (SQLite's "ambiguous column name"), the second `JOIN` without `ON` (95 rows), and the second `ON` on the wrong key, such as `i.item_id = c.customer_id` (5 rows, wrong item names).
