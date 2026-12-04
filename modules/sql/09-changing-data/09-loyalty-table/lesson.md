+++
key = "loyalty-table"
work_area = "editor"
editable = ["loyalty.sql"]
project = true
builds_on = ["customer-spend", "group-by", "case-when", "in-subquery", "what-is-correlated", "ddl-and-dml", "create-table", "constraints", "insert", "insert-select", "update", "delete", "what-is-a-transaction"]

[check]
type = "criteria"

[[check.items]]
name = "the loyalty table and its rules"
[check.items.check]
type = "python"
script = "check.py"
args = ["table"]
timeout_secs = 15

[[check.items]]
name = "members loaded from the orders"
[check.items.check]
type = "python"
script = "check.py"
args = ["loaded"]
timeout_secs = 15

[[check.items]]
name = "points awarded"
[check.items.check]
type = "python"
script = "check.py"
args = ["points"]
timeout_secs = 15

[[check.items]]
name = "tiers set"
[check.items.check]
type = "python"
script = "check.py"
args = ["tiers"]
timeout_secs = 15

[[check.items]]
name = "members with no email removed"
[check.items.check]
type = "python"
script = "check.py"
args = ["removed"]
timeout_secs = 15

[[check.items]]
name = "steps 2 to 5 in one transaction"
optional = true
[check.items.check]
type = "python"
script = "check.py"
args = ["transaction"]
timeout_secs = 15

[run]
sql = "loyalty.sql"
seed = "../../_data/cafe.sql"
echo = true
+++
# Project: the loyalty table

## Concept

This is the chapter's project. There's no new idea in it: you'll make a table, load it, change it and tidy it, all together.

The monthly pack from **Subqueries and CTEs** showed who spends what. Now the owner wants to reward them: a loyalty table with points and tiers, kept in the database so the till can read it. In **Project: the customer spend report** you worked out each customer's spend; here it becomes their points.

`loyalty.sql` has five steps as comments. Write each step's statements under its comment, and end each statement with `;`. The check runs the whole file, top to bottom, on a fresh copy of the café data, then looks at the table you left.

## Example

One step of the pattern, on different data: a `menu_stats` table where each item's `times_ordered` is filled in by a correlated subquery (from **What a correlated subquery is**), one row at a time:

```sql
CREATE TABLE menu_stats (
  item_id       INTEGER PRIMARY KEY,
  times_ordered INTEGER
);
INSERT INTO menu_stats (item_id)
SELECT item_id FROM items WHERE category = 'tea';
UPDATE menu_stats
SET times_ordered = (
  SELECT COUNT(*) FROM orders AS o
  WHERE o.item_id = menu_stats.item_id
);
SELECT * FROM menu_stats;
```

**Run** shows each statement, then its result:

```
item_id  times_ordered
-------  -------------
      7              5
      8              5
      9              6
     19              0
```

## Try it

Write the five steps in `loyalty.sql`:

1. **Make the table** `loyalty`, with `customer_id` (the key), `points` (a whole number that must always be there and can never go below 0) and `tier` (text that must always be there).
2. **Load it:** one row for each customer who has ordered something, with 0 points and the tier `bronze`. Take the customers from the orders, rather than typing them in.
3. **Award points:** 10 points for every dollar each member has spent (a line's cost is `quantity * price`), worked out from the orders.
4. **Set the tiers:** `gold` for 900 points or more, `silver` for 500 to 899. Everyone else stays `bronze`.
5. **Remove** the members who have no email on file: the café can't send them their points.

Stretch: put steps 2 to 5 in one transaction, so the table is never left half-loaded.

Press **Run** to see each statement and the table at the end, then press **Check**. Each goal ticks off on its own, so you can check after each step. Press **Reset** to go back to the starting file.

## Hint

Write each step's `SELECT` on its own first and **Run** it, then turn it into the `INSERT`, `UPDATE` or `DELETE`. For step 2, beware the walk-in orders: they have no `customer_id`.

## Check

Five named goals and a stretch goal. Each runs the whole file on a fresh copy of the café data (statement by statement, as **Run** does; a statement with an error fails every goal with "statement N failed: …"), then tests the `loyalty` table it left. All but the table's rules also run the file again with two new customers added first: 21, with an email and $96 of orders (960 points, gold), and 22, with no email. Rows typed in, rather than worked out, fail there with the goal's own "rather than typing" line.

- **the loyalty table and its rules:** a table `loyalty` (any case) that takes a good row and refuses a repeated `customer_id`, NULL points, negative points (`CHECK (points >= 0)`, or `> -1`) and a NULL tier, each tried inside a savepoint and undone. A table-level `CHECK` or `PRIMARY KEY` passes.
- **members loaded from the orders:** the 16 customers who have ordered and have an email (1, 2, 3, 5, 6, 7, 8, 9, 10, 12, 13, 14, 15, 16, 17 and 19). A walk-in row, or a member with no `customer_id` at all, fails with its own line, and so does loading all 20 customers (Tom Davies, 20, has never ordered). A walk-in left in step 2 usually stops the file with "UNIQUE constraint failed" (its NULL key takes the next free number, which clashes), and loading every customer stops step 3 with "NOT NULL constraint failed" (Tom has no orders, so no points); each error gets a nudge added that names the cause. `DISTINCT`, `GROUP BY`, `IN` and `EXISTS` all pass; so does loading with the points worked out straight away (`INSERT … SELECT customer_id, 10 * SUM(…), 'bronze' … GROUP BY`) and skipping step 3.
- **points awarded:** each member's points, 10 a dollar, for the members with an email (so it holds before step 5 as well as after) (Isla Chen 1075, Ethan Brown 975, Hamish Campbell 900, … Noah Williams 150). A correlated `UPDATE`, a CTE inside the subquery, and `UPDATE … FROM` (SQLite 3.33 and later) pass. Forgetting `quantity` fails.
- **tiers set:** bronze, silver and gold as above, for the members with an email (4 gold, 6 silver and 9 bronze before step 5; 3 gold, 5 silver and 8 bronze after). A member on exactly 900 (Hamish Campbell) must be gold, with its own line for `>`. Two `UPDATE`s, one `UPDATE` with `CASE WHEN`, or the tiers set in step 2's `INSERT` pass.
- **members with no email removed:** no member whose customer has no email (Aisha Rahman 4, Chloe Martin 11 and Mateo Garcia 18), and the other 16 kept.
- **steps 2 to 5 in one transaction** (stretch): one `BEGIN` and `COMMIT` (or `END`) that hold every `INSERT`, `UPDATE` and `DELETE` in the file, step 2's `INSERT` and step 5's `DELETE` among them (words inside quotes don't count). An empty `BEGIN; COMMIT;`, one change wrapped on its own with the steps left outside, and the steps split over two transactions don't count; step 1's `CREATE TABLE` may sit inside or before it. A transaction left open fails every goal: "a transaction is still open at the end of the file".

It draws on: Project: the customer spend report, Grouping with GROUP BY, Choosing a value with CASE, A list that comes from a query, What a correlated subquery is, Reading, changing data, changing shape, Making a table with CREATE TABLE, Rules a table enforces: constraints, Adding rows with INSERT, Filling a table from a query, Changing values with UPDATE, Removing rows with DELETE, and What a transaction is.
