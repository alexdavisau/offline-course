+++
key = "classification"
work_area = "answer"

[check]
type = "answer"
expected = "2"
match = "number"
hint = "does the column name or contact one person directly? A suburb doesn't."
+++
# Classification: labelling what's sensitive

## Concept

**Classification** labels each column by how sensitive it is, so that rules can follow the label: a catalogue can then warn about, hide or restrict those columns.

This course uses one simple rule: a column is **personal** if it names or contacts one person directly. That means a name, an email address, a phone number or a home address.

Real classification schemes are richer than this, but this one rule is enough for the course.

## Example

A gym's `members` table has `member_name`, `phone`, `class_name` and `visit_date`.

- `member_name` and `phone` are **personal**: each names or reaches one member.
- `class_name` and `visit_date` aren't.

## Try it

The café's `customers` table has these columns:

- `name`
- `email`
- `suburb`
- `joined`
- `favourite_item`

How many of them are personal? Type a whole number.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 2 (also accepted: two, 2 columns): `name` and `email`. 3 (suburb counted), 1, 0 and 5 fail.
