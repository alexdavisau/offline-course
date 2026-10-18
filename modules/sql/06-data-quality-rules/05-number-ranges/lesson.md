+++
key = "number-ranges"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
column_order = "any"
expected = [
  [9, "3000"],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Validity: values outside a range

## Concept

Another kind of validity rule gives a lowest and a highest allowed value. `BETWEEN`, from **Dates between two days**, includes both ends. Put `NOT` in front and it keeps the values **outside** the range, ends excluded:

```sql
WHERE pages NOT BETWEEN 1 AND 2000
```

A range works on text too, compared character by character from the left. That's safe for codes that all have the same number of characters, such as postcodes stored as text. The Northern Territory's run from `'0800'` to `'0899'`, so a delivery firm's depots could be checked with:

```sql
WHERE area_code
  NOT BETWEEN '0800' AND '0899'
```

Write the ends in quotes when the column holds text.

Like `NOT IN`, `NOT BETWEEN` never returns a NULL: a missing value is neither inside the range nor outside it. That's the completeness rule's job.

## Example

Rule: menu prices are between $4 and $15.

```sql
SELECT name, price
FROM items
WHERE price NOT BETWEEN 4 AND 15;
```

Output:

```
    name       price
-------------  -----
Avocado toast   16.0
```

## Try it

Rule: a New South Wales postcode is between `'2000'` and `'2999'`. In `query.sql`, show the `address_id` and `postcode` of every address whose postcode is outside that range.

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

The ends are inside the range: `'2000'` itself is a good postcode. `NOT BETWEEN` gets the ends right for you. If `20500` doesn't come back, that's right: compared as text, it sorts between `'2000'` and `'2999'`. Its problem is its shape, which is the next lesson's rule.

## Check

The query's rows must be one row, address 9 with postcode `3000`, in either column order. `NOT BETWEEN '2000' AND '2999'`, `postcode < '2000' OR postcode > '2999'`, and both with unquoted numbers (SQLite compares them as text for a text column: the same row) pass. Mistakes: `BETWEEN` without `NOT` (13 rows), adding `OR postcode IS NULL` (2 rows: address 14 has no postcode, a completeness failure), and the boundary slip `postcode <= '2000' OR postcode >= '2999'` (2 rows: address 15's `2000` is flagged wrongly). Comparing as numbers, `CAST(postcode AS INTEGER) NOT BETWEEN 2000 AND 2999` (not taught), returns 9 and 12 and fails: the rule is the text range, and `20500` belongs to the shape rule of the next lesson; the Hint says so.
