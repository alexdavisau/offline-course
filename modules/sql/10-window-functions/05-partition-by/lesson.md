+++
key = "partition-by"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
column_order = "any"
columns = ["name", "category", "price", "below_top"]
expected = [
  ["Flat white", "coffee", 5.0, 0.5],
  ["Long black", "coffee", 4.5, 1.0],
  ["Cappuccino", "coffee", 5.0, 0.5],
  ["Latte", "coffee", 5.0, 0.5],
  ["Mocha", "coffee", 5.5, 0.0],
  ["Piccolo", "coffee", 4.0, 1.5],
  ["Iced coffee", "cold drinks", 7.0, 0.0],
  ["Fresh orange juice", "cold drinks", 6.5, 0.5],
  ["Lemon lime bitters", "cold drinks", 6.0, 1.0],
  ["Nan's banana bread", "food", 6.5, 9.5],
  ["Ham and cheese croissant", "food", 8.5, 7.5],
  ["Avocado toast", "food", 16.0, 0.0],
  ["Bacon and egg roll", "food", 12.5, 3.5],
  ["Almond croissant", "food", 7.0, 9.0],
  ["Blueberry muffin", "food", 5.0, 11.0],
  ["English breakfast", "tea", 4.5, 1.5],
  ["Peppermint tea", "tea", 4.5, 1.5],
  ["Chai latte", "tea", 5.5, 0.5],
  ["Matcha latte", "tea", 6.0, 0.0],
]

[run]
sql = "query.sql"
seed = "../../_data/cafe.sql"
+++
# A window per group: PARTITION BY

## Concept

So far each window has been the whole result. `PARTITION BY` splits the rows into groups, like `GROUP BY`, and each row's window is only its own group. The rows all stay.

```sql
SELECT name, day, minutes,
  SUM(minutes) OVER (PARTITION BY day) AS day_minutes
FROM classes;
```

Each class shows the total minutes of the classes on its own day, not of the whole week.

It works with numbering too. `ROW_NUMBER() OVER (PARTITION BY day ORDER BY minutes DESC)` starts again at 1 on each day, so the longest class of every day gets 1. `PARTITION BY` comes first inside the brackets, then `ORDER BY`.

## Example

Customers in two suburbs, each with the number of customers in their own suburb:

```sql
SELECT suburb, name, joined,
  COUNT(*) OVER (PARTITION BY suburb) AS in_suburb
FROM customers
WHERE suburb IN ('Glebe', 'Enmore');
```

Press **Run** to try queries like this one. Output:

```
suburb      name         joined    in_suburb
------  -------------  ----------  ---------
Enmore  Aisha Rahman   2025-04-09          2
Enmore  Zara Ali       2025-10-29          2
Glebe   Oliver Nguyen  2025-03-03          3
Glebe   Sam Lee        2025-08-22          3
Glebe   Leo Fischer    2025-11-15          3
```

## Try it

In `query.sql`, show every menu item's `name`, `category` and `price`, and a `below_top` column: how much cheaper it is than the dearest item **in its own category**, in dollars (0 for the dearest).

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

The dearest price in each item's category is `MAX(price) OVER (PARTITION BY category)`. Take the item's own price away from it.

## Check

The rows must be all 19 items with their `below_top` (Mocha, Iced coffee, Avocado toast and Matcha latte 0.0; Blueberry muffin 11.0; and so on), in any row order and any column order, with the columns named `name`, `category`, `price` and `below_top`. The window version, a join to a grouped CTE or derived table of each category's top price, and a correlated subquery pass (any correct query; the Try it names the taught way). Mistakes: `OVER ()` with no partition (every item measured against Avocado toast's 16.0), the subtraction the wrong way round (negative numbers), and `GROUP BY category` (4 rows).
