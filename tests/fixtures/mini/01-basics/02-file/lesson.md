+++
work_area = "editor"
editable = ["notes.txt"]

[check]
type = "file_equals"
file = "notes.txt"
expected = "done\n"

[run]
cmd = ["cat", "notes.txt"]
+++
# Edit a file

## Assignment

Replace the contents of `notes.txt` with the single word `done`.

## Check

`notes.txt` must contain exactly `done`.
