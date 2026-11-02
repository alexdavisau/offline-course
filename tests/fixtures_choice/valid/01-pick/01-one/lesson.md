+++
key = "one"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = "Which property was lost?"
hint = "the doses are wrong, not seen or missing."

[[check.items.options]]
text = "Confidentiality"
why = "Nobody saw them."

[[check.items.options]]
text = "Integrity"
correct = true
why = "The data was altered."

[[check.items.options]]
text = "Availability"
+++
# One answer

## Concept

Read each question and pick an answer.

## Example

A changed record has lost its integrity.

## Try it

Pick an answer for each item.

## Check

Each question is checked on its own.
