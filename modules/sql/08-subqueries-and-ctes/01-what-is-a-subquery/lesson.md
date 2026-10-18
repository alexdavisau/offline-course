+++
key = "what-is-a-subquery"
work_area = "answer"

[check]
type = "answer"
expected = "3"
match = "number"
hint = "the inner query runs first and gives one number, the average page count. Work that out, then count the books with more pages than it."
+++
# What a subquery is

## Concept

Some questions need an answer before they can be asked. "Which classes run longer than the average class?" needs the average first.

A **subquery** is a query inside another query, written in brackets:

```sql
SELECT name
FROM classes
WHERE minutes > (
  SELECT AVG(minutes) FROM classes
);
```

SQLite runs the inner query first. Its answer, here one number, takes the place of the brackets, as if you had typed that number in. Then the outer query runs with it.

So you never have to work out the average yourself, and the query stays right when the data changes.

## Example

A made-up table called `runs`:

| runner | km |
|---|---|
| Kai | 3 |
| Lena | 5 |
| Max | 10 |
| Nell | 6 |

This query runs in two steps:

```sql
SELECT runner
FROM runs
WHERE km > (SELECT AVG(km)
             FROM runs);
```

1. The inner query gives one number: (3 + 5 + 10 + 6) / 4 = 6.
2. The outer query becomes `WHERE km > 6`, and returns one row: Max. Nell's 6 isn't more than 6.

## Try it

Predict the result. Here's a table called `books`:

| title | pages |
|---|---|
| Tide Tables | 120 |
| The Long Road | 300 |
| Garden Year | 250 |
| Small Hours | 90 |
| North Wind | 340 |

How many rows does this query return?

```sql
SELECT title
FROM books
WHERE pages > (
  SELECT AVG(pages) FROM books
);
```

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 3 (number words such as "three" pass): the average is 220, and The Long Road, Garden Year and North Wind have more pages. 2 (the shorter books) and 5 (every book, as if there were no filter) fail, with the hint line.
