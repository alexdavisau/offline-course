+++
key = "and-or"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
where_hint = true
expected = [
  [6, 4],
  [49, 4],
  [76, 1],
  [90, 4],
  [95, 1],
  [99, 1],
  [123, 4],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Combining conditions with AND and OR

## Concept

One `WHERE` can test several things at once:

- `AND` keeps a row only when **both** conditions are true;
- `OR` keeps a row when **either** condition is true, or both.

`AND` is worked out before `OR`, just as `×` comes before `+` in a sum. So

```sql
WHERE category = 'coffee'
  OR category = 'tea' AND price > 5
```

means "every coffee, plus the teas over $5", which probably isn't what you meant. Put brackets round the part that goes first, as in a sum:

```sql
WHERE (category = 'coffee'
    OR category = 'tea')
  AND price > 5
```

Now it's "coffee or tea, and over $5".

## Example

```sql
SELECT name, price
FROM items
WHERE category = 'coffee'
  AND price > 4.5;
```

Output:

```
   name     price
----------  -----
Flat white    5.0
Cappuccino    5.0
Latte         5.0
Mocha         5.5
```

The long black (4.5) and the piccolo (4.0) are coffee too, but they fail the price test, so `AND` leaves them out. Change `AND` to `OR` and press **Run**: now every coffee comes back, and every other item over $4.50 too.

With brackets, `OR` can go first:

```sql
SELECT name, category, price
FROM items
WHERE (category = 'coffee'
    OR category = 'tea')
  AND price > 5;
```

Output:

```
    name      category  price
------------  --------  -----
Mocha         coffee      5.5
Chai latte    tea         5.5
Matcha latte  tea         6.0
```

Without the brackets, every coffee would come back, whatever its price.

## Try it

The café wants to know how often its two favourite coffees are paid for in cash. In `query.sql`, show the `order_id` and `item_id`, in that order, of every order for **item 1 or item 4** (the flat white and the latte) that was **paid by cash**. The `orders` table has the columns you need: `paid_by` holds `'card'` or `'cash'`.

Press **Run** to see the results, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If card payments sneak in, look at what `AND` joins to: it's worked out before `OR`, so brackets decide what goes first.

## Check

The query's rows must be the `order_id` and `item_id` of the 7 cash orders for item 1 or item 4, in any row order. Any condition order passes, as long as the `OR` is in brackets (or `paid_by <> 'card'` is used). Leaving the brackets out returns 29 rows, so it fails.
