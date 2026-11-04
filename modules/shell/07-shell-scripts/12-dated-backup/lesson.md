+++
key = "dated-backup"
revision = 1
work_area = "editor"
editable = ["backup.sh", "orders/order-2201.txt", "orders/order-2202.txt", "orders/order-2203.txt", "Q3 orders/october.txt", "Q3 orders/september.txt", "backups/keep.txt"]
project = true
builds_on = ["script-variables", "command-substitution", "script-arguments", "quote-your-variables", "if-and-test", "exit-codes", "strict-mode", "tar"]

[check]
type = "criteria"

[[check.items]]
name = "archive made with the date in its name"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" made"]
timeout_secs = 10

[[check.items]]
name = "archive holds the folder's files"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" holds"]
timeout_secs = 10

[[check.items]]
name = "works for a folder with a space"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" space"]
timeout_secs = 10

[[check.items]]
name = "missing folder refused"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" refused"]
timeout_secs = 10

[[check.items]]
name = "log line added"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" log"]
timeout_secs = 10

[[check.items]]
name = "strict mode on"
optional = true
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" strict"]
timeout_secs = 10

[run]
cmd = ["sh", "-c", "exec bash \"$WORK_DIR/backup.sh\" orders"]
+++
# Project: the dated backup

## Concept

This is the chapter's project. There's no new idea in it: you'll write a script that takes an argument, checks it, works out a date, archives a folder and keeps a log.

Tom wants a backup tool for the ops kit: one command that archives a folder under a name holding today's date, so each day's backup sits beside the others, and that refuses a bad folder name loudly instead of making an empty or misnamed archive.

## Example

One step of the pattern, for a different job: a file name built from today's date.

```
#!/usr/bin/env bash
day=$(date +%Y-%m-%d)
echo "minutes-$day.txt"
```

Press **Run** on a script like this and it prints `minutes-2026-11-04.txt`, with today's date.

## Try it

Your work folder holds `orders/`, `Q3 orders/` and an empty `backups/` (just a `keep.txt`). `backup.sh` holds comments outlining the steps. Write it so that `bash backup.sh FOLDER`:

1. stops at the first error;
2. with no folder given, or a name that isn't a folder, prints a message on standard error and exits with 1, making nothing;
3. archives the folder as `backups/backup-YYYY-MM-DD.tar.gz`, with today's date;
4. prints the archive's path;
5. adds a line `YYYY-MM-DD FOLDER` to `backups/backup.log`.

**Run** runs `bash backup.sh orders`. Press **Check** at any point: each goal ticks off on its own. Press **Reset** to go back to the starting files.

## Hint

If the archive's name has the wrong date, work the date out with `date` by its name, as in the lesson on `$(…)`, never typed in or called by a full path such as `/bin/date`.

## Check

Five goals and a stretch, each checked on its own. Each goal runs `backup.sh` with `bash` in a fresh copy of the work folder, emptied of earlier backups, where `date +%Y-%m-%d` prints `2031-02-14` (so a typed-in date fails, and the script passes on any day).

- **archive made with the date in its name:** `bash backup.sh orders` makes `backups/backup-2031-02-14.tar.gz` and prints its path; on a second day, 2032-07-09, it makes `backups/backup-2032-07-09.tar.gz`.
- **archive holds the folder's files:** that archive holds the three files of `orders`.
- **works for a folder with a space:** `bash backup.sh "Q3 orders"` makes an archive holding its two files.
- **missing folder refused:** `bash backup.sh nothere`, and `bash backup.sh` with no folder, each exit with a code other than 0, print something on standard error and leave the work folder's files as they were.
- **log line added:** two runs of `bash backup.sh orders` leave two `2031-02-14 orders` lines in `backups/backup.log`, and a run of `bash backup.sh "Q3 orders"` then adds `2031-02-14 Q3 orders`.
- **strict mode on (stretch):** `backup.sh` turns on `-e`, `-u` and `-o pipefail` with `set`, in one line or several. This goal reads the script; the others only run it.

It draws on: Variables in a script; A command's output in a variable: $(…); Arguments: $1, $2 and $#; Quote your variables; Decisions: if and [ ]; Exit codes; Stopping on errors: set -euo pipefail; and tar: a folder in one file.
