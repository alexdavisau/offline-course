+++
key = "if-and-test"
revision = 1
work_area = "editor"
editable = ["check-file.sh", "manifest.txt", "Q3 report.txt"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
timeout_secs = 10

[run]
cmd = ["sh", "-c", "for n in manifest.txt nothere.txt 'Q3 report.txt'; do bash \"$WORK_DIR/check-file.sh\" \"$n\"; done"]
+++
# Decisions: if and [ ]

## Concept

`if` runs some lines only when a test passes, and `else` runs others when it doesn't. `fi` (`if` backwards) ends it:

```
if [ -d "$1" ]; then
    echo "a folder"
else
    echo "not a folder"
fi
```

`[ … ]` is the test. Some it can make:

- `-f NAME`: NAME is a file; `-d NAME`: a folder;
- `-z "$x"`: `$x` is empty;
- `"$a" = "$b"`: the two are the same text;
- `!` in front turns a test round: `[ ! -d "$1" ]` passes when `$1` isn't a folder.

**Spaces matter:** `[`, each word of the test and `]` are separate words. `[-d "$1"]` is an error.

Quote the variable inside the brackets too: a name with a space breaks an unquoted test.

## Example

```
#!/usr/bin/env bash
if [ -z "$1" ]; then
    echo "no name given"
else
    echo "name: $1"
fi
```

`bash name.sh` prints `no name given`; `bash name.sh Mia` prints `name: Mia`.

## Try it

Make `check-file.sh` print `found NAME` when the file named by its first argument is in the working folder, and `missing NAME` when it isn't. So `bash check-file.sh manifest.txt` prints `found manifest.txt`.

**Run** runs it three times: with `manifest.txt`, `nothere.txt` and `'Q3 report.txt'`. Press **Check** when all three are right. Press **Reset** to go back to the starting files.

## Hint

If `Q3 report.txt` comes out as missing, or bash says "too many arguments", put `"$1"` in double quotes inside the brackets.

## Check

The check runs a copy of `check-file.sh` with `bash` five times: `manifest.txt` (found), `nothere.txt` (missing), `Q3 report.txt` (found), `run-sheet.csv`, a file the check adds to the copy (found), and `manifest.txt` again after the check has removed it from the copy (missing).

Mistakes and their messages: always `found`; names compared instead of a file test; `-d` instead of `-f` (a file isn't a folder); `$1` unquoted (the name with a space); a missing space inside the brackets; another wording.
