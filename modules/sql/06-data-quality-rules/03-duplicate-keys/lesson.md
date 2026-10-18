+++
key = "duplicate-keys"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
column_order = "any"
expected = [
  [12, "home", 2],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Uniqueness: finding repeats

## Concept

**Uniqueness** asks: is anything repeated that shouldn't be? A library's rule might be "each member has one card per year". Then `member_id` and `year` should be unique **together**: one row for each pair.

To find repeats, group by the columns that should be unique. `GROUP BY` can take several columns, and then it makes one group for each different combination of their values. `HAVING` keeps the groups with more than one row:

```sql
SELECT member_id, year,
  COUNT(*) AS copies
FROM cards
GROUP BY member_id, year
HAVING COUNT(*) > 1;
```

Each result row is one repeated key, with the number of times it appears.

A repeat isn't always an error. Two people can share a name, so a repeated name is only a flag to look at. A repeat of something that must be unique is a real failure.

## Example

Customer names that appear more than once:

```sql
SELECT name, COUNT(*) AS copies
FROM customers
GROUP BY name
HAVING COUNT(*) > 1;
```

Output:

```
 name    copies
-------  ------
Sam Lee       2
```

They are two different people (customers 3 and 10), so this one is a flag, not a fault.

## Try it

In `addresses`, a customer may have one `home` address, one `work` address and so on, but never two of the same kind. In `query.sql`, show the `customer_id`, the `kind` and the number of rows (a whole number) for each customer and kind that appear together more than once.

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Group by both columns. A customer with a home and a work address has two rows, which is allowed: they fall into different groups only when `kind` is in the `GROUP BY` too.

## Check

The query's rows must be one row, customer 12, `home`, 2 (addresses 7 and 8), in any column order. `HAVING COUNT(*) > 1`, `>= 2` and `COUNT(address_id)`, the two group columns in either order, and any alias on the count pass. Mistakes: grouping by `customer_id` only (4 rows: customers 1, 10, 12 and 14), no `HAVING` (14 rows), and `WHERE COUNT(*) > 1` (SQLite's "misuse of aggregate", with the "aggregates go in HAVING" nudge).
