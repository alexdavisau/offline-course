+++
key = "join-result"
work_area = "answer"

[check]
type = "answer"
expected = "3"
match = "number"
hint = "start from the orders side and count the matches, one per order row."
+++
# What a join gives back

## Concept

A **join** puts two tables side by side. It lines up rows wherever the key matches, and gives back **one wider row per match**: the columns of both rows together.

A row with no match on the other side drops out of the result. (This kind of join is an **inner join**, and it's the only kind this course uses.)

So the number of rows a join gives back is the number of matches, not the size of either table.

## Example

A library joins `loans` to `members` on `member_no`. Loans 1 and 2 each match a member. Loans 3 and 4 have a `member_no` that's no longer in `members`, so they have no match.

![Loans 1 and 2 match a member and become two wider rows; loans 3 and 4 have no match and drop out.](assets/join-result.png)

| loan | member_no | match in members? |
|---|---|---|
| 1 | 7 | yes: Sam |
| 2 | 9 | yes: Jo |
| 3 | 5 | no |
| 4 | 8 | no |

The result has **2 rows**: loans 1 and 2, each with its member's details alongside. Four loans went in; only the matches come out.

## Try it

A sample from the café's `orders` table has three rows, with `customer_id` 3, 10 and 3. The `customers` table has four rows, with `customer_id` 1, 3, 10 and 11.

Join `orders` to `customers` on `customer_id`. How many rows come back?

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 3: each order matches one customer. 4 (the customers), 2 (the different customers) and 7 (both tables added) fail.
