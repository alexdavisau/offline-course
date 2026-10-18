+++
key = "cafe-report"
work_area = "editor"
editable = ["report.sql"]
project = true
builds_on = ["what-is-a-table", "select-columns", "what-is-filtering", "where", "and-or", "order-by", "limit"]

[check]
type = "criteria"

[[check.items]]
name = "question 1: the food menu, cheapest first"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q1"]
timeout_secs = 15

[[check.items]]
name = "question 2: cold drinks and food under $7"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q2"]
timeout_secs = 15

[[check.items]]
name = "question 3: the five latest orders"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q3"]
timeout_secs = 15

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" -cmd \".echo on\" < report.sql"]
+++
# Project: the café report

## Concept

This is the chapter's project. There's no new idea in it. Instead, you'll use what this chapter taught, all together, to answer three questions the café's owner has asked.

`report.sql` holds the three questions as comments. Write one query under each, and end each query with `;` so the database can tell where one stops and the next starts. Keep the `-- Question` lines: the check uses them to find your answers.

## Example

A different question: "Who are the Glebe members?"

```sql
-- Who are the Glebe members?
SELECT name, joined
FROM customers
WHERE suburb = 'Glebe';
```

**Run** shows each query, then its result:

```
-- Who are the Glebe members?
SELECT name, joined
FROM customers
WHERE suburb = 'Glebe';
    name         joined
-------------  ----------
Oliver Nguyen  2025-03-03
Sam Lee        2025-08-22
Leo Fischer    2025-11-15
```

## Try it

Answer the three questions in `report.sql`, one query each:

1. **The food menu:** the `name` and `price` of every item in the `food` category, cheapest first.
2. **Cheaper cold drinks and food:** the `name` and `price` of every item in the `cold drinks` or `food` category that costs less than $7.
3. **The latest orders:** the `order_id` and `ordered_at` of the five most recent orders, newest first.

Press **Run** to see all three results, then press **Check**. Each goal ticks off on its own, so you can check after each question. Press **Reset** to go back to the starting file.

## Hint

For question 2, if expensive cold drinks sneak in, remember that `AND` is worked out before `OR`. Brackets decide what goes first.

## Check

Three named goals, one per question. Each finds the query under its `-- Question N` line in `report.sql`, runs it on the café data and compares the rows. Capitals, spacing, `<>` or `!=`, and the order of the two columns don't matter. Row order matters only for questions 1 and 3, which ask for one.

- **question 1: the food menu, cheapest first:** the 6 food items' names and prices, cheapest first.
- **question 2: cold drinks and food under $7:** Fresh orange juice, Lemon lime bitters, Nan's banana bread and Blueberry muffin, in any order. Leaving out the brackets lets the $7 iced coffee in, which fails with a nudge about the price test and about `AND` and `OR`.
- **question 3: the five latest orders:** orders 124 down to 120, newest first, with their times.

It draws on: What a table is, Choosing columns with SELECT, What filtering is, Filtering rows with WHERE, Combining conditions with AND and OR, Sorting with ORDER BY, and Just the first few with LIMIT.
