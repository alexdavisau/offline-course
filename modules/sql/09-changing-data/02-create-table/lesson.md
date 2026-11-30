+++
key = "create-table"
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
# Making a table with CREATE TABLE

## Concept

`CREATE TABLE` makes a new, empty table. You name the table, then list its columns in brackets, each with a name and a **type**, separated by commas:

```sql
CREATE TABLE classes (
  class_id INTEGER PRIMARY KEY,
  name     TEXT,
  minutes  INTEGER,
  price    REAL
);
```

SQLite's three everyday types:

- `INTEGER`: whole numbers, such as a count or an id.
- `REAL`: numbers with a decimal point, such as dollars and cents.
- `TEXT`: words, and anything that looks like a number but isn't one you'd do sums with, such as a phone number or a postcode. Text keeps a leading zero; a number drops it.

`INTEGER PRIMARY KEY` makes that column the table's key (from **What a key is**): every row gets its own value, and SQLite fills it in with the next number if you leave it out.

## Example

A new table for a gym's trainers, then a look at the columns it has. `pragma_table_info('trainers')` lists a table's columns, one row each:

```sql
CREATE TABLE trainers (
  trainer_id  INTEGER PRIMARY KEY,
  name        TEXT,
  hourly_rate REAL
);
SELECT name, type FROM pragma_table_info('trainers');
```

Press **Run** to try statements like these. `CREATE TABLE` prints nothing when it works (an error prints a line starting `Error in statement`), so the `SELECT` shows what was made:

```
   name       type
-----------  -------
trainer_id   INTEGER
name         TEXT
hourly_rate  REAL
```

## Try it

The café wants to keep track of its suppliers. In `script.sql`, make a table called `suppliers` with these four columns:

| Column | Holds |
|---|---|
| `supplier_id` | the key: a whole number for each supplier |
| `name` | the supplier's name |
| `phone` | a phone number such as `0298765432` |
| `delivery_fee` | dollars and cents, such as `12.50` |

Choose each column's type from the three above. Press **Run** to see what you made, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

A phone number starts with 0, and nobody adds phone numbers up: it's text. Dollars and cents need a decimal point.

## Check

The check runs the whole file on a fresh copy of the café data, then looks at the database it left. There must be a table named `suppliers` (any case) with exactly the columns `supplier_id`, `name`, `phone` and `delivery_fee`, in any order, with `supplier_id` an `INTEGER PRIMARY KEY`, `name` and `phone` `TEXT`, and `delivery_fee` `REAL` (type names in any case). Extra statements, such as the `SELECT` from `pragma_table_info`, pass. Mistakes, each with its own line: no table, or a misspelt one; a missing or extra column; no key, or a key that isn't `INTEGER`; `phone` as `INTEGER` ("a phone number is text"); `delivery_fee` as `INTEGER` or `TEXT`; a statement with an error ("statement N failed: …").
