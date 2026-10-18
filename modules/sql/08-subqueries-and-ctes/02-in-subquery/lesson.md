+++
key = "in-subquery"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
column_order = "any"
columns = ["customer_id", "name"]
expected = [
  [1, "Mia Thompson"],
  [2, "Oliver Nguyen"],
  [3, "Sam Lee"],
  [4, "Aisha Rahman"],
  [6, "Priya Natarajan"],
  [8, "Grace Kim"],
  [11, "Chloe Martin"],
  [12, "Ethan Brown"],
  [14, "Leo Fischer"],
  [15, "Ruby Walker"],
  [16, "Hamish Campbell"],
  [17, "Isla Chen"],
  [18, "Mateo Garcia"],
  [19, "Hana Sato"],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# A list that comes from a query

## Concept

In **Validity: values outside an allowed list** you typed the list for `IN` yourself. The list can also come from a subquery that returns one column:

```sql
SELECT title
FROM books
WHERE book_id IN (
  SELECT book_id
  FROM loans
  WHERE returned IS NULL
);
```

The inner query lists the books out on loan right now. The outer query keeps each book whose `book_id` is anywhere in that list.

A book on the list three times is still returned once: `IN` only asks "is it there?". The subquery's one column must hold the same kind of value as the column in front of `IN`, here a book's key.

## Example

The menu items that walk-ins have ordered:

```sql
SELECT item_id, name
FROM items
WHERE item_id IN (
  SELECT item_id
  FROM orders
  WHERE customer_id IS NULL
);
```

Press **Run** to try queries like this one. Output:

```
item_id         name
-------  ------------------
      1  Flat white
      4  Latte
      7  English breakfast
      8  Peppermint tea
     13  Nan's banana bread
     16  Bacon and egg roll
     18  Blueberry muffin
```

## Try it

In `query.sql`, show the `customer_id` and `name` of every customer who has ever paid cash, each customer once.

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If you joined `customers` to `orders`, a customer comes back once per cash order: that's fan-out, from **Why joins can multiply rows**. `IN` with a subquery keeps each customer once. And `paid_by` is stored in lower case.

## Check

The query's rows must be the 14 customers with at least one cash order (ids 1, 2, 3, 4, 6, 8, 11, 12, 14, 15, 16, 17, 18 and 19), in any row order and either column order, with the columns named `customer_id` and `name`. `IN (SELECT customer_id FROM orders WHERE paid_by = 'cash')`, a join with `SELECT DISTINCT`, `EXISTS`, any keyword case and a missing `;` pass. Mistakes: a join without `DISTINCT` (19 rows: each customer once per cash order), `paid_by = 'Cash'` (0 rows), and `NOT IN` (0 rows: one cash order is a walk-in, and its NULL `customer_id` is in the list).
