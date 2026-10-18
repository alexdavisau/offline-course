+++
key = "sum-and-avg"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
column_order = "any"
expected = [[20, 1.43]]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Adding up with SUM and AVG

## Concept

- `SUM(column)` adds up the values in a column;
- `AVG(column)` is their **average** (the mean): the sum divided by how many values there are.

An average usually has a long tail of digits, so wrap it in `ROUND`: `ROUND(AVG(price), 2)`.

You can ask for several aggregates in one query, separated by commas. They all work on the same rows, the ones the `WHERE` kept, and they all come back in the same single row.

## Example

The coffees' prices added up, and their average:

```sql
SELECT SUM(price),
  ROUND(AVG(price), 2)
FROM items
WHERE category = 'coffee';
```

Output:

```
SUM(price)  ROUND(AVG(price), 2)
----------  --------------------
      29.0                  4.83
```

## Try it

How many lattes does the café sell, and how many per order? In `query.sql`, for the orders of the latte (`item_id` 4), show the total `quantity` ordered (a whole number) and the average quantity per order, rounded to 2 decimal places.

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Wrap `AVG(...)` in `ROUND(..., 2)`. Item 4 is the latte.

## Check

The query must return one row: 20 and 1.43, in either column order. `ROUND(SUM(quantity) * 1.0 / COUNT(*), 2)` and aliases pass. Without `ROUND` the average is 1.4285714285714286 and fails; without the `WHERE` the numbers are for every item and fail.
