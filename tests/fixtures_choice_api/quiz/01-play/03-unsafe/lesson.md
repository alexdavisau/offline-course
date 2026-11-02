+++
key = "unsafe"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = "Pick <script>alert(1)</script>"

[[check.items.options]]
text = "<img src=x onerror=alert(1)>"
correct = true
why = "Fine <script>alert(1)</script> here."

[[check.items.options]]
text = "Plain"
+++
# Unsafe

## Concept

Read each question and pick an answer.

## Example

A changed record has lost its integrity.

## Try it

Pick an answer for each item.

## Check

Each question is checked on its own.
