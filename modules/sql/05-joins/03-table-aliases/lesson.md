+++
key = "table-aliases"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q1"]
timeout_secs = 15

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Short names for tables

## Concept

Writing a table's full name in front of every column gets long. An **alias** gives a table a short name for the length of one query. Write it straight after the table name, in `FROM` or `JOIN`:

```sql
SELECT l.loan_id, m.name
FROM loans AS l
JOIN members AS m
  ON l.member_id = m.member_id;
```

`AS` may be left out: `FROM loans l` means the same.

Once a table has an alias, use only the alias in that query. The full name stops working: `members.name` would now fail with "no such column".

This is the same `AS` you used to name columns, now naming a table.

## Example

```sql
SELECT o.order_id, i.name
FROM orders AS o
JOIN items AS i
  ON o.item_id = i.item_id
WHERE o.order_id >= 4
  AND o.order_id <= 6;
```

Output:

```
order_id     name
--------  ----------
       4  Cappuccino
       5  Flat white
       6  Latte
```

The café also keeps an `addresses` table, new in this chapter: `address_id`, `customer_id`, `kind` (`home`, `work` or `postal`), `suburb`, `postcode` and `updated_at`. A customer can have several addresses, or none.

## Try it

In `query.sql`, give `customers` and `addresses` short names (`c` and `a` are good, but any short names pass). Then show the customer's `name` and the address's `kind` for every address whose `suburb` is `Glebe`.

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Both tables have a `suburb` column. The task is about where the address is, so filter on the address's suburb. And once you've named a table `c`, write `c.name`, not `customers.name`.

## Check

The check script grades the whole file as one query. Its rows must be the three addresses in Glebe with their customers' names (Sam Lee, Leo Fischer and Oliver Nguyen, all `home`), in any row order and either column order. Both tables must have an alias: `customers c`, `customers AS c`, quoted names (`"customers" c`, `customers AS "c"`), any alias names and any keyword case pass, and so does either table first. No alias on either table fails, even with the right rows, and so does an alias written only in a comment or a string, even one like `'x, customers c'` that has a comma or FROM before it inside the string. Filtering on `c.suburb` fails (5 rows: it finds customers who live in Glebe, with their other addresses), and `customers.name` after aliasing fails with SQLite's "no such column".
