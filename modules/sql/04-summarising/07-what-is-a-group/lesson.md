+++
key = "what-is-a-group"
work_area = "answer"

[check]
type = "answer"
expected = "4"
match = "number"
hint = "count the different members, not the loans."
+++
# What a group is

## Concept

Often you want one summary **for each** kind of thing: the orders on each day, the customers in each suburb.

**Grouping** does this in two steps:

1. it sorts the rows into **groups**, putting rows with the same value in a column together;
2. it works out the aggregate once for each group.

The result has **one row per group**. So its size is the number of different values in that column, not the number of rows in the table.

A NULL counts as a value here: all the rows with NULL form one group of their own.

## Example

A made-up table called `visits`:

| day | guest |
|---|---|
| Mon | Ann |
| Mon | Bob |
| Tue | Cal |
| Mon | Dee |
| Tue | Eddie |

`SELECT day, COUNT(*) FROM visits GROUP BY day;` gives:

| day | COUNT(*) |
|---|---|
| Mon | 3 |
| Tue | 2 |

Five rows went in; there are two different days, so two rows come out.

## Try it

Predict the result. Here's a table called `loans`:

| member | days |
|---|---|
| Zoe | 5 |
| Yan | 12 |
| Zoe | 9 |
| Xia | 3 |
| Yan | 10 |
| Zoe | 14 |
| Wes | 2 |
| Xia | 8 |

How many rows does `SELECT member, COUNT(*) FROM loans GROUP BY member;` return?

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 4: Wes, Xia, Yan and Zoe. 8 is the likely mistake, from counting the table's rows.
