+++
key = "attack-surface-review"
work_area = "editor"
editable = ["review.sh", "inventory.csv", "ports.txt", "approved.txt"]
project = true
builds_on = ["prioritise-vulnerabilities", "old-and-unmanaged", "ports-and-services", "find-hardcoded-secrets"]

[check]
type = "criteria"

[[check.items]]
name = "end-of-support hosts found"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" eol"]
timeout_secs = 10

[[check.items]]
name = "unmanaged hosts found"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" unmanaged"]
timeout_secs = 10

[[check.items]]
name = "unapproved services found"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" unapproved"]
timeout_secs = 10

[[check.items]]
name = "hosts with any finding counted"
optional = true
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" count"]
timeout_secs = 10

[run]
cmd = ["sh", "-c", "bash review.sh; for f in eol.txt unmanaged.txt unapproved.txt count.txt; do if [ -f \"$f\" ]; then echo \"== $f\"; cat \"$f\"; fi; done"]
+++
# Project: attack surface review

## Concept

This is the chapter's project. There's no new idea in it, apart from one piece of awk syntax in the Try it: you'll find end-of-support and unmanaged hosts and services nobody approved, in Sam's exports, with a script that works them out from the files.

Like the exposure list in **Threats and where they come from**, it's for Tom: Hollin Pharma's auditors have asked for Larkspur's attack surface.

## Example

One step of the pattern, on different data: a sports club's kit list (`item,size,last_checked`), and the items last checked before the season started on 2026-03-01.

```
$ awk -F, '$3 < "2026-03-01"' kit.csv
helmet-04,M,2025-11-20
pads-11,L,2026-02-14
```

Your prompt and paths will look different.

## Try it

Your work folder holds Sam's exports:

- `inventory.csv`: one host per line, with the header `host,os,support_ends,owner,managed`;
- `ports.txt`: one listening service per line, as `host port service`;
- `approved.txt`: the four services Larkspur's standard allows: `ssh`, `https`, `dns` and `smtp`.

Write `review.sh` so that `bash review.sh`, run in the work folder, writes:

1. `eol.txt`: each host whose `support_ends` is before 2026-11-03, one per line;
2. `unmanaged.txt`: each host with no owner, or with `managed` set to `no`, once;
3. `unapproved.txt`: `host:port` for each service in `ports.txt` that isn't one of the four approved, one per line, such as `web-01:8080`.

Stretch: `count.txt`, the number of different hosts across the three files, as a whole number.

Any order within a file. The new syntax: awk compares text as well as numbers, with `==`, `!=` and `<` (ISO dates like `2026-11-03` compare correctly as text, and an empty field equals `""`), and `||` means or, as it does in the shell.

**Run** runs `bash review.sh` and shows the four files. Press **Check** at any point: each goal ticks off on its own. The check also runs your script on another month's exports, so work everything out from the files. Press **Reset** to go back to the starting files.

## Hint

If `unapproved.txt` is missing a service, look at its host's name: `grep -v dns` also drops a line whose host is called `dns-something`. Match the service at the end of the line, with `$`.

## Check

Three goals and a stretch, each checked on its own. Each goal runs a copy of `review.sh` with `bash` in a fresh copy of the work folder, with any `eol.txt`, `unmanaged.txt`, `unapproved.txt` and `count.txt` already there removed: once on the starter's exports, and once on another month's (`check-data/inventory.csv` and `check-data/ports.txt`: other hosts, the same kinds of edge). So typed-in lists, and files made by hand rather than by the script, fail. Lines are compared in any order, with spaces at line ends and Windows line endings ignored.

- **end-of-support hosts found:** `eol.txt` lists dock-pc-03, cold-ctl-2 (support ended 2026-11-02), print-syd, nas-01 and build-01. scan-hh-14, whose support ends on 2026-11-03 itself, isn't listed: `<=` fails with its own message, and so do the header and whole lines.
- **unmanaged hosts found:** `unmanaged.txt` lists cold-ctl-2 and scan-hh-14 (`managed` no), print-syd (no owner and `managed` no) and kiosk-mel-01 (no owner), each once. Missing the empty owners, or the `managed` no hosts, fails with its own message, and so does a host listed twice.
- **unapproved services found:** `unapproved.txt` holds the 11 `host:port` pairs whose service isn't ssh, https, dns or smtp, including `dns-01:80` (an unanchored `grep -v dns` drops it with the host's name) and both of `nas-01`'s. backup-01's ssh on 2222 is approved: the service decides, not the port. Approved services left in, a space instead of the colon, and the service left on fail with their own messages.
- **hosts with any finding counted (stretch):** `count.txt` holds 12, the different hosts across the three files. 20 (lines counted) and 18 (`host:port` pairs counted as hosts) fail with their own messages.

It draws on: Prioritising vulnerabilities; Old, unmanaged and unapproved; Ports and services; and Find hardcoded secrets, with the Shell course's awk, cut, sort, wc and scripts.
