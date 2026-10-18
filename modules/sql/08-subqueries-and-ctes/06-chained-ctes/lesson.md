+++
key = "chained-ctes"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
column_order = "any"
columns = ["name", "spend"]
expected = [
  ["Isla Chen", 107.5],
  ["Aisha Rahman", 98.5],
  ["Ethan Brown", 97.5],
  ["Hamish Campbell", 90.0],
  ["Priya Natarajan", 84.0],
  ["Sam Lee", 82.0],
  ["Grace Kim", 80.0],
  ["Mateo Garcia", 59.5],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# One CTE building on another

## Concept

One `WITH` can name several queries. Separate them with commas, and write `WITH` only once. Each CTE can read the ones above it, so a long question becomes a chain of short steps:

```sql
WITH visit_counts AS (
  SELECT member_id,
    COUNT(*) AS visits
  FROM gym_visits
  GROUP BY member_id
),
regulars AS (
  SELECT member_id
  FROM visit_counts
  WHERE visits >= 10
)
SELECT COUNT(*) AS regular_members
FROM regulars;
```

`regulars` reads `visit_counts`, and the main query reads `regulars`. The main query, and any subquery inside it, can read every CTE in the list.

A CTE that holds a single value, such as an average, works well as a scalar subquery: `(SELECT avg_visits FROM average_visits)`.

## Example

The menu items that have sold more units than the average item:

```sql
WITH item_units AS (
  SELECT i.name,
    SUM(o.quantity) AS units
  FROM orders AS o
  JOIN items AS i
    ON o.item_id = i.item_id
  GROUP BY i.item_id
),
average_units AS (
  SELECT AVG(units) AS avg_units
  FROM item_units
)
SELECT name, units
FROM item_units
WHERE units > (
  SELECT avg_units
  FROM average_units
);
```

Press **Run** to try queries like this one. Output:

```
       name         units
------------------  -----
Flat white             34
Long black             22
Cappuccino             14
Latte                  20
Chai latte             15
Nan's banana bread     15
Bacon and egg roll     12
Almond croissant       13
```

## Try it

In `query.sql`, show the `name` and `spend` of every customer who spends more than the average customer. A customer's spend is the total of `quantity * price` over their order lines, in dollars as SQLite gives it. Work the average over the customers who have ordered.

Use one CTE for each customer's spend and a second for the average spend. Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Leave walk-ins out of the first CTE: join `orders` to `customers` and group by the key, `customer_id`. If walk-in orders form a group of their own, that one big "customer" raises the average.

## Check

The query's rows must be the 8 customers whose spend is above the average of 57.97… over the 19 customers who have ordered (Isla Chen 107.5, Aisha Rahman 98.5, Ethan Brown 97.5, Hamish Campbell 90.0, Priya Natarajan 84.0, Sam Lee 82.0, Grace Kim 80.0 and Mateo Garcia 59.5), in any row order and either column order, with the columns named `name` and `spend`. Two chained CTEs, one CTE with a scalar subquery, a cross join to the average CTE, and `HAVING` with a subquery all pass (any correct query does). An average over all 20 customers, with Tom Davies, who has never ordered, at 0 (from a `LEFT JOIN` and `COALESCE`), is 55.075 and gives the same 8 rows, so it passes too: the Try it says "the customers who have ordered" so that both readings are honest. Mistakes: walk-ins kept as a group with no customer, which pushes the average to 64.2 (7 rows: Mateo Garcia drops out), comparing with the average order line, 10.35… (19 rows), and grouping by `name` (7 rows: the two Sam Lees merge into one customer at 136.5).
