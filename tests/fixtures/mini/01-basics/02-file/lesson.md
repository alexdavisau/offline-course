+++
work_area = "editor"
editable = ["notes.txt"]
project = true

[check]
type = "file_equals"
file = "notes.txt"
expected = "done\n"

[run]
cmd = ["cat", "notes.txt"]
+++
# Edit a file

## Concept

A file holds text, and you can change it.

## Example

A file holding `todo` can be changed to hold `later`.

## Try it

Replace the contents of `notes.txt` with the single word `done`. Press Reset to start over.

## Check

`notes.txt` must contain exactly `done`.
