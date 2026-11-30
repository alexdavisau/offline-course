+++
key = "daily-trends"
work_area = "editor"
editable = ["trends.sql"]
project = true
builds_on = ["customer-spend", "group-by", "with-clause", "chained-ctes", "monthly-pack", "what-is-a-window", "row-number", "rank", "running-total", "partition-by", "lag-and-lead"]

[check]
type = "criteria"

[[check.items]]
name = "question 1: day-on-day change"
[check.items.check]
type = "python"
script = "check.py"
args = ["q1"]
timeout_secs = 15

[[check.items]]
name = "question 2: the best seller in each category"
[check.items.check]
type = "python"
script = "check.py"
args = ["q2"]
timeout_secs = 15

[[check.items]]
name = "question 3: the top two spenders in each suburb"
[check.items.check]
type = "python"
script = "check.py"
args = ["q3"]
timeout_secs = 15

[run]
sql = "trends.sql"
seed = "../../_data/cafe.sql"
echo = true
+++
# Project: daily trends

## Concept

This is the chapter's project. There's no new idea in it: you'll answer three questions with window functions, all together.

The monthly pack from **Subqueries and CTEs** has its people pages. Now the owner wants its trends pages: how the takings moved from day to day, what sells best in each category, and who leads each suburb, with the runner-up beside them.

`trends.sql` holds three questions as comments. Write one query under each, and end each query with `;`. Keep the `-- Question` lines: the check uses them to find your answers. The questions name the columns they want, so use those names with `AS`.

## Example

One step of the pattern, on different data: the first customer to join in each suburb. A CTE numbers the customers within each suburb, then the main query keeps number 1. A window's result can't go in its own query's `WHERE`, because the `WHERE` runs first, so the filter goes in the next step:

```sql
WITH ranked AS (
  SELECT suburb, name, joined,
    ROW_NUMBER() OVER (
      PARTITION BY suburb ORDER BY joined
    ) AS n
  FROM customers
  WHERE suburb IS NOT NULL
)
SELECT suburb, name, joined
FROM ranked
WHERE n = 1;
```

**Run** shows each query, then its result:

```
   suburb          name          joined
------------  ---------------  ----------
Camperdown    Lucas Rossi      2025-06-18
Enmore        Aisha Rahman     2025-04-09
Erskineville  Noah Williams    2025-07-30
Glebe         Oliver Nguyen    2025-03-03
Marrickville  Sam Lee          2025-03-21
Newtown       Mia Thompson     2025-02-14
Stanmore      Priya Natarajan  2025-05-27
```

## Try it

Answer the three questions in `trends.sql`, one query each, with window functions. A day's takings are its order lines' `quantity * price` added up, and a customer's spend is the same over their own order lines, both in dollars as SQLite gives them (no rounding needed).

1. **Day-on-day change:** `day` (the date only), `takings` and `change`: the day's takings minus the takings of the day before. The first day has no day before it.
2. **The best seller in each category:** `category`, `name` and `units` (the quantities added up) of the item with the most units sold in each category.
3. **The top two spenders in each suburb:** `suburb`, `name`, `spend` and `place` (1 for the biggest spender in the suburb, 2 for the next) of the top two customers in every suburb. A missing suburb isn't a suburb.

Press **Run** to see all three results, then press **Check**. Each goal ticks off on its own, so you can check after each question. Press **Reset** to go back to the starting file.

## Hint

For questions 2 and 3, rank in one CTE (`PARTITION BY` the group, `ORDER BY` the figure, biggest first), then keep the places you want in the main query.

## Check

Three named goals, one per question. Each finds the query under its `-- Question N` line in `trends.sql`, runs it on the café data and compares the rows in any order. Any correct query passes: the Try it asks for window functions, but the check never requires `OVER`, so correlated subqueries and self-joins pass too. Typed-in rows fail: the check runs each query again with every second row of every table deleted, and a right answer that doesn't change fails with "query the data, don't type the rows in" (each right result does change). Capitals, spacing, a missing `;`, any table aliases and the order of the columns don't matter. The column names must be the ones the question gives.

- **question 1: day-on-day change:** 14 rows, from 2026-03-02 99.5 with a NULL change to 2026-03-15 101.0 28.0, named `day`, `takings` and `change`. Mistakes with their own nudges: the change the wrong way round (yesterday minus today), `LEAD` in place of `LAG`, and a 0 in place of the first day's NULL.
- **question 2: the best seller in each category:** 4 rows (coffee Flat white 34, cold drinks Fresh orange juice 7, food Nan's banana bread 15, tea Chai latte 15), named `category`, `name` and `units`. No category has a tie at the top, so `RANK`, `ROW_NUMBER`, and SQLite's bare column beside `MAX()` all pass. Ranking across the whole menu instead of within each category fails on the row count.
- **question 3: the top two spenders in each suburb:** 14 rows, two for each of the seven suburbs (Camperdown Hana Sato 46.0 1 and Lucas Rossi 22.0 2, … Stanmore Hamish Campbell 90.0 1 and Priya Natarajan 84.0 2), named `suburb`, `name`, `spend` and `place`. No suburb ties for second, so `RANK` and `ROW_NUMBER` both pass. Keeping the customers with no suburb (16 rows) and keeping everyone (17 rows) fail on the row count, with a nudge about filtering in an outer query.

It draws on: Project: the customer spend report, Grouping with GROUP BY, Naming a query with WITH, One CTE building on another, Project: the monthly pack, What a window function is, Numbering rows with ROW_NUMBER, Ties share a place: RANK, A running total with SUM() OVER, A window per group: PARTITION BY, and The row before and after: LAG and LEAD.
