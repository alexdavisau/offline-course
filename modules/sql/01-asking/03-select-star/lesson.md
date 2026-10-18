+++
key = "select-star"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
expected = [
  [1, "Flat white", "coffee", 5],
  [2, "Long black", "coffee", 4.5],
  [3, "Cappuccino", "coffee", 5],
  [4, "Latte", "coffee", 5],
  [5, "Mocha", "coffee", 5.5],
  [6, "Piccolo", "coffee", 4],
  [7, "English breakfast", "tea", 4.5],
  [8, "Peppermint tea", "tea", 4.5],
  [9, "Chai latte", "tea", 5.5],
  [10, "Iced coffee", "cold drinks", 7],
  [11, "Fresh orange juice", "cold drinks", 6.5],
  [12, "Lemon lime bitters", "cold drinks", 6],
  [13, "Nan's banana bread", "food", 6.5],
  [14, "Ham and cheese croissant", "food", 8.5],
  [15, "Avocado toast", "food", 16],
  [16, "Bacon and egg roll", "food", 12.5],
  [17, "Almond croissant", "food", 7],
  [18, "Blueberry muffin", "food", 5],
  [19, "Matcha latte", "tea", 6],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Every column with SELECT *

## Concept

To see every column of a table, you don't have to list them all. Write `*` (a star) instead of the column names:

```sql
SELECT *
FROM orders;
```

`*` means "all the columns", in the order the table keeps them. It's handy for a first look at a table you don't know yet.

## Example

```sql
SELECT *
FROM customers;
```

Output (the first four of 20 rows):

```
customer_id       name           suburb               email              joined
-----------  ---------------  ------------  -------------------------  ----------
          1  Mia Thompson     Newtown       mia.t@example.com          2025-02-14
          2  Oliver Nguyen    Glebe         oliver.nguyen@example.net  2025-03-03
          3  Sam Lee          Marrickville  sam.lee@example.com        2025-03-21
          4  Aisha Rahman     Enmore        NULL                       2025-04-09
```

Aisha's email shows as `NULL`. **NULL** means no value was recorded there: the café doesn't have her email. Chapter 3, *Missing values and dates*, shows how to work with it.

Press **Run** with it in `query.sql` to see all 20 customers.

## Try it

In `query.sql`, write a query that shows every column of every row in the `items` table.

Press **Run** to see the results, then press **Check**. Press **Reset** to go back to the starting file.

## Check

The query's rows must be the whole `items` table: 19 rows of `item_id`, `name`, `category` and `price`, in that column order and any row order. Listing all four columns by name passes too.
