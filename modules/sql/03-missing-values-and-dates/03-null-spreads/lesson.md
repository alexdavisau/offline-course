+++
key = "null-spreads"
work_area = "answer"

[check]
type = "answer"
expected = "3"
match = "number"
hint = "a row gives a number only when both of its values are there."
+++
# NULL spreads

## Concept

What is an unknown number plus 5? Still unknown. So when any value in a calculation is NULL, the answer is NULL too:

- `NULL + 5` is NULL;
- `NULL * 0` is NULL, even though anything times 0 is 0;
- a function given NULL, such as `UPPER(NULL)` or `ROUND(NULL)`, gives NULL back.

This is how one missing value can blank out a whole result. A column worked out from two columns is NULL on every row where either of them is NULL.

Joining pieces of text works the same way, as a later lesson in this chapter shows.

## Example

A made-up table called `deliveries`:

| driver | boxes | returns |
|---|---|---|
| Ana | 10 | 2 |
| Bo | 8 | NULL |
| Cy | 12 | 3 |
| Di | NULL | 1 |

`SELECT driver, boxes - returns FROM deliveries;` gives:

| driver | boxes - returns |
|---|---|
| Ana | 8 |
| Bo | NULL |
| Cy | 9 |
| Di | NULL |

Bo's returns and Di's boxes are unknown, so their answers are unknown too.

## Try it

Predict the result. Here's a table called `jars`:

| shelf | full | broken |
|---|---|---|
| A | 6 | 1 |
| B | 4 | NULL |
| C | NULL | 2 |
| D | 9 | 0 |
| E | 3 | 3 |

The query is `SELECT shelf, full + broken FROM jars;`. On how many rows is the new column a number, not NULL?

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 3: shelves A (7), D (9) and E (6). Shelf D's 0 is a real value, not a NULL. 5 is the likely mistake, from treating NULL as 0.
