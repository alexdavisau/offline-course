+++
key = "pick"
work_area = "answer"
revision = 2

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = "Which property was **lost**?"
hint = "the doses were changed"

[[check.items.options]]
text = "Confidentiality"
why = "ZEBRA nobody *saw* them."

[[check.items.options]]
text = "Integrity"
correct = true
why = "QUOKKA the data was **altered**."

[[check.items.options]]
text = "Availability"

[[check.items]]
label = "Item 2"
question = "Which **two** are detective controls?"
optional = true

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
why = "WOMBAT it tells you after the fact."
+++
# Pick

## Concept

Read each question and pick an answer.

## Example

A changed record has lost its integrity.

## Try it

Pick an answer for each item.

## Check

Each question is checked on its own.
