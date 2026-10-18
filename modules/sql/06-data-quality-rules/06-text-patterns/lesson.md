+++
key = "text-patterns"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
column_order = "any"
expected = [
  [12, "20500"],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Validity: values that don't fit a pattern

## Concept

Some validity rules are about shape, not value: "a shelf code is a capital letter then two digits", such as `B12`. `GLOB` compares text with a **pattern**:

| In a pattern | Matches |
|---|---|
| `[0-9]` | one digit |
| `[A-Z]` | one capital letter |
| `*` | any run of characters, or none |
| any other character | itself |

The pattern must describe the **whole** value: `'[A-Z][0-9][0-9]'` matches `B12`, but not `B123` or `b12`. `GLOB` minds capitals.

`NOT GLOB` flips it, and returns the values that don't fit:

```sql
SELECT book_id, shelf
FROM books
WHERE shelf
  NOT GLOB '[A-Z][0-9][0-9]';
```

As with `NOT IN`, a NULL is never returned. (You may meet `LIKE`, another pattern test; this course uses `GLOB`.)

## Example

Rule: emails are written in lower case. The bad rows have a capital letter anywhere:

```sql
SELECT name, email
FROM customers
WHERE email GLOB '*[A-Z]*';
```

Output:

```
     name               email
---------------  -------------------
Priya Natarajan  PRIYA.N@EXAMPLE.COM
```

## Try it

Rule: a postcode is exactly four digits. In `query.sql`, show the `address_id` and `postcode` of every address whose postcode breaks it.

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If no rows come back, look for a `*` in your pattern: it lets extra characters through, so `20500` fits.

## Check

The query's rows must be one row, address 12 with postcode `20500`, in either column order. `NOT GLOB '[0-9][0-9][0-9][0-9]'` passes, and so do `NOT LIKE '____'` and `LENGTH(postcode) <> 4` (the same row in this data). Mistakes: `NOT GLOB '[0-9]*'` or `'[0-9][0-9][0-9][0-9]*'` (0 rows: the `*` lets `20500` fit), `GLOB` without `NOT` (13 rows), and adding `OR postcode IS NULL` (2 rows: the missing postcode is a completeness failure).
