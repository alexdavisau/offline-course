+++
key = "is-null"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
column_order = "any"
expected = [
  ["Oliver Nguyen", "Glebe"],
  ["Sam Lee", "Marrickville"],
  ["Aisha Rahman", "Enmore"],
  ["Priya Natarajan", "Stanmore"],
  ["Lucas Rossi", "Camperdown"],
  ["Grace Kim", "NULL"],
  ["Noah Williams", "Erskineville"],
  ["Sam Lee", "Glebe"],
  ["Ethan Brown", "Marrickville"],
  ["Zara Ali", "Enmore"],
  ["Leo Fischer", "Glebe"],
  ["Ruby Walker", "NULL"],
  ["Hamish Campbell", "Stanmore"],
  ["Mateo Garcia", "Erskineville"],
  ["Hana Sato", "Camperdown"],
  ["Tom Davies", "Marrickville"],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Finding NULLs with IS NULL

## Concept

To test for a missing value, SQL has its own words:

- `column IS NULL` is true when the column has no value;
- `column IS NOT NULL` is true when it has one.

`column = NULL` looks right but never works: it's a comparison with an unknown, so it's never true and finds nothing.

`IS NULL` is a condition like any other, so it joins others with `AND` and `OR`. To keep the rows where a column differs from something **and** the rows where it's missing, join two tests with `OR`:

```sql
WHERE suburb <> 'Glebe' OR suburb IS NULL
```

## Example

Orders with no `customer_id` come from walk-ins, who have no loyalty card. The walk-in orders among the first 20:

```sql
SELECT order_id, quantity
FROM orders
WHERE customer_id IS NULL AND order_id <= 20;
```

Output:

```
order_id  quantity
--------  --------
       1         4
       2         3
      16         1
```

## Try it

The café is planning a Newtown letterbox drop, and wants a list of everyone it **won't** reach. In `query.sql`, show the `name` and `suburb` of every customer who doesn't live in `Newtown`, **including** the customers whose suburb isn't recorded.

Press **Run** to see the results, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

`<>` drops the rows with no suburb, as the last lesson showed. Add a second test just for them, joined with `OR`.

## Check

The query's rows must be the 16 customers whose suburb isn't Newtown, including Grace Kim and Ruby Walker with `NULL`, in any row order and either column order. `<>` or `!=`, and the two tests in either order, pass. `<> 'Newtown'` alone (14 rows) fails, and so does `OR suburb = NULL` (also 14 rows).
