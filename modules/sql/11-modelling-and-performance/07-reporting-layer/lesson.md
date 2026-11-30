+++
key = "reporting-layer"
work_area = "editor"
editable = ["report.sql"]
project = true
builds_on = ["left-join", "join-three-tables", "group-by", "date-part", "customer-spend", "normalisation", "facts-and-dimensions", "views", "what-is-an-index", "reading-a-plan", "create-index"]

[check]
type = "criteria"

[[check.items]]
name = "order_lines view"
[check.items.check]
type = "python"
script = "check.py"
args = ["lines"]
timeout_secs = 15

[[check.items]]
name = "category_days view, built on order_lines"
[check.items.check]
type = "python"
script = "check.py"
args = ["days"]
timeout_secs = 15

[[check.items]]
name = "orders indexed by time"
[check.items.check]
type = "python"
script = "check.py"
args = ["index"]
timeout_secs = 15

[run]
sql = "report.sql"
seed = "../../_data/cafe.sql"
echo = true
+++
# Project: the reporting layer

## Concept

This is the chapter's project. There's no new idea in it: you'll put a reporting layer over the café's tables, out of views and an index.

The café's tables are normalised (from **Each fact once: normalisation**), which is right for storing data but means every report starts with the same joins. A reporting layer does those once. The first view joins the fact table to its dimensions (from **Facts and dimensions**) into one wide row per order line, and the second builds on it. Anyone writing a report then starts from a view, and gets the same answers as everyone else.

## Example

A smaller layer, on the menu alone: a view, a second view built on it, and a question for the second.

```sql
CREATE VIEW menu AS
SELECT name, category, price, price * 100 AS cents
FROM items;

CREATE VIEW category_prices AS
SELECT category, MIN(price) AS cheapest, MAX(price) AS dearest
FROM menu
GROUP BY category;

SELECT * FROM category_prices WHERE category = 'tea';
```

## Try it

`report.sql` has a comment for each step. Write its statements under it:

1. **A view called `order_lines`**, one row per order line, with the columns `order_id`, `day` (the date, from `ordered_at`), `customer` (the customer's name), `item` (the item's name), `category`, `quantity` and `amount` (quantity times price), in that order. Walk-ins have no customer: their lines stay in, with `NULL` for `customer`.
2. **A view called `category_days`**, built on `order_lines` (`FROM order_lines`, not the tables), with one row per day and category that had sales: the columns `day`, `category` and `takings`, the day's total `amount` for that category.
3. **An index on `orders`**, so that finding the orders after a given time, such as `WHERE ordered_at >= '2026-03-14'`, doesn't read every order.

Then answer a question from the layer under the last comment: Saturday 14 March's takings by category, biggest first.

Press **Run** to see each statement and its result, then press **Check**. Each goal ticks off on its own, so you can check part-way. Press **Reset** to go back to the starting file.

## Hint

Write each view's `SELECT` on its own first and Run it, then put `CREATE VIEW ... AS` above it. `order_lines` needs `orders` joined to `items`, and a `LEFT JOIN` to `customers` so the walk-ins stay. For step 3, the column is the one in the `WHERE`.

## Check

The check runs the whole file on a fresh copy of the café data, then looks at the database it left. Three named goals, each checked on its own:

- **order_lines view:** `order_lines` is a view with the seven columns above, in order, and exactly one row for each of the 124 order lines, with the right day, names, quantity and amount.
- **category_days view, built on order_lines:** `category_days` is a view with the columns `day`, `category` and `takings`, its definition reads from `order_lines`, and it has exactly one row per day and category, with that day's total.
- **orders indexed by time:** `orders` still has its 124 rows, and the plan for `SELECT * FROM orders WHERE ordered_at >= '2026-03-14'` is a `SEARCH` using an index.

Rows in any order pass, and names in any case. The question at the end isn't checked: its answer is on screen when you Run. A statement with an error fails every goal, with its own line ("statement N failed: …").

It draws on: Keeping every row with LEFT JOIN; Joining three tables; Grouping with GROUP BY; Picking out the date; Project: the customer spend report; Each fact once: normalisation; Facts and dimensions; Saving a query as a view; What an index is; Reading a query plan; and Making an index with CREATE INDEX.
