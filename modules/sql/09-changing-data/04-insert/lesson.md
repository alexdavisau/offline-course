+++
key = "insert"
work_area = "editor"
editable = ["script.sql"]

[check]
type = "python"
script = "check.py"
args = ["q1"]
timeout_secs = 15

[run]
sql = "script.sql"
seed = "../../_data/cafe.sql"
+++
# Adding rows with INSERT

## Concept

`INSERT INTO` adds rows to a table. Name the table, list the columns you're filling in brackets, then give the values after `VALUES`, in the same order:

```sql
INSERT INTO classes (name, minutes, price)
VALUES ('Spin', 45, 18.0),
       ('Yoga', 60, 20.0);
```

Each bracket after `VALUES` is one new row, and a comma separates the rows. Text goes in single quotes, as in a `WHERE`; numbers don't.

The key column, `class_id`, isn't in the list, so SQLite gives each new row the next free number. A column you leave out of the list gets NULL, unless a rule (from **Rules a table enforces: constraints**) refuses that.

Always list the columns. `INSERT INTO classes VALUES (…)` without a list also works, but then you must give every column in the table's own order, and it breaks if a column is added later.

## Example

The café's `customers` table gains a new customer:

```sql
INSERT INTO customers (name, suburb, joined)
VALUES ('Kiri Walsh', 'Annandale', '2026-03-16');
SELECT customer_id, name, email
FROM customers
WHERE name = 'Kiri Walsh';
```

Press **Run** to try statements like these. The new row got the next number, and an email of NULL:

```
customer_id     name     email
-----------  ----------  -----
         21  Kiri Walsh  NULL
```

## Try it

The café is adding two things to its menu. In `script.sql`, add them to `items`:

| name | category | price |
|---|---|---|
| Iced tea | cold drinks | 5.50 |
| Lamington | food | 4.50 |

Let SQLite number them. Add a `SELECT` after your `INSERT` to see the new rows, press **Run**, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

One `INSERT INTO items (name, category, price) VALUES …` can add both rows: one bracket per row, with a comma between them. The categories are in lower case, like the rest of the menu.

## Check

The check runs the whole file on a fresh copy of the café data, then reads `items`. The 19 items it started with must be unchanged, and there must be exactly two more: Iced tea, cold drinks, 5.5 and Lamington, food, 4.5 (`5.50` and `5.5` are the same number). One `INSERT` with two rows, two `INSERT` statements, any item numbers above 19 (`20` and `21`, or none), no column list (`VALUES (NULL, 'Iced tea', 'cold drinks', 5.5)`), and any extra `SELECT` pass. Mistakes: a row added twice or a third row (too many), a misspelt name or category, `'Cold drinks'` in capitals, a price in cents (`550`), a statement with an error (an item number already used fails with "UNIQUE constraint failed"), and changing an existing item.
