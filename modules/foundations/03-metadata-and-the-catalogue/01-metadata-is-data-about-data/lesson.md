+++
key = "metadata-is-data-about-data"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)(option\s+)?\(?b\)?'''
match = "regex"
hint = "metadata describes the table; it isn't one of the values inside it."
+++
# Metadata: data about data

## Concept

**Data** is the content: the values in the rows. **Metadata** is data *about* that content: what a column is called, what type it holds, what it means, when the table last loaded, and who owns it.

You need both. A value with no metadata is hard to use safely: is 42 a number of dollars, minutes or members? And metadata with no data is a label on an empty box.

## Example

A library's `loans` table.

- "*Emma* was borrowed on 3 May" is **data**: it's one row of the table.
- "`borrowed_on` is a date, filled in at the front desk" is **metadata**: it describes a column, not any one loan.

## Try it

Which of these is metadata about the café's `orders` table?

- **(a)** Order 7001's total is $20.00.
- **(b)** The `total` column is a dollar amount, and the table loads every night.

Type the letter.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), b), option b, B). a fails.
