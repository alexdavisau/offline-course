+++
key = "missing-matches"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
column_order = "any"
expected = [
  [4, "Aisha Rahman"],
  [5, "Jack O'Brien"],
  [6, "Priya Natarajan"],
  [8, "Grace Kim"],
  [9, "Noah Williams"],
  [11, "Chloe Martin"],
  [15, "Ruby Walker"],
  [17, "Isla Chen"],
  [18, "Mateo Garcia"],
  [20, "Tom Davies"],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Finding what has no match

## Concept

The NULLs a `LEFT JOIN` makes are a signal: they mark the rows of the first table that have no partner. Keep only those rows with `IS NULL`:

```sql
SELECT m.member_id, m.name
FROM members AS m
LEFT JOIN visits AS v ON v.member_id = m.member_id
WHERE v.visit_id IS NULL;
```

That finds the members who have never visited. As **Missing values and dates** showed, `= NULL` never matches anything, so always write `IS NULL`.

Test a column of the second table that is never empty in a real row, normally its key. If you test a column that can be NULL in the data, a row that does have a partner, but a blank value there, sneaks in.

## Example

Customers who have never ordered:

```sql
SELECT c.customer_id, c.name
FROM customers AS c
LEFT JOIN orders AS o ON o.customer_id = c.customer_id
WHERE o.order_id IS NULL;
```

Output:

```
customer_id     name
-----------  ----------
20           Tom Davies
```

## Try it

In `query.sql`, show the `customer_id` and `name` of every customer with no address on file: no row in `addresses`.

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Test the address's key, `address_id`: it's never empty in a real address row. A column such as `postcode` can be empty even when the address exists. (If you already know `NOT IN` or `NOT EXISTS`, they pass too.)

## Check

The query's rows must be the 10 customers with no address (ids 4, 5, 6, 8, 9, 11, 15, 17, 18 and 20), in any row order and either column order. `a.address_id IS NULL`, `a.customer_id IS NULL` or any other column that is never NULL in `addresses`, and `NOT IN` or `NOT EXISTS` with a subquery, all pass. Mistakes: `= NULL` (0 rows), a plain `JOIN` with `IS NULL` (0 rows), no `WHERE` (24 rows), and `a.postcode IS NULL` (11 rows: Zara Ali has an address, with no postcode).
