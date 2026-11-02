+++
key = "several"
work_area = "answer"
project = true

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = "Which **two** are detective controls?"

[[check.items.options]]
text = "Firewall"

[[check.items.options]]
text = "Log review"
correct = true

[[check.items.options]]
text = "Lock"

[[check.items.options]]
text = "Alarm"
correct = true

[[check.items]]
label = "Stretch: item 2"
question = "Pick the odd one out."
optional = true

[[check.items.options]]
text = "Red"

[[check.items.options]]
text = "Blue"

[[check.items.options]]
text = "Seven"
correct = true
+++
# Several answers

## Concept

Read each question and pick an answer.

## Example

A changed record has lost its integrity.

## Try it

Pick an answer for each item.

## Check

Each question is checked on its own.
