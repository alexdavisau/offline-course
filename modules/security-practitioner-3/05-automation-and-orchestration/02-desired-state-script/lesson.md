+++
key = "desired-state-script"
work_area = "editor"
editable = ["drift.sh", "baseline.txt", "current.txt"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
timeout_secs = 20

[run]
cmd = ["sh", "-c", "bash drift.sh baseline.txt current.txt; echo \"exit code: $?\""]
+++
# Write a drift report

## Concept

**Desired state management** starts by spotting **drift**: a setting whose value no longer matches the approved baseline.

Two files of `name=value` lines can list the same settings in different orders, so sort both before comparing. `<(command)` (bash only) hands a command's output to another command as if it were a file:

```
diff <(sort old.txt) <(sort new.txt)
```

diff marks the second file's lines with `> `.

In strict mode, exit codes need care: `diff` exits 1 when the files differ, and `grep` exits 1 when it finds nothing. Either one stops a `set -e` script on the spot, so end such a pipeline with `|| true`:

```
x=$(diff a.txt b.txt |
    grep '^>' || true)
```

`[ -n "$x" ]` is true when `$x` isn't empty.

## Example

A sports club keeps its booking app's approved settings in `june.txt`. July's export lists them in another order:

```
$ diff <(sort june.txt) <(sort july.txt)
2c2
< courts=4
---
> courts=6
```

One setting drifted: `courts`, from 4 to 6. Your prompt and paths will look different.

## Try it

Sam keeps the approved settings for booking's servers in `baseline.txt`, from the change record. `current.txt` is what `bkg-02` reports tonight, in the server's own order.

Write `drift.sh` so that `bash drift.sh BASELINE CURRENT` prints each drifted setting's line from CURRENT, exactly as it is there:

- one `name=value` line per drifted setting, such as `root_login=yes`, with nothing in front;
- in sorted order, as `sort` gives them;
- nothing at all when no setting drifted.

It exits 1 when any setting drifted and 0 when none did. Values count exactly, character for character: a change of capitals, or a space after the value, is drift. Both files always hold the same settings, one per line.

**Run** runs it on the two files here and shows its exit code. The check also runs it on other pairs of files, given as its two arguments. Press **Reset** to go back to the starting files.

## Hint

If lines come out that didn't change, sort both files first. If it prints nothing and exits 1, `set -e` stopped it: see the Concept's `|| true`. To take `> ` off each line, `sed 's/^> //'`.

## Check

The check runs a copy of `drift.sh` with `bash` on six pairs (`check-data/`), each given as its two arguments:

| Pair | What it holds | Output, exit code |
|---|---|---|
| the lesson's own | two drifted | `max_failed_logins=10`, `root_login=yes`; 1 |
| 1 | one drifted, another order | `session_timeout=3600`; 1 |
| 2 | none drifted, another order | nothing; 0 |
| 3 | a value holding `=` | `ldap_filter=(memberOf=cn=staff)`, `tls_min_version=1.0`; 1 |
| 4 | capitals and a trailing space | `mfa_required=Yes`, `update_channel=stable ` ; 1 |
| 5 | four drifted | `admin_port`, `audit_log`, `backup_hour`, `ntp_server`, in that order; 1 |

Pairs 1 to 5 are called `approved.txt` and `tonight.txt`, and the copy has no `baseline.txt` or `current.txt`, so reading those by name fails. Blanks at either end of a line, carriage returns and blank lines in the output are ignored.

Each likely mistake gets its own message: diff on unsorted files (unchanged settings listed), the baseline's values (`<` lines), the `> ` left on, only the names, a missing `|| true` under `set -e` (nothing printed and exit 1, or exit 1 with no drift), always exiting 0, and the right lines in the wrong order.

It draws on: **Why automate**; the Shell course's diff, sort, scripts, arguments, exit codes and strict mode.
