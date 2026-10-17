+++
key = "completeness"
work_area = "answer"

[check]
type = "answer"
expected = "75"
match = "number"
hint = "present values divided by all rows, times 100."
+++
# Completeness

## Concept

**Completeness** asks: are the values that should be there actually there?

It's measured as the share of rows where a required value is present:

> completeness = rows with a value ÷ all rows × 100

Only measure it for values that are **required** for the use. A blank in an optional column isn't a completeness problem.

## Example

A library has 10 loans. 9 of them have a due date.

Completeness of `due_date` = 9 ÷ 10 × 100 = **90%**.

## Try it

A sample of the café's `customers` table has 8 rows. An email address is present on 6 of them.

What is the completeness of `email`? Type it as a percentage, a whole number.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 75 (also accepted: 75%, 75.0, seventy-five, 75 percent). 25 (the missing share), 6, 0.75 and 8 fail.
