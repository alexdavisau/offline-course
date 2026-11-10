+++
key = "build-a-timeline"
work_area = "editor"
editable = ["timeline.sh", "badge.log", "auth.log", "proxy.log"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
timeout_secs = 20

[run]
cmd = ["sh", "-c", "bash timeline.sh bpatel"]
+++
# Build a timeline

## Concept

A **timeline** merges several logs into one order of events. When every line starts with an ISO 8601 time in the same offset, such as `+11:00`, sorting the lines as text sorts them by time. A log kept in another zone (`+10:00`) must be converted to that offset first, or its events land in the wrong place.

Logs put the user in different fields, so **log parsing** picks out the one you need. `grep mlee` also matches `mlee2`, and `grep -w mlee` still matches `/staff/mlee` in a web address. awk compares one whole field: `awk '$3 == "mlee"'`, or `awk -v u="$1" '$3 == u'` for a script's argument.

Braces run several commands as one, so a single `sort` orders all their output:

```
{ cmd1; cmd2; } | sort
```

`tr -d '\r'` removes a Windows log's carriage returns.

## Example

A school's gate log and Wi-Fi log, merged for one student:

```
$ cat gate.log
2026-03-02T08:15:02+11:00 gate mlee
2026-03-02T08:02:40+11:00 gate mlee2
$ cat wifi.log
2026-03-02T08:09:51+11:00 mlee on
$ { awk '$3 == "mlee"' gate.log
>   awk '$2 == "mlee"' wifi.log
> } | sort
2026-03-02T08:09:51+11:00 mlee on
2026-03-02T08:15:02+11:00 gate mlee
```

`mlee2` is left out, and the two logs come out in time order. Your prompt and paths will look different.

## Try it

Tom is looking into Bindi Patel's account, `bpatel`, after a large upload from the payroll office. He has a day of the front-door `badge.log`, the servers' `auth.log` and the web `proxy.log`. Every line starts with its time in `+11:00`, and no two share a second.

Write `timeline.sh` so that `bash timeline.sh USER` prints every line whose user is USER, from all three logs:

- each line whole, exactly as its log has it, with no carriage return;
- in time order, oldest first.

The user is `user=NAME` in `badge.log`, the name after `for` in `auth.log`, and the third field in `proxy.log`. Lines for other users whose names hold USER, such as `bpatel2`, and lines that mention USER anywhere else don't count.

**Run** runs it for `bpatel`. The check also runs it on other days' logs, for other users. Press **Reset** to go back to the starting files.

## Hint

Count the fields in one line of each log to find the user's position. Under `set -e`, a `grep` that finds nothing stops the script; awk doesn't.

## Check

The check runs a copy of `timeline.sh` with `bash` on six days (`check-data/`), giving the user as its argument:

| Day | What it holds | Lines |
|---|---|---|
| the lesson's own | `bpatel` | 10 |
| 1 | another day, for `rtan` | 10 |
| 2 | `auth.log` with Windows (CRLF) line endings | 10 |
| 3 | `proxy.log` ending with a blank line | 10 |
| 4 | `jdean`, with no lines in `badge.log` | 7 |
| 5 | every log written newest first | 10 |

Each day has its decoys: users such as `bpatel2` and `abpatel`, and the name in a badge note and a web address on other people's lines. Blanks at either end of a line and blank lines in the output are ignored; carriage returns aren't.

Each likely mistake gets its own message: the user typed in rather than read from `$1`, carriage returns left on, no sort, `sort -r`, a log left out, other users' lines (plain `grep`), lines that mention the user elsewhere (`grep -w`), a `grep` stopping the script under `set -e`, and parts of lines.

It draws on: **Investigation sources**; the Shell course's grep, sort, awk, tr and scripts.
