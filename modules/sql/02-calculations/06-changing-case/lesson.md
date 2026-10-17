+++
key = "changing-case"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
column_order = "any"
expected = [
  ["NAN'S BANANA BREAD", 6.5],
  ["HAM AND CHEESE CROISSANT", 8.5],
  ["AVOCADO TOAST", 16],
  ["BACON AND EGG ROLL", 12.5],
  ["ALMOND CROISSANT", 7],
  ["BLUEBERRY MUFFIN", 5],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Changing case

## Concept

Two functions change the case of text:

- `UPPER(text)` turns every letter into a capital: `UPPER('Latte')` is `LATTE`;
- `LOWER(text)` turns every letter into a small one: `LOWER('Latte')` is `latte`.

Anything that isn't a letter, such as a space, a digit or an apostrophe, stays as it is.

They're handy for matching, too. Comparing text is exact, capitals included, so `WHERE LOWER(name) = 'latte'` finds the latte however its name was typed in.

## Example

```sql
SELECT LOWER(name), UPPER(category)
FROM items
WHERE category = 'coffee';
```

Output:

```
LOWER(name)  UPPER(category)
-----------  ---------------
flat white   COFFEE
long black   COFFEE
cappuccino   COFFEE
latte        COFFEE
mocha        COFFEE
piccolo      COFFEE
```

## Try it

The café's new menu board shows names in capitals. In `query.sql`, show the `name` of every item in the `food` category in capital letters, and its `price`.

Press **Run** to see the results, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

The function goes round the column it changes: put `name` inside the brackets. The `WHERE` still compares with `'food'` in small letters, as stored.

## Check

The query's rows must be the six food items' names in capitals (`NAN'S BANANA BREAD` keeps its apostrophe) with their prices, in any row order and either column order. Plain `name` and `LOWER(name)` fail on the values.
