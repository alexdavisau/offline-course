+++
key = "and-or"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
expected = [
  [41, 3],
  [52, 2],
  [55, 3],
  [62, 3],
  [68, 2],
  [105, 2],
  [118, 3],
  [123, 2],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Combining conditions with AND and OR

## Concept

One `WHERE` can test several things at once:

- `AND` keeps a row only when **both** conditions are true;
- `OR` keeps a row when **either** condition is true, or both.

`AND` is worked out before `OR`, just as `×` comes before `+` in a sum. So

```sql
WHERE category = 'coffee' OR category = 'tea' AND price > 5
```

means "every coffee, plus the teas over $5", which probably isn't what you meant. Put brackets round the part that goes first, as in a sum:

```sql
WHERE (category = 'coffee' OR category = 'tea') AND price > 5
```

Now it's "coffee or tea, and over $5".

## Example

```sql
SELECT name, price
FROM items
WHERE category = 'coffee' AND price > 4.5;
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

## Try it

The café wants to know about bigger cash sales. In `query.sql`, show the `order_id` and `quantity`, in that order, of every order that was **paid by cash** and was for **2 or more** of an item. The `orders` table has the columns you need: `paid_by` holds `'card'` or `'cash'`.

Press **Run** to see the results, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Both things must be true for a row to count, so it's `AND`. "2 or more" includes 2 itself.

## Check

The query's rows must be the `order_id` and `quantity` of the 8 orders paid in cash with a quantity of at least 2, in any row order. `quantity >= 2` and `quantity > 1` both pass, in either order round the `AND`.
