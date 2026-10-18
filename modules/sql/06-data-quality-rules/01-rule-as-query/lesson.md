+++
key = "rule-as-query"
work_area = "answer"

[check]
type = "answer"
expected = "2"
match = "number"
hint = "the bad rows are the ones that break the rule: count the prices that are not under $10."
+++
# A rule is a query for the bad rows

## Concept

A **data quality rule** says what good data looks like: "every book has at least one page". To check a rule, don't ask for the rows that follow it. Ask for the rows that **break** it, by writing the rule's opposite in the `WHERE`:

```sql
SELECT * FROM books WHERE pages < 1;
```

Each row that comes back is a failure you can look at and fix. No rows at all means the rule passes.

A data catalogue's quality checks work the same way: a check runs a rule, counts the rows that fail, and compares the count with a limit.

This chapter and **Data quality reporting** write rules of five kinds: **completeness** (is the value there?), **uniqueness** (is it repeated?), **validity** (is it allowed?), **consistency** (do the tables agree?) and **timeliness** (is it recent, and possible?).

## Example

Rule: every menu item's price is above zero. The rule's opposite is "the price is zero or less":

```sql
SELECT * FROM items WHERE price <= 0;
```

This query returns no rows at all, so every item follows the rule: it passes.

## Try it

Predict the result. Here are six of the café's food items:

| name | price |
|---|---|
| Nan's banana bread | 6.5 |
| Ham and cheese croissant | 8.5 |
| Avocado toast | 16.0 |
| Bacon and egg roll | 12.5 |
| Almond croissant | 7.0 |
| Blueberry muffin | 5.0 |

Rule: a food item costs less than $10. You write the query for the bad rows. How many of these six rows does it return? Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 2 (number words such as "two" pass): Avocado toast (16.0) and Bacon and egg roll (12.5) break the rule. 6 (every row) and 4 (the rows that follow the rule) fail, with the hint line.
