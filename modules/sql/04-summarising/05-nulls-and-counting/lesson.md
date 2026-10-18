+++
key = "nulls-and-counting"
work_area = "answer"

[check]
type = "answer"
expected = "6"
match = "number"
hint = "AVG leaves the NULL rows out entirely, so divide by the number of points that exist."
+++
# Aggregates skip NULL

## Concept

Aggregates ignore missing values:

- `COUNT(*)` counts **rows**, whatever is in them;
- `COUNT(column)` counts only the rows where that column has a value, so NULLs aren't counted;
- `SUM`, `AVG`, `MIN` and `MAX` skip NULLs too. So `AVG` divides by the number of values, not the number of rows.

If every value is NULL, `COUNT(column)` gives 0, and `SUM` and `AVG` give NULL.

Skipping isn't the same as counting as zero. A NULL left out of an average changes the answer differently from a 0 put in.

## Example

A made-up table called `rates`:

| item | rating |
|---|---|
| x | 4 |
| y | NULL |
| z | 2 |

| Query | Result |
|---|---|
| `COUNT(*)` | 3 |
| `COUNT(rating)` | 2 |
| `SUM(rating)` | 6 |
| `AVG(rating)` | 3.0 |

The average is 6 divided by the **2** ratings that exist, not by the 3 rows.

## Try it

Predict the result. Here's a table called `scores`:

| player | points |
|---|---|
| Ava | 6 |
| Ben | NULL |
| Cat | 9 |
| Dan | NULL |
| Eve | 3 |

What does `SELECT AVG(points) FROM scores;` show?

Type the number (to one decimal place) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 6: 18 points over the 3 players who have a score. 3.6 is the likely mistake, from counting the NULLs as 0 and dividing by 5.
