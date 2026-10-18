+++
key = "aliases"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
column_order = "any"
columns = ["item", "new_price"]
expected = [
  ["English breakfast", 5.5],
  ["Peppermint tea", 5.5],
  ["Chai latte", 6.5],
  ["Matcha latte", 7],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Naming columns with AS

## Concept

A heading like `price * 2` is hard to read. `AS` after a column or an expression gives it a name of your choice, called an **alias**:

```sql
SELECT price * 2 AS price_for_two
FROM items;
```

- The alias becomes the column's heading in the result.
- Use letters, digits and underscores, with no spaces: `price_for_two`, not `price for two`.
- It renames the column only in this result. The table keeps its own column names.
- `AS` itself is optional: `price * 2 price_for_two` works too, but writing `AS` makes it easier to read.

## Example

```sql
SELECT name AS dish,
  price * 2 AS price_for_two
FROM items
WHERE category = 'cold drinks';
```

Output:

```
       dish         price_for_two
------------------  -------------
Iced coffee                  14.0
Fresh orange juice           13.0
Lemon lime bitters           12.0
```

## Try it

Prices are going up by $1. In `query.sql`, show every tea (the `tea` category) with two columns: its `name`, renamed to `item`, and its price plus $1, named `new_price` (in dollars as SQLite gives it; no rounding needed).

Press **Run** and look at the headings, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Each column gets its own `AS`, straight after it and before the comma.

## Check

The query's columns must be named `item` and `new_price` (any capitals, either order), and its rows must be the four teas with their prices plus 1, in any row order. Leaving `AS` out (`name item`) passes. Without the aliases the rows are right but the names aren't, and the check says which names it wants.
