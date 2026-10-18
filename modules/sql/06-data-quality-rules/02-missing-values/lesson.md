+++
key = "missing-values"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
column_order = "any"
expected = [
  [4, "Aisha Rahman"],
  [11, "Chloe Martin"],
  [18, "Mateo Garcia"],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Completeness: finding missing values

## Concept

**Completeness** asks: is the value there? When every row needs a value, such as a library member's phone number, the rule is "every member has a phone". Its bad rows are the ones where the value is missing:

```sql
SELECT member_id, name
FROM members
WHERE phone IS NULL;
```

That's the `IS NULL` test from **Missing values and dates**, used as a rule. There's nothing new to type: the new idea is reading the result as a list of failures.

Empty text, `''`, is missing in spirit too, but it isn't NULL, so `IS NULL` doesn't find it. The café's data has no empty text, so `IS NULL` is enough here.

## Example

Rule: every customer has a suburb.

```sql
SELECT customer_id, name
FROM customers
WHERE suburb IS NULL;
```

Press **Run** to try queries like this one. Output:

```
customer_id     name
-----------  -----------
          8  Grace Kim
         15  Ruby Walker
```

Two customers break the rule.

## Try it

Rule: every customer has an email. In `query.sql`, show the `customer_id` and `name` of every customer who breaks it.

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If no rows come back, check the test: `= NULL` never matches anything, not even a missing value.

## Check

The query's rows must be the three customers with no email (4 Aisha Rahman, 11 Chloe Martin, 18 Mateo Garcia), in any row order and either column order. `email IS NULL`, `NOT (email IS NOT NULL)` and `COALESCE(email, '') = ''` (the same rows here) pass. Mistakes: `email = NULL` and `email = ''` (0 rows), `email IS NOT NULL` (17 rows: the customers who follow the rule).
