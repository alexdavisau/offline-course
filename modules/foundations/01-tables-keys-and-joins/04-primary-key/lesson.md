+++
key = "primary-key"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)(the\s+)?[`"']?(customers\.)?(customer[\s_-]?)?id[`"']?(\s+column)?'''
match = "regex"
hint = "look for the column with no repeats and no blanks."
+++
# Primary keys

## Concept

A **primary key** is a column that identifies exactly one row. To do that, it must be:

- **different on every row**, so no two rows share a value;
- **never blank**, so every row can be found.

Sometimes it takes two columns together to be unique; that's still one key.

Good keys are boring ids made up for the purpose. Names make poor keys, because two people can share a name. Emails make poor keys too: people change them, and some rows have none.

## Example

A library's `members` table:

| member_no | name | email |
|---|---|---|
| 7 | Ada Park | parks@example.com |
| 8 | Ben Park | parks@example.com |
| 9 | Jo Lee | |

Ada and Ben share a family email, so `email` repeats. Jo has no email at all. A name could repeat any day, too. `member_no` is different on every row and never blank: it's the primary key.

## Try it

A sample from the café's `customers` table:

| customer_id | name | suburb | email |
|---|---|---|---|
| 1 | Mia Thompson | Newtown | mia.t@example.com |
| 3 | Sam Lee | Marrickville | sam.lee@example.com |
| 10 | Sam Lee | Glebe | samlee88@example.net |
| 11 | Chloe Martin | Newtown | |

Which column is the best primary key? Type the column name.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be `customer_id` (also accepted: customer id, Customer ID, customers.customer_id, id). Name, suburb and email fail.
