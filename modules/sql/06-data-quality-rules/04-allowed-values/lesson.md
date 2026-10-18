+++
key = "allowed-values"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
column_order = "any"
expected = [
  [10, "holiday"],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Validity: values outside an allowed list

## Concept

**Validity** asks: is the value allowed? Often the rule is a list: a library book's `format` is `hardback`, `paperback` or `ebook`.

`IN` tests whether a value is on a list:

```sql
WHERE format IN
  ('hardback', 'paperback', 'ebook')
```

`NOT` in front of a test flips it: true becomes false, and false becomes true. So `NOT IN` keeps the rows whose value is **not** on the list, the rows that break the rule:

```sql
SELECT book_id, format
FROM books
WHERE format NOT IN (
  'hardback', 'paperback', 'ebook');
```

The list is the rule: leave an allowed value off, and good rows are flagged. Text must match exactly, capitals included.

A NULL is neither on the list nor off it, so `NOT IN` doesn't return it. A missing value belongs to the completeness rule.

## Example

Rule: a menu item's category is coffee, tea or food.

```sql
SELECT name, category
FROM items
WHERE category NOT IN
  ('coffee', 'tea', 'food');
```

Output:

```
       name          category
------------------  -----------
Iced coffee         cold drinks
Fresh orange juice  cold drinks
Lemon lime bitters  cold drinks
```

Here the data is fine and the rule is wrong: cold drinks is a real category, missing from the list.

## Try it

Rule: an address's `kind` is `home`, `work` or `postal`. In `query.sql`, show the `address_id` and `kind` of every address that breaks it.

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Put all three allowed kinds in the list. If a `postal` address comes back, the list is missing a kind.

## Check

The query's rows must be one row, address 10, `holiday`, in either column order. `NOT IN` with the three kinds in any order, `NOT (kind IN (...))` and `kind <> 'home' AND kind <> 'work' AND kind <> 'postal'` pass. Mistakes: `kind <> 'home'` (4 rows: work and postal addresses too), `IN (...)` without `NOT` (14 rows: the addresses that follow the rule), and a list without `'postal'` (2 rows: address 15, the only postal address, is flagged wrongly).
