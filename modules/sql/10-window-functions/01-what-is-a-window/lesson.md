+++
key = "what-is-a-window"
work_area = "answer"

[check]
type = "answer"
expected = "4"
match = "number"
hint = "OVER keeps every row. The total is worked out over all the rows, then written beside each one, so nothing is folded away."
+++
# What a window function is

## Concept

`GROUP BY` folds rows together: one row per group, and the detail is gone. Sometimes you want both at once, each row **and** a figure worked out over other rows beside it: each sale with the day's total, or each runner with their place.

A **window function** does that. It looks at a set of rows, its **window**, works a figure out over them, and writes the figure on each row, keeping every row. `OVER` turns a function into a window function, and the brackets after it say which rows are in the window. Empty brackets mean all of them:

```sql
SELECT name, minutes,
  SUM(minutes) OVER () AS all_minutes
FROM classes;
```

Every class keeps its own row, and each row also shows the total of all the classes' minutes.

## Example

A made-up table called `runs`:

| runner | km |
|---|---|
| Kai | 3 |
| Lena | 5 |
| Max | 10 |

| Query | Rows | What they show |
|---|---|---|
| `SELECT SUM(km) FROM runs;` | 1 | 18 |
| `SELECT runner, km, SUM(km) OVER () AS total FROM runs;` | 3 | Kai 3 18, Lena 5 18, Max 10 18 |

## Try it

Predict the result. A table called `scores`:

| player | points |
|---|---|
| Ari | 10 |
| Bo | 15 |
| Cy | 5 |
| Di | 20 |

How many rows does this query return?

```sql
SELECT player, points,
  MAX(points) OVER () AS best
FROM scores;
```

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 4 (number words such as "four" pass): a window function keeps every row, and each shows `best` as 20. 1 (as if it were `SELECT MAX(points) FROM scores`) and 20 (the best score, not the number of rows) fail, with the hint line.
