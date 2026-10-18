+++
key = "contact-sheet"
work_area = "editor"
editable = ["sheet.sql"]
project = true
builds_on = ["where", "aliases", "changing-case", "what-is-null", "is-null", "null-spreads", "coalesce", "joining-text", "date-part", "date-range"]

[check]
type = "criteria"

[[check.items]]
name = "question 1: a contact for every customer"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q1"]
timeout_secs = 15

[[check.items]]
name = "question 2: the walk-in orders"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q2"]
timeout_secs = 15

[[check.items]]
name = "question 3: the summer members"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q3"]
timeout_secs = 15

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" -cmd \".echo on\" < sheet.sql"]
+++
# Project: the café contact sheet

## Concept

This is the chapter's project. There's no new idea in it: you'll handle missing values, join text and work with dates, all together, to build the café's contact sheet.

`sheet.sql` holds three questions as comments. Write one query under each, and end each query with `;`. Keep the `-- Question` lines: the check uses them to find your answers. The questions name the columns they want, so use those names with `AS`.

## Example

One step of the pattern, on different data: a line about each Glebe member.

```sql
SELECT name || ' joined ' || joined
  AS line
FROM customers
WHERE suburb = 'Glebe';
```

**Run** shows each query, then its result:

```
             line
-------------------------------
Oliver Nguyen joined 2025-03-03
Sam Lee joined 2025-08-22
Leo Fischer joined 2025-11-15
```

## Try it

Answer the three questions in `sheet.sql`, one query each:

1. **How to reach each customer:** for every customer, `name`, and `contact`: their email in small letters, or the words `no email` where none is recorded.
2. **The walk-in orders:** for every order with no customer, `order_id`, `day` (the date only, not the time) and `note`, written like `walk-in x4`: the words `walk-in x`, then the quantity.
3. **The summer members:** the café ran a summer membership drive, so list everyone who joined from 6 December 2025 to 23 February 2026, both days included: `name`, `suburb` (with `unknown` where it isn't recorded) and `joined`.

Press **Run** to see all three results, then press **Check**. Each goal ticks off on its own, so you can check after each question. Press **Reset** to go back to the starting file.

## Hint

For question 1, `LOWER` can go inside the `COALESCE`, or the `COALESCE` round the `LOWER`. Either way, every customer must show something.

## Check

Three named goals, one per question. Each finds the query under its `-- Question N` line in `sheet.sql`, runs it on the café data and compares the rows in any order. Capitals, spacing, a missing `;` and the order of the columns don't matter.

- **question 1: a contact for every customer:** all 20 customers, with `priya.n@example.com` in small letters and `no email` for Aisha Rahman, Chloe Martin and Mateo Garcia, the second column named `contact`. `IFNULL` passes. Leaving out the `LOWER` or the `COALESCE`, or dropping the customers with no email, fails.
- **question 2: the walk-in orders:** the 12 orders with a NULL `customer_id`, with their date and `walk-in x` plus the quantity, named `day` and `note`. `substr(ordered_at, 1, 10)` passes; `= NULL` finds nothing and fails with a nudge towards `IS NULL`.
- **question 3: the summer members:** Ruby Walker (`unknown`), Hamish Campbell, Isla Chen, Mateo Garcia and Hana Sato, with the suburb column named `suburb`. Both end days hold a member, so the edges matter. `BETWEEN` and `>=` with `<= '2026-02-23'` (or `< '2026-02-24'`) pass; `> '2025-12-06'` drops Ruby Walker and `< '2026-02-23'` drops Hana Sato, and both fail.

It draws on: Filtering rows with WHERE, Naming columns with AS, Changing case, What NULL is, Finding NULLs with IS NULL, NULL spreads, Replacing NULLs with COALESCE, Joining text, Picking out the date, and Dates between two days.
