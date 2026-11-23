+++
key = "goals"
work_area = "answer"

[check]
type = "criteria"

[[check.items]]
name = "Required"
[check.items.check]
type = "answer"
expected = "café"

[[check.items]]
name = "Stretch"
optional = true
[check.items.check]
type = "answer"
match = "case_insensitive"
expected = "CAFÉS"

[[check.items]]
name = "Hinted"
[check.items.check]
type = "answer"
match = "case_insensitive"
expected = "Café"
hint = "the place that sells coffee"

[[check.items]]
name = "Pattern"
[check.items.check]
type = "answer"
match = "regex"
expected = "(?i)caf\\w"
+++
# goals

## Concept

x

## Example

x

## Try it

x

## Check

x
