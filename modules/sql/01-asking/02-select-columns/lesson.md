+++
key = "select-columns"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
expected = [
  ["Mia Thompson", "2025-02-14"],
  ["Oliver Nguyen", "2025-03-03"],
  ["Sam Lee", "2025-03-21"],
  ["Aisha Rahman", "2025-04-09"],
  ["Jack O'Brien", "2025-05-01"],
  ["Priya Natarajan", "2025-05-27"],
  ["Lucas Rossi", "2025-06-18"],
  ["Grace Kim", "2025-07-07"],
  ["Noah Williams", "2025-07-30"],
  ["Sam Lee", "2025-08-22"],
  ["Chloe Martin", "2025-09-10"],
  ["Ethan Brown", "2025-10-02"],
  ["Zara Ali", "2025-10-29"],
  ["Leo Fischer", "2025-11-15"],
  ["Ruby Walker", "2025-12-06"],
  ["Hamish Campbell", "2026-01-12"],
  ["Isla Chen", "2026-01-28"],
  ["Mateo Garcia", "2026-02-09"],
  ["Hana Sato", "2026-02-23"],
  ["Tom Davies", "2026-03-01"],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Choosing columns with SELECT

## Concept

**SQL** is the language for asking a database questions. A question written in SQL is called a **query**. The simplest query picks some columns from one table:

```sql
SELECT name, price
FROM items;
```

Read it as "show the `name` and `price` columns from the `items` table".

- `SELECT` is followed by the columns you want, with a comma between each one.
- `FROM` is followed by the table's name.
- The columns come out in the order you list them.
- You get every row of the table back.
- The `;` marks the end of the query.

SQL doesn't mind capitals in its own words: `select` works as well as `SELECT`. Capitals are just the usual way to write them, so they stand out from the names. Spaces and new lines don't matter either, so you can spread a query over several lines to make it easier to read.

A line starting with `--` is a **comment**: a note for people, which the database skips.

## The café's data

All the SQL lessons use the database of a small café. It has four tables. These three are used first; `addresses` arrives in **Joins**.

| Table | One row per | Columns |
|---|---|---|
| `customers` | customer with a loyalty card | `customer_id`, `name`, `suburb`, `email`, `joined` |
| `items` | thing on the menu | `item_id`, `name`, `category`, `price` |
| `orders` | line on a docket | `order_id`, `customer_id`, `item_id`, `quantity`, `ordered_at`, `paid_by` |

## Example

```sql
SELECT name, category
FROM items;
```

Output (the first five of 19 rows):

```
          name             category
------------------------  -----------
Flat white                coffee
Long black                coffee
Cappuccino                coffee
Latte                     coffee
Mocha                     coffee
```

Copy it into `query.sql` and press **Run** to see every row for yourself. The first line of the output holds the column names, and the dashes underline them.

## Try it

In `query.sql`, write a query that shows each customer's `name` and the date they `joined`, in that order, from the `customers` table.

Press **Run** to see the results, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

The table is `customers`, with an `s`. If **Run** says *no such column*, compare your spelling with the column list above.

## Check

The query's rows must be every customer's `name` and `joined`, in that column order: 20 rows, in any row order. Capitals, spacing and a missing `;` don't matter.
