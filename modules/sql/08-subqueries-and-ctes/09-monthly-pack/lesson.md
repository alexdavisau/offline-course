+++
key = "monthly-pack"
work_area = "editor"
editable = ["pack.sql"]
project = true
builds_on = ["customer-spend", "group-by", "left-join", "what-is-a-subquery", "in-subquery", "scalar-subquery", "derived-table", "with-clause", "chained-ctes", "what-is-correlated", "exists"]

[check]
type = "criteria"

[[check.items]]
name = "question 1: the top spender in each suburb"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q1"]
timeout_secs = 15

[[check.items]]
name = "question 2: suburbs above the average suburb"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q2"]
timeout_secs = 15

[[check.items]]
name = "question 3: customers who never ordered food"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q3"]
timeout_secs = 15

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" -cmd \".echo on\" < pack.sql"]
+++
# Project: the monthly pack

## Concept

This is the chapter's project. There's no new idea in it: you'll answer three questions with subqueries and CTEs, all together.

The scorecard in **Data quality reporting** said the data can be trusted. Now the owner wants the monthly pack's people pages: who leads each suburb, which suburbs carry the café, and who never buys food. In **Project: the customer spend report** you worked out each customer's spend in one query. Here that query becomes a named step that the others build on.

`pack.sql` holds three questions as comments. Write one query under each, and end each query with `;`. Keep the `-- Question` lines: the check uses them to find your answers. The questions name the columns they want, so use those names with `AS`.

## Example

One step of the pattern, on different data: the dearest item in each category. A CTE finds each category's top price, then a join finds the item that has it.

```sql
WITH dearest AS (
  SELECT category,
    MAX(price) AS top_price
  FROM items
  GROUP BY category
)
SELECT i.category, i.name, i.price
FROM items AS i
JOIN dearest AS d
  ON d.category = i.category
  AND i.price = d.top_price;
```

**Run** shows each query, then its result:

```
 category        name       price
-----------  -------------  -----
coffee       Mocha            5.5
cold drinks  Iced coffee      7.0
food         Avocado toast   16.0
tea          Matcha latte     6.0
```

## Try it

Answer the three questions in `pack.sql`, one query each. Write them as readable CTEs, one named step at a time. A customer's spend is the total of `quantity * price` over their order lines, in dollars as SQLite gives it (no rounding needed), and a customer's suburb is the `suburb` in `customers`.

1. **The top spender in each suburb:** `suburb`, `name` and `spend` of the customer with the highest spend in each suburb. A missing suburb isn't a suburb.
2. **Suburbs above the average suburb:** `suburb` and `sales`, the total spend of the customers who live there, for each suburb whose sales are more than the average of the suburb totals. Work the average out in the query, rather than typing it in.
3. **Customers who never ordered food:** the `customer_id` and `name` of every customer who has ordered something, but never anything in the `food` category.

Press **Run** to see all three results, then press **Check**. Each goal ticks off on its own, so you can check after each question. Press **Reset** to go back to the starting file.

## Hint

Start each answer with the spend per customer as a CTE, the way you wrote it in **Project: the customer spend report**. For question 3, beware `NOT IN`: some food orders are walk-ins.

## Check

Three named goals, one per question. Each finds the query under its `-- Question N` line in `pack.sql`, runs it on the café data and compares the rows in any order. Any correct query passes: the Try it asks for readable CTEs, but the check never requires `WITH`, so derived tables, subqueries and `NOT IN` with its NULLs left out pass too. Typed-in rows fail, `FROM` or not: the check runs each query again with every second row of every table deleted, and a right answer that doesn't change fails with "query the data, don't type the rows in" (each right result does change: on the thinned data Q1 has 4 rows, Q2 2 and Q3 6). Capitals, spacing, a missing `;`, any table aliases and the order of the columns don't matter. The column names must be the ones the question gives.

- **question 1: the top spender in each suburb:** 7 rows (Camperdown Hana Sato 46.0, Enmore Aisha Rahman 98.5, Erskineville Mateo Garcia 59.5, Glebe Sam Lee 54.5, Marrickville Ethan Brown 97.5, Newtown Isla Chen 107.5, Stanmore Hamish Campbell 90.0), named `suburb`, `name` and `spend`. No suburb has a tie. Two CTEs joined on suburb and top spend, a correlated subquery for the top spend, and SQLite's bare column beside `MAX()` (`SELECT suburb, name, MAX(spend) … GROUP BY suburb`, a SQLite quirk that gives the right row) pass, with the no-suburb customers left out. Keeping them (8 rows: a row with no suburb) fails with its own nudge, and so does a spend without `quantity`.
- **question 2: suburbs above the average suburb:** 4 rows (Newtown 226.0, Marrickville 179.5, Stanmore 174.0 and Glebe 143.5, just 0.29 above the average of 143.214…), named `suburb` and `sales`. Leaving the no-suburb group in the average (137.6875) keeps the same 4 rows and passes. Comparing with the average customer's spend, 57.97…, fails (all 7 suburbs). A typed-in average fails, in any form (`sales > 143.2`, `143 <= sales`, `> (143.2)`, `> +143.2`, `> (SELECT 143.2)`, a `BETWEEN`, in `WHERE` or `HAVING`): the check also runs Q2 with every price ten times higher, where a right query still gives the same four suburbs (the average moves with the totals) but a typed-in number lets all seven through. The thinned-data test alone wouldn't catch it, because the suburb totals change on the thinned data. A number elsewhere in the query, such as `o.quantity > 0`, `HAVING COUNT(*) > 0`, `LIMIT 5` or `ROUND(sales, 1)`, passes.
- **question 3: customers who never ordered food:** 4 rows (5 Jack O'Brien, 10 Sam Lee, 13 Zara Ali and 15 Ruby Walker), named `customer_id` and `name`. `EXISTS` with `NOT EXISTS`, `IN` with a guarded `NOT IN`, and a `LEFT JOIN … IS NULL` pass. Forgetting "has ordered" (5 rows: Tom Davies, who has never ordered, comes in) and a bare `NOT IN` over the food orders (0 rows: five of them are walk-ins) fail, each with its own nudge.

It draws on: Project: the customer spend report, Grouping with GROUP BY, Keeping every row with LEFT JOIN, What a subquery is, A list that comes from a query, A subquery that gives one value, A table you make with a subquery, Naming a query with WITH, One CTE building on another, What a correlated subquery is, and Is there a match? EXISTS and NOT EXISTS.
