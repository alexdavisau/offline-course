+++
key = "backup"
work_area = "terminal"
editable = ["kit/notes.txt"]
project = true

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# Write a backup script

## Concept

A script the group may run, but no one else may touch, is mode 750.

## Example

`chmod 750 tool.sh` gives `-rwxr-x---`.

## Try it

Create `kit/backup.sh` that copies `kit/notes.txt`, then give it mode 750.

## Check

`kit/backup.sh` exists and is `-rwxr-x---`.
