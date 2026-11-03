+++
key = "lock-down"
work_area = "terminal"
editable = ["kit/report.sh", "kit/secrets.env"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# Lock down the kit

## Concept

A file's mode says who may read, write and run it.

## Example

`chmod u+x run.sh` lets its owner run `run.sh`.

## Try it

Make `kit/report.sh` runnable by its owner, and make `kit/secrets.env` readable and writable by its owner only.

## Check

`kit/report.sh` is executable by its owner and `kit/secrets.env` is `-rw-------`.
