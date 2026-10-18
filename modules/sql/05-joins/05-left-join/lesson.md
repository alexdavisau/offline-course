+++
key = "left-join"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
column_order = "any"
expected = [
  ["Mia Thompson", 5],
  ["Oliver Nguyen", 6],
  ["Sam Lee", 7],
  ["Aisha Rahman", 10],
  ["Jack O'Brien", 4],
  ["Priya Natarajan", 7],
  ["Lucas Rossi", 4],
  ["Grace Kim", 6],
  ["Noah Williams", 3],
  ["Sam Lee", 7],
  ["Chloe Martin", 5],
  ["Ethan Brown", 10],
  ["Zara Ali", 4],
  ["Leo Fischer", 5],
  ["Ruby Walker", 3],
  ["Hamish Campbell", 6],
  ["Isla Chen", 8],
  ["Mateo Garcia", 6],
  ["Hana Sato", 6],
  ["Tom Davies", 0],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Keeping every row with LEFT JOIN

## Concept

An inner join drops a row that has no partner. Sometimes you need every row, partner or not: every member, including the ones who have never visited.

`LEFT JOIN` keeps every row of the first table, the one named before `LEFT JOIN`. Where the second table has no matching row, its columns come back as NULL.

```sql
SELECT m.name,
  COUNT(v.visit_id) AS visits
FROM members AS m
LEFT JOIN visits AS v
  ON v.member_id = m.member_id
GROUP BY m.member_id;
```

Counting a column from the second table gives 0 for a member with no visits, because that column is NULL there (aggregates skip NULL). `COUNT(*)` would give 1: the row itself still exists, it's just half empty.

`LEFT OUTER JOIN` means the same as `LEFT JOIN`.

## Example

How often each tea has been ordered, including teas nobody has ordered:

```sql
SELECT i.name,
  COUNT(o.order_id) AS times_ordered
FROM items AS i
LEFT JOIN orders AS o
  ON o.item_id = i.item_id
WHERE i.category = 'tea'
GROUP BY i.item_id;
```

Output:

```
      name         times_ordered
-----------------  -------------
English breakfast              5
Peppermint tea                 5
Chai latte                     6
Matcha latte                   0
```

With a plain `JOIN`, Matcha latte would be missing.

## Try it

In `query.sql`, show every customer's `name` and the number of order lines they have (a whole number), including customers who have never ordered. Group by the customer's key, `customer_id`.

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Start from `customers`, so every customer is kept. A customer with no orders should show 0, not 1: count a column from `orders`, not `*`.

## Check

The query's rows must be all 20 customers with their order line counts (Tom Davies 0; the two Sam Lees 7 each), in any row order and either column order. `LEFT OUTER JOIN`, `COUNT(o.order_id)` or any other `orders` column, `GROUP BY c.customer_id, c.name`, and `COALESCE` round the count pass. Mistakes: a plain `JOIN` (19 rows: Tom Davies is gone), `COUNT(*)` (Tom Davies shows 1), and `GROUP BY c.name` (19 rows: the two Sam Lees merged into 14).
