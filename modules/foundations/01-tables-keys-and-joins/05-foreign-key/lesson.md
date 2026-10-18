+++
key = "foreign-key"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)(in\s+|they\s+live\s+in\s+)?["'“]?glebe["'”]?(,?\s*nsw)?(\s*\(customer(_id)?\s+10\))?'''
match = "regex"
hint = "find the row in customers whose customer_id is 10, and read across."
+++
# Foreign keys

## Concept

A **foreign key** is a column that holds the primary key of a row in **another** table.

It's how tables point at each other. Take the value in the foreign key, find the row with that primary key in the other table, and you land on the matching row.

So a table doesn't need to repeat everything about a customer on every order. It stores the customer's key, and the rest is one step away.

## Example

A library has `members` (primary key `member_no`) and `loans`. Each loan has a `member_no` column too: that's a foreign key, pointing at `members`.

Loan 90 has `member_no` 7. In `members`, the row with `member_no` 7 is Sam Lee, so Sam Lee borrowed that book.

## Try it

A sample from the café's `customers` table (the same rows as last lesson):

| customer_id | name | suburb | email |
|---|---|---|---|
| 1 | Mia Thompson | Newtown | mia.t@example.com |
| 3 | Sam Lee | Marrickville | sam.lee@example.com |
| 10 | Sam Lee | Glebe | samlee88@example.net |
| 11 | Chloe Martin | Newtown | |

Order 7002 points at the customer whose `customer_id` is 10.

Which suburb does the customer who placed order 7002 live in? Type the suburb.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be Glebe, ignoring capitals (also accepted: in Glebe, Glebe NSW). Marrickville (the other Sam Lee), Sam Lee and 10 fail.
