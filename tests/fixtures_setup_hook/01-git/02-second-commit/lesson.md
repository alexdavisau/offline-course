+++
key = "second-commit"
work_area = "terminal"
project = true

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]
timeout_secs = 20

[check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh"]
+++
# Project: a second commit

## Concept

History grows one commit at a time.

## Example

Commit a new file.

## Try it

Write `notes.txt` and commit it.

## Check

Two commits, the second adding `notes.txt`.
