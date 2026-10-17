+++
key = "what-is-a-table"
work_area = "answer"

[check]
type = "answer"
expected = "5"
match = "number"
hint = "the top line names the columns; it holds no menu item."
+++
# What a table is

## Concept

Most business data is kept in **tables**. A table is a grid:

- each **row** is one thing, such as one customer or one sale;
- each **column** is one kind of fact, recorded for every row, such as a name or a price.

The first line of a table is the **header**. It names the columns. It isn't a row of data, so it's never counted as one.

![Library loans table: the header names the four columns, and each line below it is one row, one loan.](assets/table-rows-columns.png)

## Example

A library keeps its loans in a table called `loans`:

| loan_id | member | book | due |
|---|---|---|---|
| 501 | Ada | Dune | 3 Nov |
| 502 | Ben | Emma | 5 Nov |
| 503 | Ada | Ulysses | 6 Nov |

It has **three rows** (three loans) and **four columns** (`loan_id`, `member`, `book`, `due`). The header names the columns, so it isn't counted as a row.

## Try it

Here's a sample from the café's menu table, `items`:

| item_id | name | category | price |
|---|---|---|---|
| 1 | Flat white | coffee | 5.00 |
| 2 | Long black | coffee | 4.50 |
| 7 | English breakfast | tea | 4.50 |
| 13 | Nan's banana bread | food | 6.50 |
| 18 | Blueberry muffin | food | 5.00 |

How many rows does it have?

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Hint

Count the menu items, not the lines on the screen.

## Check

The answer must be the number 5. 6 (header counted) and 4 (columns counted) fail.
