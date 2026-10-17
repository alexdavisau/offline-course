+++
key = "order-by"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = true
expected = [
  ["Piccolo", 4],
  ["English breakfast", 4.5],
  ["Long black", 4.5],
  ["Peppermint tea", 4.5],
  ["Blueberry muffin", 5],
  ["Cappuccino", 5],
  ["Flat white", 5],
  ["Latte", 5],
  ["Chai latte", 5.5],
  ["Mocha", 5.5],
  ["Lemon lime bitters", 6],
  ["Matcha latte", 6],
  ["Fresh orange juice", 6.5],
  ["Nan's banana bread", 6.5],
  ["Almond croissant", 7],
  ["Iced coffee", 7],
  ["Ham and cheese croissant", 8.5],
  ["Bacon and egg roll", 12.5],
  ["Avocado toast", 16],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Sorting with ORDER BY

## Concept

Without being told, a database promises nothing about the order of the rows it gives back. `ORDER BY` sorts them by a column. It goes after `WHERE`, or after `FROM` when there's no `WHERE`:

```sql
SELECT name, price
FROM items
ORDER BY price;
```

- On its own, `ORDER BY` sorts from smallest to largest: numbers low to high, text A to Z, dates earliest first. You can write `ASC` (ascending) after the column to say so.
- `DESC` (descending) after the column turns it round: largest first.
- When several rows tie, add a second column after a comma to sort those ones: `ORDER BY price, name` sorts by price, then rows with the same price by name.

## Example

```sql
SELECT name, joined
FROM customers
WHERE suburb = 'Newtown'
ORDER BY joined DESC;
```

Output:

```
    name        joined
------------  ----------
Isla Chen     2026-01-28
Chloe Martin  2025-09-10
Jack O'Brien  2025-05-01
Mia Thompson  2025-02-14
```

The newest member comes first. Dates written year, month, day sort correctly, even as text.

## Try it

The café is printing a price list. In `query.sql`, show the `name` and `price`, in that order, of every item, **cheapest first**. Several items cost the same: put those ones in **alphabetical order by name**.

Press **Run** to see the results, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If the cheap items are right but some with the same price are out of order, sort by a second column too, after a comma.

## Check

The query's rows must be all 19 items' `name` and `price`, in exactly this order: price low to high, and items with the same price A to Z by name. `ORDER BY price, name` and `ORDER BY price ASC, name ASC` both pass.
