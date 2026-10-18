+++
key = "rounding"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
column_order = "any"
expected = [
  ["Nan's banana bread", 2.17],
  ["Ham and cheese croissant", 2.83],
  ["Avocado toast", 5.33],
  ["Bacon and egg roll", 4.17],
  ["Almond croissant", 2.33],
  ["Blueberry muffin", 1.67],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Rounding numbers

## Concept

Calculations with decimals often end in a long tail of digits: a third of $5.50 is 1.8333333… `ROUND` tidies them:

- `ROUND(value, 2)` rounds to 2 decimal places, as for money;
- `ROUND(value)`, with no places, rounds to a whole number.

`value` can be a column or a whole expression. To round the result of a sum, put the whole sum inside the brackets: `ROUND(price * 1.1, 2)`.

## Example

The tea prices with 10% GST added:

```sql
SELECT name,
  ROUND(price * 1.1, 2) AS with_gst
FROM items
WHERE category = 'tea';
```

Output:

```
      name         with_gst
-----------------  --------
English breakfast      4.95
Peppermint tea         4.95
Chai latte             6.05
Matcha latte            6.6
```

Take the `ROUND` away and press **Run** to see the long tails it hides.

## Try it

Three friends share each food item equally. In `query.sql`, show the `name` of every item in the `food` category and each person's share: the `price` divided by 3, rounded to 2 decimal places.

Press **Run** to see the results, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

`ROUND` goes round the whole sum, `price / 3`, not just `price`. The 2 goes after a comma, inside the brackets.

## Check

The query's rows must be the six food items' names with `price / 3` rounded to 2 places (2.17 for the banana bread), in any row order and either column order. `ROUND(price / 3.0, 2)` passes. No `ROUND`, `ROUND(price / 3)`, `ROUND(price, 2) / 3` and 1 decimal place all fail on the values.
