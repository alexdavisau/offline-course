+++
key = "join-on-the-key"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
column_order = "any"
expected = [
  ["2026-03-02 12:02", "Flat white"],
  ["2026-03-02 14:28", "Flat white"],
  ["2026-03-06 13:39", "Peppermint tea"],
  ["2026-03-09 13:17", "Flat white"],
  ["2026-03-10 14:41", "Chai latte"],
  ["2026-03-12 11:58", "Flat white"],
  ["2026-03-13 07:39", "Long black"],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Join on keys, not names

## Concept

The database does what your `ON` says, not what you meant. An `ON` that compares the wrong two columns runs without complaint: it pairs rows that happen to hold the same number, and the result is meaningless.

Names fool you the same way, because a name isn't unique. A library might have two members called Alex Wong. A join or a filter on `name = 'Alex Wong'` matches both of them, and their loans are mixed together.

So:

- join on keys: each foreign key with the key it points at;
- to pick out one person, filter on their key, or on another column that tells them apart, such as their suburb.

## Example

A wrong join that runs anyway:

```sql
SELECT o.order_id, c.name
FROM orders AS o
JOIN customers AS c
  ON o.item_id = c.customer_id
WHERE o.order_id <= 3;
```

Output:

```
order_id       name
--------  ---------------
       1  Hamish Campbell
       2  Mateo Garcia
       3  Lucas Rossi
```

Nothing errors, but each order's item number was matched against customer numbers, so these names have nothing to do with the orders.

## Try it

The café has two customers called Sam Lee. In `query.sql`, show the `ordered_at` and the item's `name` of every order placed by the Sam Lee who lives in Glebe. Join `orders` to `customers` and to `items`, each on its key.

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

`WHERE c.name = 'Sam Lee'` matches both of them. Look up which Sam Lee lives in Glebe, then filter by their `customer_id`, or by name and suburb together.

## Check

The query's rows must be the 7 orders of customer 10 (Sam Lee of Glebe), each with its time and item name, in any row order and either column order. `WHERE c.customer_id = 10`, `WHERE c.name = 'Sam Lee' AND c.suburb = 'Glebe'`, and `o.customer_id = 10` with no join to `customers` all pass. Mistakes: filtering on the name only (14 rows: both Sam Lees), on the suburb only (18 rows: every Glebe customer), and joining `items` on `c.customer_id` (7 rows, all "Iced coffee").
