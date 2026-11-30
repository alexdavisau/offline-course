+++
key = "ddl-and-dml"
work_area = "answer"

[check]
type = "answer"
expected = "2"
match = "number"
hint = "count only the statements that make, remove or reshape a table. Adding, changing or removing rows changes the data, not the shape, and SELECT changes nothing."
+++
# Reading, changing data, changing shape

## Concept

Every statement so far has been a `SELECT`: it reads, and the database is the same afterwards. SQL has two other kinds of statement, and both change something.

- **DDL** (data definition language) changes the database's **shape**: which tables there are, and which columns they have. `CREATE TABLE` makes a table, `DROP TABLE` removes one, and `ALTER TABLE` changes one.
- **DML** (data manipulation language) changes the **rows** inside the tables. `INSERT` adds rows, `UPDATE` changes values in rows that are already there, and `DELETE` removes rows.

A shape change is rarer and bigger: every query that uses the table depends on it. A row change happens all day long, every time a sale goes through.

In this course you can't break anything. Every **Run** and every **Check** starts again from a fresh copy of the café's data.

## Example

A gym's database, and what each statement does:

| Statement | Kind |
|---|---|
| `CREATE TABLE classes (…);` | DDL: a new table |
| `INSERT INTO classes …;` | DML: a new row |
| `SELECT name FROM classes;` | neither: it only reads |
| `UPDATE classes SET minutes = 45 …;` | DML: a changed value |
| `ALTER TABLE classes ADD COLUMN room TEXT;` | DDL: a new column |

## Try it

Predict the result. A library runs these six statements:

```sql
CREATE TABLE loans (loan_id INTEGER PRIMARY KEY, title TEXT);
INSERT INTO loans (title) VALUES ('North Wind');
SELECT title FROM loans;
UPDATE loans SET title = 'South Wind' WHERE loan_id = 1;
DROP TABLE old_loans;
DELETE FROM loans WHERE loan_id = 1;
```

How many of them are DDL, changing the shape of the database?

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 2 (number words such as "two" pass): `CREATE TABLE` and `DROP TABLE`. 3 (the DML statements, or counting `SELECT` as DDL), 5 (every statement that changes something) and 6 fail, with the hint line.
