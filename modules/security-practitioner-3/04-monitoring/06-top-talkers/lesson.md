+++
key = "top-talkers"
work_area = "terminal"
editable = ["flows.csv"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
timeout_secs = 10
+++
# Find the top talkers

## Concept

A flow export has one flow per line. The Shell course's awk sums work on any field: in the Example's `src,dst,bytes` file, `t[$2] += $3` adds each flow's bytes, field 3, to its destination's box, field 2.

Two choices decide whether the answer means anything:

- **Bytes, not flows.** A busy service makes many small flows; a copy going out makes a few huge ones. `t[$2]++` counts flows; `t[$2] += $3` adds bytes.
- **Outside only.** Drop the inside addresses with `grep -v`, and escape each dot: in a pattern `.` matches any character, and `\.` only a dot. Print the total first, `print t[d], d`, and the address comes after a space, so the pattern starts with one.

`NR > 1` skips the header line, and `sort -rn` puts the largest total first.

## Example

A school's own addresses start `192.0.2.`. Which outside address received the most bytes?

```
$ cat net.csv
src,dst,bytes
192.0.2.4,203.0.113.5,900
192.0.2.4,198.51.100.8,40
192.0.2.7,203.0.113.5,300
192.0.2.7,192.0.2.20,5000
$ awk -F, 'NR > 1 { t[$2] += $3 }
>  END { for (d in t) print t[d], d }' \
>  net.csv | grep -v ' 192\.0\.2\.' |
>  sort -rn
1200 203.0.113.5
40 198.51.100.8
```

The school's file server, `192.0.2.20`, received more than either, but it's inside. Your prompt and paths will look different.

## Try it

`flows.csv` is last night's flow export from the head office router: 800 flows after a header line, `start,src,dst,dport,bytes`. Each flow's `src` sent `bytes` bytes to `dst` on port `dport`. Larkspur's inside addresses start `10.20.`; every other address is outside.

1. Save each outside destination with its byte total in `talkers.txt`, largest total first, one per line: the total and the address with a space between (either order).
2. Save the outside destination that received the most bytes in `exfil.txt`: one line holding only the address, with nothing before or after it (a newline at the end is fine).

Press **Check** when both files are saved. Press **Reset** to start again.

## Hint

If your top address is a busy service rather than one big receiver, you counted flows: add field 5, the bytes. If an address starting `10.20.` is listed, drop it: it's inside.

## Check

`talkers.txt` must match `check-data/talkers.txt` (11 outside destinations, totals exact, largest first; "total address" or "address total" per line). Each listed mistake fails with its own message, compared as a set: flows counted (`check-data/flows.txt`, where `203.0.113.39`, a parcel-rate service with 150 small flows, comes top), inside addresses kept (`inside.txt`, where backup-01, `10.20.3.10`, receives the most: 2.0 GB of nightly backup), bytes summed by sender (`source.txt`, where the update server `203.0.113.153` comes top), a `dst` line from the header, the right lines out of order, a repeated address, wrong totals and missing addresses.

`exfil.txt` must be `198.51.100.23` (about 1.8 GB in 14 flows from one PC, `10.20.2.57`). It's the known-bad address from earlier incidents: in part 1 Kenji's malicious extension sent payroll cookies to it. `203.0.113.39` (flows), `10.20.3.10` (inside) and `203.0.113.153` (sender) each get their own message, as do a total left beside the address and more than one line. No planted address starts `10.200.`, so an unescaped `10.20.` gives the same answer here; the Concept teaches the escape anyway.

It draws on: the Shell course's awk sums, `grep -v`, sort and head.
