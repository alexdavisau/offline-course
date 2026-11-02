+++
key = "print0"
revision = 1
work_area = "terminal"
editable = ["Project Notes/old draft.md", "Project Notes/old draft.bak", "Project Notes/minutes 3 Nov.md", "Project Notes/minutes 3 Nov.bak", "Project Notes/plan.md", "Project Notes/plan.bak", "Project Notes/Depot Visits/sydney visit.md", "Project Notes/Depot Visits/sydney visit.bak"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# find -print0 and xargs -0

## Concept

The fix for the spaces trap is a pair of options that must be used together:

- `find … -print0` ends each path with an invisible **NUL** character instead of a new line. No file name can contain a NUL;
- `xargs -0` splits **only** at NULs, so spaces stay inside the names.

```
$ find 'Old Photos' -name '*.tmp' -print0 | xargs -0 rm
```

`-print0` goes last, after `-name`. A folder name with spaces needs quotes too, as here, or the shell splits it before `find` sees it.

## Example

```
$ find 'Quiz Night' -name '*.old' -print0 | xargs -0 rm
$ find 'Quiz Night' -name '*.old'
```

The second `find` prints nothing: every `.old` file is gone, spaces or not. Your prompt and paths will look different.

## Try it

Your work folder holds `Project Notes/`, with a folder inside it. Most notes have a `.bak` backup copy, and many of the names have spaces. Delete **every** `.bak` file under `Project Notes`, and keep everything else.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

Quote `'Project Notes'`, put `-print0` at the end of the `find` part, and give `xargs` its `-0`.

## Check

No `.bak` file may be left under `Project Notes`, and the four notes must still hold their starting lines (written into the check). `find … -delete` passes too.

Mistakes and their messages: plain `xargs rm` (nothing is deleted, because every path starts with `Project Notes`, which has a space: "Plain xargs splits names at spaces"); notes deleted.
