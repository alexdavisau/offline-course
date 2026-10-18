+++
key = "one-to-many"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)(the\s+)?[`"']?orders?[`"']?(\s+table)?'''
match = "regex"
hint = "which table has many rows that point back to the same customer?"
+++
# One-to-many links

## Concept

Most links between tables are **one-to-many**: one row on one side matches many rows on the other.

The foreign key always sits on the **"many" side**. A single cell holds a single value, so the "one" side can't list all its matches. Instead, each row on the "many" side holds the key of its one match.

## Example

At a gym, one member books many classes. The `bookings` table holds a `member_id` column, so each booking points at its one member.

`bookings` is the "many" side, so it holds the foreign key. The `members` table couldn't hold a member's bookings: one cell can't hold ten booking ids.

## Try it

At the café, one customer can place many orders, and each order is placed by one customer.

Which table holds the foreign key: `customers` or `orders`? Type the table name.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be `orders` (also accepted: order, the orders table). Customers fails.
