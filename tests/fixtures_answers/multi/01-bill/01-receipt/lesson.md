+++
key = "receipt"
work_area = "answer"
project = true

[check]
type = "answers"

[[check.items]]
label = "Total bill"
match = "number"
expected = "84.5"
hint = "Add the three meals."

[[check.items]]
label = "Who paid"
match = "case_insensitive"
expected = "Priya"

[[check.items]]
label = "Table code"
match = "regex"
expected = "T-?\\d{2}"

[[check.items]]
label = "Stretch: the word for a tip"
expected = "gratuity"
optional = true
+++
# Read the receipt

## Concept

A receipt holds several facts at once.

## Example

A receipt for two coffees at $4.50 each totals $9.00.

## Try it

Read the receipt and fill in each box. Press Reset to start over.

## Check

Each box is checked on its own; the last one is a stretch goal.
