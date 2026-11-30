+++
key = "row-number"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
column_order = "any"
columns = ["name", "price", "position"]
expected = [
  ["Avocado toast", 16.0, 1],
  ["Bacon and egg roll", 12.5, 2],
  ["Ham and cheese croissant", 8.5, 3],
  ["Almond croissant", 7.0, 4],
  ["Nan's banana bread", 6.5, 5],
  ["Blueberry muffin", 5.0, 6],
]

[run]
sql = "query.sql"
seed = "../../_data/cafe.sql"
+++
# Numbering rows with ROW_NUMBER

## Concept

`ROW_NUMBER()` numbers the rows 1, 2, 3, … in an order you choose. The order goes inside the `OVER` brackets, written like an `ORDER BY`:

```sql
SELECT name, minutes,
  ROW_NUMBER() OVER (ORDER BY minutes DESC) AS longest
FROM classes;
```

The longest class gets 1, the next 2, and so on. The numbering order is separate from the order the rows are shown in: add an `ORDER BY` at the end of the query too if you want them listed that way.

`ROW_NUMBER` always counts up by one, so when two rows tie, it still gives them different numbers, and which gets which isn't fixed. Use it where the order has no ties, or where any order of the tied rows is fine.

The `WHERE` runs first, so only the rows it keeps are numbered.

## Example

The Newtown customers, numbered by when they joined:

```sql
SELECT name, joined,
  ROW_NUMBER() OVER (ORDER BY joined) AS n
FROM customers
WHERE suburb = 'Newtown';
```

Press **Run** to try queries like this one. Output:

```
    name        joined    n
------------  ----------  -
Mia Thompson  2025-02-14  1
Jack O'Brien  2025-05-01  2
Chloe Martin  2025-09-10  3
Isla Chen     2026-01-28  4
```

## Try it

In `query.sql`, show the `name` and `price` of every item in the `food` category, with a `position` column numbering them from the **dearest** (1) to the cheapest. No two food items share a price.

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

"Dearest first" is a descending order: `DESC` inside the `OVER` brackets. If the cheapest item gets 1, the `DESC` is missing.

## Check

The rows must be the six food items with their positions (Avocado toast 16.0 1, Bacon and egg roll 12.5 2, Ham and cheese croissant 8.5 3, Almond croissant 7.0 4, Nan's banana bread 6.5 5, Blueberry muffin 5.0 6), in any row order and any column order, with the columns named `name`, `price` and `position`. An `ORDER BY` at the end, `RANK()` (no food prices tie, so it gives the same numbers) and any keyword case pass. Mistakes: no `DESC` (the cheapest gets 1), no `WHERE` (all 19 items), and numbering by `name`.
