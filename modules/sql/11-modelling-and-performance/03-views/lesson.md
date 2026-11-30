+++
key = "views"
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
# Saving a query as a view

## Concept

A **view** is a `SELECT` saved in the database under a name. Once it's made, you can query it as if it were a table:

```sql
CREATE VIEW name AS
SELECT ...;
```

A view holds no rows of its own. Each time you query it, SQLite runs its `SELECT` again on the tables as they are now, so a new order shows up in the view straight away. A table filled with `INSERT ... SELECT` (from **Filling a table from a query**) is a copy instead, and goes out of date the moment the data changes.

Views are how a database hands out its common questions: write the joins and the grouping once, and everyone who needs daily takings asks the view, and gets the same answer.

`DROP VIEW name;` removes a view; the tables it reads are untouched.

## Example

A view of the menu's cold drinks, then a query on it:

```sql
CREATE VIEW cold_drinks AS
SELECT name, price FROM items
WHERE category = 'cold drinks';

SELECT * FROM cold_drinks WHERE price < 7;
```

`CREATE VIEW` prints nothing when it works; the `SELECT` shows the view's rows:

```
       name         price
------------------  -----
Fresh orange juice    6.5
Lemon lime bitters    6.0
```

## Try it

In `script.sql`, make a view called `daily_takings` with two columns: `day`, the date of each day with orders (from `date(ordered_at)`, as in **Picking out the date**), and `takings`, that day's total of `quantity * price` over its order lines. Then select everything from it.

Press **Run** to see the 14 days, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Write the `SELECT` on its own first, and Run it until it shows 14 rows. Then put `CREATE VIEW daily_takings AS` above it, and add `SELECT * FROM daily_takings;` below.

## Check

The check runs the whole file on a fresh copy of the café data, then looks at the database it left. `daily_takings` (any case) must be a view, not a table, with the columns `day` and `takings` in that order, and hold exactly one row per day: that day's date and its total of quantity times price. Rows in any order pass, and the `SELECT` from the view isn't checked. Mistakes, each with its own line: no view, or a table instead; the wrong columns; a wrong total; more or fewer rows than days; a statement with an error ("statement N failed: …").
