+++
key = "create-index"
work_area = "editor"
editable = ["script.sql"]

[check]
type = "python"
script = "check.py"
args = ["q1"]
timeout_secs = 15

[run]
sql = "script.sql"
seed = "../../_data/cafe.sql"
+++
# Making an index with CREATE INDEX

## Concept

`CREATE INDEX` makes an index (from **What an index is**) on one or more columns of a table:

```sql
CREATE INDEX name ON table (column);
```

The name is yours to choose; a name that says what it's for, such as `items_by_category`, helps later. SQLite fills the index from the rows already there, keeps it up to date from then on, and uses it whenever a query's plan is quicker with it. Queries don't mention indexes: you write the same `SELECT`, and only the plan changes.

An index on two columns, `(customer_id, ordered_at)`, is sorted by the first and then by the second, so it helps lookups on `customer_id`, or on both, but not on `ordered_at` alone.

`DROP INDEX name;` removes one; the table's rows are untouched.

## Example

The menu looked up by category, with the plan before and after an index:

```sql
EXPLAIN QUERY PLAN SELECT * FROM items WHERE category = 'tea';
CREATE INDEX items_by_category ON items (category);
EXPLAIN QUERY PLAN SELECT * FROM items WHERE category = 'tea';
```

Press **Run** on statements like these: the first plan's `detail` reads `SCAN items`, and the second's `SEARCH items USING INDEX items_by_category (category=?)`.

## Try it

The café often looks up one customer's orders, and `script.sql` has that question at the bottom. Above it, make an index on `orders` that lets SQLite find a customer's orders without reading them all. Name it whatever you like.

Press **Run** to see customer 7's four order lines. To see the plan change, put `EXPLAIN QUERY PLAN` in front of the `SELECT` and Run again, then take it back out. Then press **Check**. Press **Reset** to go back to the starting file.

## Hint

The query looks rows up by `customer_id`, so that's the column to index.

## Check

The check runs the whole file on a fresh copy of the café data, then looks at the database it left. `orders` must still have its 124 rows and have an index whose first column is `customer_id` (any name, any case), and the plan for `SELECT order_id, item_id, quantity, ordered_at FROM orders WHERE customer_id = 7` must be a `SEARCH` using an index. The `SELECT` in the file isn't checked, and `EXPLAIN QUERY PLAN` left in passes. Mistakes, each with its own line: no index on `orders`; an index on another column, or with `customer_id` second; a statement with an error ("statement N failed: …").
