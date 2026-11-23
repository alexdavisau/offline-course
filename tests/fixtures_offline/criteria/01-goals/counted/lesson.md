+++
key = "counted"
work_area = "answer"

[check]
type = "criteria"

[[check.items]]
name = "Count"
[check.items.check]
type = "answer"
match = "number"
expected = "42"
hint = "count them again"

[[check.items]]
name = "With a word"
optional = true
[check.items.check]
type = "answer"
match = "regex"
expected = "\\d+ \\w+"

[[check.items]]
name = "Pattern"
[check.items.check]
type = "answer"
match = "regex"
expected = "(?:\\d|\\b[a-z]+\\b)+.*"
hint = "digits or words"
+++
# counted

## Concept

x

## Example

x

## Try it

x

## Check

x
