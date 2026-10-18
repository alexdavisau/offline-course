+++
key = "values-agree"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
column_order = "any"
expected = [
  ["Lucas Rossi", "Camperdown", "Newtown"],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Consistency: do two tables agree?

## Concept

Consistency also covers a fact stored twice. A library's `loans` table might keep each book's `title` as well as its `book_id`, so the title lives in two places, `loans` and `books`. The two copies should agree.

Join on the key, then keep the rows where the copies differ, with `<>`:

```sql
SELECT l.loan_id, l.title, b.title
FROM loans AS l
JOIN books AS b
  ON b.book_id = l.book_id
WHERE l.title <> b.title;
```

Compare like with like: first make sure the two columns really are meant to hold the same fact.

If either side is NULL, `<>` isn't true, so the row isn't returned. A missing value is the completeness rule's job.

## Example

The suburb is stored in `customers`, and each address has a suburb too. Here they are compared for **work** addresses:

```sql
SELECT c.name,
  c.suburb AS lives_in,
  a.suburb AS address_suburb
FROM customers AS c
JOIN addresses AS a
  ON a.customer_id = c.customer_id
WHERE a.kind = 'work'
  AND c.suburb <> a.suburb;
```

Output:

```
    name      lives_in  address_suburb
------------  --------  --------------
Mia Thompson  Newtown   Surry Hills
Sam Lee       Glebe     Redfern
```

These aren't failures: people work away from home. Only a **home** address has to agree with the suburb in `customers`.

## Try it

In `query.sql`, show the customer's `name`, the customer's `suburb` and the address's `suburb` for every `home` address whose suburb differs from the one in `customers`.

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

You need two tests in the `WHERE`: the kind of address, and the suburbs differing. If hundreds of rows come back, check the `ON`.

## Check

The query's rows must be one row: Lucas Rossi, Camperdown, Newtown (address 6), in any column order. `<>` or `!=`, `NOT (c.suburb = a.suburb)`, the kind test in `ON` or `WHERE`, any aliases and either table first pass. Mistakes: no kind test (4 rows: the two work addresses and the postal one too), `=` instead of `<>` (9 rows: the home addresses that agree), and a join with no `ON` (168 rows with the kind test, 238 without: every address paired with every customer).
