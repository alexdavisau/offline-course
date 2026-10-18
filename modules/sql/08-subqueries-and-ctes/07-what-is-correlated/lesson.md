+++
key = "what-is-correlated"
work_area = "answer"

[check]
type = "answer"
expected = "1"
match = "number"
hint = "run the inner query once for each member, with that member's id in it. Count the members for whom it finds no loan."
+++
# What a correlated subquery is

## Concept

Every subquery so far ran once, and its answer served every row. A **correlated** subquery uses a column of the outer query's row, so it is run again for each outer row, with that row's values.

```sql
SELECT c.name,
  (SELECT COUNT(*)
   FROM bookings AS b
   WHERE b.class_id = c.class_id)
  AS booked
FROM classes AS c;
```

`c.class_id` belongs to the outer row. For each class, the inner query counts only that class's bookings.

Correlated subqueries often sit inside `EXISTS (…)`, which is true when the inner query returns at least one row. `NOT EXISTS (…)` is true when it returns none. The next lesson puts both to work.

## Example

For a class with `class_id` 7, the inner query becomes:

```sql
SELECT COUNT(*) FROM bookings AS b
WHERE b.class_id = 7;
```

For the class after it, the 7 changes to that class's id. Each class gets its own count, from its own run.

## Try it

Predict the result. Here's a table called `members`:

| member_id | name |
|---|---|
| 1 | Ava |
| 2 | Ben |
| 3 | Cleo |
| 4 | Dev |

and a table called `loans`:

| loan_id | member_id |
|---|---|
| 1 | 1 |
| 2 | 1 |
| 3 | 3 |
| 4 | 4 |

How many rows does this query return?

```sql
SELECT m.name
FROM members AS m
WHERE NOT EXISTS (
  SELECT 1 FROM loans AS l
  WHERE l.member_id = m.member_id
);
```

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 1 (number words such as "one" pass): only Ben has no loan. 3 (reading it as `EXISTS`, the members who do have a loan) and 0 (as if the inner query weren't tied to each member, so it always finds a loan) fail, with the hint line.
