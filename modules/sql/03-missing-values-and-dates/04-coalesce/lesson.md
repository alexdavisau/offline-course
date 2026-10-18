+++
key = "coalesce"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
column_order = "any"
expected = [
  ["Mia Thompson", "Newtown"],
  ["Oliver Nguyen", "Glebe"],
  ["Sam Lee", "Marrickville"],
  ["Aisha Rahman", "Enmore"],
  ["Jack O'Brien", "Newtown"],
  ["Priya Natarajan", "Stanmore"],
  ["Lucas Rossi", "Camperdown"],
  ["Grace Kim", "unknown"],
  ["Noah Williams", "Erskineville"],
  ["Sam Lee", "Glebe"],
  ["Chloe Martin", "Newtown"],
  ["Ethan Brown", "Marrickville"],
  ["Zara Ali", "Enmore"],
  ["Leo Fischer", "Glebe"],
  ["Ruby Walker", "unknown"],
  ["Hamish Campbell", "Stanmore"],
  ["Isla Chen", "Newtown"],
  ["Mateo Garcia", "Erskineville"],
  ["Hana Sato", "Camperdown"],
  ["Tom Davies", "Marrickville"],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Replacing NULLs with COALESCE

## Concept

`COALESCE` swaps a NULL for a stand-in value you choose:

```sql
COALESCE(email, 'none')
```

gives the row's `email` when it has one, and `'none'` when it's NULL. The stand-in can be text (in single quotes) or a number.

It changes only what the result shows, never the table. It's the usual cure for the blanking out in the last concept lesson: `COALESCE(returns, 0)` turns a missing number into 0 before it's used in a sum.

You may also meet `IFNULL(email, 'none')`, which does the same job in SQLite. `COALESCE` works in every database, so these lessons use it.

## Example

```sql
SELECT order_id,
  COALESCE(customer_id, 0) AS member
FROM orders
WHERE order_id <= 3;
```

Output:

```
order_id  member
--------  ------
       1       0
       2       0
       3      19
```

Orders 1 and 2 were walk-ins, so their NULL `customer_id` shows as 0.

## Try it

In `query.sql`, show every customer's `name` and `suburb`, with the word `unknown` (small letters) wherever the suburb isn't recorded. All 20 customers should appear.

Press **Run** to see the results, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

The stand-in is the second value inside the brackets, after a comma, and text needs single quotes.

## Check

The query's rows must be all 20 customers with their suburb, or `unknown` for Grace Kim and Ruby Walker, in any row order and either column order. `IFNULL(suburb, 'unknown')` and `CASE WHEN suburb IS NULL THEN 'unknown' ELSE suburb END` pass. Plain `suburb` (NULL shows), `'Unknown'` with a capital, and a `WHERE` that drops customers fail.
