+++
key = "constraints"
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
# Rules a table enforces: constraints

## Concept

A type says what kind of value a column holds. A **constraint** is a rule the table enforces on every row, so bad data is refused at the door instead of found later by a data quality rule. You write it after the column's type:

- `NOT NULL`: the column must always have a value.
- `UNIQUE`: no two rows may have the same value in this column.
- `CHECK (…)`: a condition, like a `WHERE`, that every row must pass.

```sql
CREATE TABLE members (
  member_id INTEGER PRIMARY KEY,
  name      TEXT NOT NULL,
  card_no   TEXT UNIQUE,
  age       INTEGER CHECK (age >= 16)
);
```

A statement that would break a rule fails with an error, and changes nothing. A column can have several constraints: `TEXT NOT NULL UNIQUE`.

## Example

The `members` table above, then a row with no name:

```sql
INSERT INTO members (name, card_no, age)
VALUES (NULL, 'G-17', 30);
```

Press **Run** to try statements like these. SQLite refuses the row:

```
Error in statement 2: NOT NULL constraint failed: members.name
```

## Try it

In `script.sql`, make a table called `staff` for the café's staff, with these columns and rules:

| Column | Type | Rule |
|---|---|---|
| `staff_id` | `INTEGER PRIMARY KEY` | |
| `name` | `TEXT` | every staff member has a name |
| `email` | `TEXT` | no two staff share an email |
| `hourly_rate` | `REAL` | always more than 0 |

Press **Run** to check it works, then press **Check**. To see a rule at work, add an `INSERT` that breaks it and press **Run**; take it out again before you press **Check**. Press **Reset** to go back to the starting file.

## Hint

Each rule is one constraint after the column's type: `NOT NULL` for "always has a value", `UNIQUE` for "no two the same", and `CHECK (…)` with a condition for "more than 0".

## Check

The check runs the whole file on a fresh copy of the café data, then tests the `staff` table it left by trying rows, each undone afterwards. It must take a good row and two rows with different emails (the check's rows use ids from 91 and their own emails, so a good test row of your own left in the file doesn't clash), and it must refuse: a row with no name, two rows with the same email, an `hourly_rate` of 0, and one of -5. So the rules pass however they're written: `CHECK (hourly_rate > 0)`, `CHECK (0 < hourly_rate)`, a table-level `CHECK` after the columns, `UNIQUE` as a table rule, or extra rules the check doesn't try (such as `NOT NULL` on `email`). The column names must be the ones given. Mistakes, each with its own line: no table; a rule missing; `CHECK (hourly_rate >= 0)` (0 gets in); a statement with an error, including a test `INSERT` left in that breaks a rule ("statement N failed: …").
