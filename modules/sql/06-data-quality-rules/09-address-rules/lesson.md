+++
key = "address-rules"
work_area = "editor"
editable = ["rules.sql"]
project = true
builds_on = ["left-join", "join-on-the-key", "rule-as-query", "missing-values", "duplicate-keys", "allowed-values", "number-ranges", "text-patterns", "orphans", "values-agree"]

[check]
type = "criteria"

[[check.items]]
name = "question 1: postcodes"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q1"]
timeout_secs = 15

[[check.items]]
name = "question 2: one address of each kind"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q2"]
timeout_secs = 15

[[check.items]]
name = "question 3: addresses that don't fit the customer"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q3"]
timeout_secs = 15

[[check.items]]
name = "question 4: kinds that aren't allowed"
optional = true
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q4"]
timeout_secs = 15

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" -cmd \".echo on\" < rules.sql"]
+++
# Project: the address rule pack

## Concept

This is the chapter's project. There's no new idea in it: you'll write rules as queries, each one returning the rows that break it.

Before the café's monthly pack goes to the owner, check the data it rests on. The `addresses` table was typed in by hand, and the owner wants a list of the rows to fix, rule by rule.

`rules.sql` holds the questions as comments. Write one query under each, and end each query with `;`. Keep the `-- Question` lines: the check uses them to find your answers. The questions name the columns they want, so use those names with `AS` where a column has no name of its own.

## Example

One step of the pattern, on different data: one rule with two parts, "every customer has a suburb, and their email is in lower case". A row is bad if either part fails, so the tests are joined with `OR`:

```sql
SELECT customer_id, name
FROM customers
WHERE suburb IS NULL
  OR email GLOB '*[A-Z]*';
```

**Run** shows each query, then its result:

```
customer_id       name
-----------  ---------------
          6  Priya Natarajan
          8  Grace Kim
         15  Ruby Walker
```

## Try it

Answer the questions in `rules.sql`, one query each:

1. **Postcodes:** an address breaks the postcode rule if its postcode is missing, isn't exactly four digits, or is outside `'2000'` to `'2999'`. Show the `address_id` and `postcode` of each one, once.
2. **One address of each kind:** for each customer and kind that appear together more than once, show the customer's `name`, the `kind`, and `copies`: how many rows there are (a whole number).
3. **Addresses that don't fit the customer:** an address breaks this rule if its customer doesn't exist in `customers`, or if it's a `home` address whose suburb differs from the customer's. Show the `address_id` and the address's `customer_id`.
4. **Stretch:** the kinds in use that aren't allowed (`home`, `work` and `postal` are), each kind once, as `kind`.

Press **Run** to see every result, then press **Check**. Each goal ticks off on its own, so you can check after each question. Press **Reset** to go back to the starting file.

## Hint

Think about NULL in each rule: which tests skip a missing value, and which join keeps a row with no partner?

## Check

Three named goals and one stretch goal, one per question. Each finds the query under its `-- Question N` line in `rules.sql`, runs it on the café data and compares the rows in any order. Typed-in rows fail, `FROM` or not: the check runs each query again with every second row of every table deleted, and a right answer that doesn't change fails with "query the data, don't type the rows in" (Question 3, whose rows are all numbers, says "count from the data, don't type the numbers in"). Capitals, spacing, a missing `;`, any table aliases and the order of the columns don't matter. The column names must be the ones the question gives.

- **question 1: postcodes:** 3 rows, (9, 3000), (12, 20500) and (14, NULL). Three tests joined with `OR` in any order, `LIKE` or `LENGTH` for the shape, and `<`/`>` for the range pass; so do three queries stacked into one result, a way taught in **Data quality reporting** (no address breaks two tests here). Leaving out `IS NULL` (2 rows: 9 and 12), leaving out the shape test (2 rows: 9 and 14) and the boundary slip `<= '2000' OR >= '2999'` (4 rows: adds address 15) fail.
- **question 2: one address of each kind:** 1 row, (Ethan Brown, home, 2), named `name`, `kind` and `copies`. `GROUP BY a.customer_id, a.kind` with or without `c.name` passes. `GROUP BY c.name, a.kind` (2 rows: the two Sam Lees merge into one), grouping by the customer only (4 rows) and no `HAVING` fail.
- **question 3: addresses that don't fit the customer:** 2 rows, (6, 7) and (11, 25). `LEFT JOIN` with `c.customer_id IS NULL OR (a.kind = 'home' AND a.suburb <> c.suburb)`, with or without brackets, passes. An inner join (1 row: address 11 is lost), only one of the two parts (1 row), no kind test (5 rows), the kind test in `ON` (6 rows: work and postal addresses look like orphans) and the customer's `customer_id` instead of the address's (NULL for address 11) fail.
- **question 4: kinds that aren't allowed** (stretch): 1 row, `holiday`, with or without `DISTINCT`.

It draws on: Keeping every row with LEFT JOIN, Join on keys, not names, A rule is a query for the bad rows, Completeness: finding missing values, Uniqueness: finding repeats, Validity: values outside an allowed list, Validity: values outside a range, Validity: values that don't fit a pattern, Consistency: rows that point at nothing, and Consistency: do two tables agree?
