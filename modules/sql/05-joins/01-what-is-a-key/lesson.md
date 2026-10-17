+++
key = "what-is-a-key"
work_area = "answer"

[check]
type = "answer"
expected = "14"
match = "number"
hint = "start with the customer in Camperdown, then find the order whose customer_id points at that customer."
+++
# What a key is

## Concept

So far every query has read one table. Real questions often need two: who placed this order? To connect tables, each row needs a value that names it.

- A **primary key** is a column that gives every row its own value. In a library's `members` table, `member_id` is the key: no two members share one.
- A **foreign key** is a column in another table that holds those values. A `loans` table has its own `loan_id`, plus a `member_id` column that says "this loan belongs to that member".

To connect a row to its partner, follow the value: read the foreign key, then find the row whose primary key is the same number.

## Example

Three rows from the café's `orders` table (only the key columns):

| order_id | customer_id | item_id |
|---|---|---|
| 11 | 3 | 8 |
| 17 | 1 | 18 |
| 34 | 2 | 1 |

And three rows from `customers`:

| customer_id | name | suburb |
|---|---|---|
| 1 | Mia Thompson | Newtown |
| 2 | Oliver Nguyen | Glebe |
| 3 | Sam Lee | Marrickville |

Who placed order 34? Its `customer_id` is 2, so look for 2 in the `customer_id` column of `customers`: Oliver Nguyen, of Glebe. In `orders`, `customer_id` is a foreign key; in `customers` it's the primary key. (`item_id` works the same way, pointing at the `items` table.)

## Try it

Predict the result. Here are three more customers:

| customer_id | name | suburb |
|---|---|---|
| 4 | Aisha Rahman | Enmore |
| 7 | Lucas Rossi | Camperdown |
| 13 | Zara Ali | Enmore |

And three orders:

| order_id | customer_id |
|---|---|
| 33 | 4 |
| 14 | 7 |
| 45 | 13 |

Which `order_id` belongs to the customer who lives in Camperdown? Type the order's number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 14 (number words such as "fourteen" pass). Lucas Rossi, customer 7, lives in Camperdown, and order 14 has `customer_id` 7. Typing 7 (the customer's key, not the order's) fails, as do 33 and 45 (other customers' orders).
