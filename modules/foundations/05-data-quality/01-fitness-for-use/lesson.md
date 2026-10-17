+++
key = "fitness-for-use"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)(option\s+)?\(?b\)?'''
match = "regex"
hint = "which of the two jobs needs to know who placed each order?"
+++
# Fit for the use

## Concept

Data quality isn't one score for a table. Data is good if it's **fit for the use** you have in mind.

The same flaw can be harmless for one question and fatal for another. So the first quality question is always: **what will this data be used for?** Only then can you say whether a flaw matters.

## Example

A vet clinic's `animals` table has no owner's phone number for 30% of the animals.

- "**How many animals did we see each month?**" The phone isn't needed: harmless.
- "**Ring every owner about a vaccine recall.**" A third of owners can't be reached: a real problem.

## Try it

In the café's data, 12 of the 124 orders have no `customer_id`: they were placed by walk-in customers who didn't give their details. For which use is that a problem?

- **(a)** total sales per day;
- **(b)** the number of orders each customer placed.

Type the letter.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), b), option b). a fails.
