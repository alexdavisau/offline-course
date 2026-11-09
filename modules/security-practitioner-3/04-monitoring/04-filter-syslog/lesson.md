+++
key = "filter-syslog"
work_area = "terminal"
editable = ["syslog.txt"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
timeout_secs = 10
+++
# Filter the syslog

## Concept

awk's `-F` can take a set of characters in brackets: `-F'[<>]'` splits a line at every `<` and every `>`. So in

```
<50>2026-10-14T09:05+11:00 lpd: jam
```

`$1` is empty (nothing comes before the `<`), `$2` is `50`, the PRI, and `$3` is the rest.

`%` gives the remainder, as in Python: `50 % 8` is 2, the severity from **Reading syslog**. A condition can do the arithmetic itself, so `$2 % 8 == 2` is true on Critical lines.

A condition with no `{ }` prints the whole line, exactly as it was, in the order the lines came. That matters here: a message can hold its own `<` or `>`, which splits it into more fields, but `$2` is still the PRI. Test `$2`, and let awk print the line.

## Example

A library's kiosks log to one file. Its Error lines only (severity 3):

```
$ cat kiosk.log
<11>2026-11-03T09:14+11:00 k2 disk full
<14>2026-11-03T09:15+11:00 k2 sign-in
<9>2026-11-03T09:20+11:00 k1 door <open>
$ awk -F'[<>]' '$2 % 8 == 3' kiosk.log
<11>2026-11-03T09:14+11:00 k2 disk full
```

Your prompt and paths will look different.

## Try it

`syslog.txt` is last night's syslog from the head office's collector: 300 lines from the tracking site's web server, booking's three cloud servers, the file server, the jump host, the firewall, the IPS and others. Tom wants the urgent ones: severity 0 to 3, Emergency to Error.

Save every line of `syslog.txt` whose severity is 0, 1, 2 or 3 in `urgent.log`:

- whole lines, exactly as they are in `syslog.txt`;
- in `syslog.txt`'s order;
- nothing else (a newline at the end of the last line is fine).

Press **Check** when it's saved. Press **Reset** to start again.

## Hint

If lines are missing, check that you tested the remainder, `% 8`, and not the PRI itself, and that you kept severity 3: 0 to 3 includes 3.

## Check

`urgent.log` must hold the 20 lines of `syslog.txt` whose severity is 0 to 3, whole and in order (`check-data/urgent.txt`). Edges: PRI 24 (facility 3, severity 0) and PRI 8 (facility 1, severity 0) are in; PRI 12 (severity 4), PRI 28 (severity 4), PRI 191 (severity 7, the largest PRI) and PRI 30 whose message holds `<3>` are out; PRI 27 with `>` in its message and PRI 131 with `<html>` in its message are in.

Each listed mistake fails with its own message: testing the PRI (`$2 <= 3`, which keeps only the three kernel lines), `/` for `%` (`$2 / 8 <= 3`, the facility), `< 3` (drops the 13 Error lines), dropping the lines whose message holds `<` or `>`, sorting, a repeated line, the `<3>` decoy added on its own, the reversed `>= 3` (no severity 0 to 2 kept, so it's told a lower number is more urgent), other lines of severity 4 to 7 (a PRI 191 line among them), and lines that aren't whole (`$3` printed). A trailing newline, carriage returns, blanks at either end of a line and blank lines are allowed.

It draws on: **Reading syslog**; the Shell course's awk conditions and redirection.
