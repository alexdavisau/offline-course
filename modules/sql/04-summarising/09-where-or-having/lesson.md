+++
key = "where-or-having"
work_area = "answer"

[check]
type = "answer"
expected = "2"
match = "number"
hint = "WHERE runs first. Count only the trips of 8 km or more."
+++
# WHERE or HAVING

## Concept

A query with groups is worked out in a fixed order:

1. `FROM` picks the table;
2. `WHERE` drops **rows**;
3. `GROUP BY` forms the groups from the rows that are left;
4. `HAVING` drops **groups**, by testing their aggregates;
5. `SELECT` works out the columns, then `ORDER BY` and `LIMIT` run.

So a row that `WHERE` drops never counts towards any group. And `WHERE` can't test an aggregate such as `COUNT(*)`, because when it runs the groups don't exist yet. A test on an aggregate belongs in `HAVING`.

## Example

The `visits` table again:

| day | guest |
|---|---|
| Mon | Ann |
| Mon | Bob |
| Tue | Cal |
| Mon | Dee |
| Tue | Eddie |

- `GROUP BY day HAVING COUNT(*) >= 3` keeps only Mon, with 3.
- `WHERE guest <> 'Ann' GROUP BY day` gives Mon 2 and Tue 2: Ann's row was dropped before the groups were formed.

## Try it

Predict the result. Here's a table called `trips`:

| driver | km |
|---|---|
| Zed | 5 |
| Yul | 12 |
| Zed | 9 |
| Xan | 3 |
| Yul | 10 |
| Zed | 14 |
| Wil | 2 |
| Xan | 8 |

```sql
SELECT driver, COUNT(*)
FROM trips
WHERE km >= 8
GROUP BY driver
HAVING COUNT(*) >= 2;
```

What count appears on Zed's row?

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 2: only Zed's trips of 9 and 14 km pass the `WHERE`. 3 is the likely mistake, from counting all of Zed's trips.
