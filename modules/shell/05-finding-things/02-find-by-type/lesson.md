+++
key = "find-by-type"
revision = 1
work_area = "terminal"
editable = ["share/budget.csv", "share/finance/invoices.csv", "share/finance/q3-costs.csv", "share/ops/fleet.csv", "share/ops/handover.md", "share/ops/rosters/november.txt", "share/ops/rosters/notes.md", "share/readme.txt"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# find -type: files or folders

## Concept

`-type` keeps only one kind of thing:

- `-type f` keeps **files**;
- `-type d` keeps **directories**, another word for folders.

With nothing after the place, `find` prints everything below it, the place itself included. `-type` narrows that down, and it combines with `-name`: `find music -type f -name '*.mp3'`.

## Example

```
$ find garden -type d
garden
garden/beds
garden/tools
```

The place itself, `garden`, is a folder too, so it's on the list. Your prompt and paths will look different.

## Try it

Your work folder holds `share/` again. Save the path of every **folder** under `share` in a new file, `folders.txt`.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

d is for directory.

## Check

`folders.txt` must list the 3 folders under `share` (written into the check), in any order; `share` itself may be listed or not.

Mistakes and their messages: no `-type d` (files listed too); folders missing.
