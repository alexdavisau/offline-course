+++
key = "what-is-a-transaction"
work_area = "answer"

[check]
type = "answer"
expected = "5"
match = "number"
hint = "ROLLBACK undoes every change since BEGIN, as if none of them had happened. Count the rows the table had before BEGIN."
+++
# What a transaction is

## Concept

Some changes only make sense together. Moving $50 between two bank accounts is two `UPDATE` statements: take 50 from one, add 50 to the other. If the first runs and the second fails, $50 has vanished.

A **transaction** groups statements so they happen all together, or not at all:

```sql
BEGIN;
UPDATE accounts SET balance = balance - 50 WHERE id = 1;
UPDATE accounts SET balance = balance + 50 WHERE id = 2;
COMMIT;
```

- `BEGIN` starts the transaction.
- `COMMIT` keeps every change since `BEGIN`, all at once.
- `ROLLBACK` throws every change since `BEGIN` away, as if none of them had happened.

Until `COMMIT`, nobody else sees the changes. Without a `BEGIN`, SQLite treats each statement as a little transaction of its own, committed as soon as it finishes.

## Example

A table `tickets` with 4 rows:

```sql
BEGIN;
INSERT INTO tickets (seat) VALUES ('C1');
DELETE FROM tickets WHERE seat = 'A1';
COMMIT;
```

`COMMIT` keeps both changes: one row in, one row out, so `tickets` still has 4 rows, but a different 4. With `ROLLBACK` in place of `COMMIT`, it would have the original 4.

## Try it

Predict the result. A table called `seats` has 5 rows, two of them in row `A`. These statements run:

```sql
BEGIN;
DELETE FROM seats WHERE row_letter = 'A';
INSERT INTO seats (row_letter, seat_no)
VALUES ('D', 1), ('D', 2), ('D', 3);
ROLLBACK;
SELECT COUNT(*) FROM seats;
```

How many rows does the `SELECT COUNT(*)` find?

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 5 (number words such as "five" pass): `ROLLBACK` undoes the `DELETE` and the `INSERT`. 6 (5 − 2 + 3, as if it had been `COMMIT`), 3 (only the `DELETE` counted) and 8 (only the `INSERT` counted) fail, with the hint line.
