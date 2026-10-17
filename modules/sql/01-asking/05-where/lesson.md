+++
key = "where"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
where_hint = true
expected = [
  ["English breakfast", "tea"],
  ["Peppermint tea", "tea"],
  ["Chai latte", "tea"],
  ["Iced coffee", "cold drinks"],
  ["Fresh orange juice", "cold drinks"],
  ["Lemon lime bitters", "cold drinks"],
  ["Nan's banana bread", "food"],
  ["Ham and cheese croissant", "food"],
  ["Avocado toast", "food"],
  ["Bacon and egg roll", "food"],
  ["Almond croissant", "food"],
  ["Blueberry muffin", "food"],
  ["Matcha latte", "tea"],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Filtering rows with WHERE

## Concept

`WHERE` filters the rows. It goes after `FROM`, followed by a condition:

```sql
SELECT name, price
FROM items
WHERE price < 5;
```

Only the rows where the condition is true come back. The conditions are comparisons:

| You write | It means |
|---|---|
| `=` | is the same as (one `=`, not two) |
| `<>` or `!=` | is not the same as (both work) |
| `<` and `>` | is less than, is more than |
| `<=` and `>=` | is at most, is at least |

Numbers are written as they are: `5`, `4.5`. Text goes in **single quotes**: `'tea'`. Text must match exactly, capitals included, so `'Tea'` doesn't match `tea`.

## Example

```sql
SELECT name, price
FROM items
WHERE category = 'tea';
```

Output:

```
      name         price
-----------------  -----
English breakfast    4.5
Peppermint tea       4.5
Chai latte           5.5
Matcha latte         6.0
```

The `category` column decides which rows come back, though it isn't one of the columns shown. Change it to `WHERE price < 5` and press **Run**: you get the four items under $5.

## Try it

In `query.sql`, show the `name` and `category`, in that order, of every item that **isn't** in the `coffee` category.

Press **Run** to see the results, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If no rows were left out, look at the text you're comparing with: the categories are all in small letters, and the text needs single quotes round it.

## Check

The query's rows must be the `name` and `category` of the 13 items whose category isn't `coffee`, in any row order. `<>` and `!=` both pass.
