+++
key = "first-commit"
work_area = "terminal"
editable = ["pancakes.md"]

[setup]
run = ["sh", "$LESSON_DIR/setup.sh"]

[check]
type = "command"
run = ["sh", "$LESSON_DIR/check.sh"]
+++
# Your first commit

## Concept

A commit is a saved snapshot.

## Example

`git add notes.md` then `git commit -m "Add notes"`.

## Try it

Commit `pancakes.md`.

## Check

HEAD has one commit, and it holds `pancakes.md`.
