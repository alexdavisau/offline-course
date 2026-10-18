+++
key = "what-is-a-table"
work_area = "answer"

[check]
type = "answer"
expected = "15"
match = "number"
hint = "the top line only names the columns. It isn't a row, so don't count its words."
+++
# What a table is

## Concept

A **database** keeps information in **tables**. A table is a grid, like a spreadsheet:

- each **row** is one thing: one customer, one item on a menu, one order;
- each **column** is one fact that every row has, such as a name or a price. Every column has a name;
- each box where a row meets a column holds one **value**: this customer's name, that item's price.

The line at the top of a table, the **header**, shows the column names. It isn't a row: it only tells you what each column holds.

So a table's size is its rows times its columns. A table of 4 rows and 2 columns holds 8 values.

## Example

A small table called `pets`:

| name | kind |
|---|---|
| Biscuit | dog |
| Pepper | cat |
| Mango | bird |

It has **3 rows** (Biscuit, Pepper and Mango) and **2 columns** (`name` and `kind`). That's 3 × 2 = **6 values**. The header, with `name` and `kind` in it, isn't counted: it isn't a pet.

## Try it

Predict the result. Here's a table called `snacks`:

| name | category | price |
|---|---|---|
| Scone | baked | 4.5 |
| Brownie | baked | 5 |
| Fruit cup | fresh | 6 |
| Lamington | baked | 4 |
| Cheese plate | fresh | 12 |

How many values does it hold?

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 15: 5 rows times 3 columns. 18 is the likely mistake, from counting the header as a row.
