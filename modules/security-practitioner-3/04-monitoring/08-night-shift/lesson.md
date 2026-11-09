+++
key = "night-shift"
work_area = "terminal"
editable = ["syslog.txt", "flows.csv", "alerts.csv"]
project = true
builds_on = ["syslog", "filter-syslog", "top-talkers", "alert-tuning"]

[check]
type = "criteria"

[[check.items]]
name = "urgent lines kept"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" urgent"]
timeout_secs = 10

[[check.items]]
name = "exfiltration found"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" exfil"]
timeout_secs = 10

[[check.items]]
name = "noisiest rule found"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" noisy"]
timeout_secs = 10

[[check.items]]
name = "share of true alerts worked out"
optional = true
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" precision"]
timeout_secs = 10
+++
# Project: the night shift

## Concept

This is the chapter's project. There's no new idea in it: you'll use **Filter the syslog**, **Find the top talkers** and **Tuning alerts** on new files.

On Sunday night the Brisbane depot's VPN to head office went down, so its logs never reached the SIEM. Sam has copied them across by hand, and Tom wants the night read before the depot opens.

## Example

One step of the shift, on different data: a bakery's order log, `orders.csv` (`time,item,shop`), and which item was ordered most:

```
$ cut -d , -f 2 orders.csv | sort |
>  uniq -c | sort -rn | head -n 1
     41 sourdough
```

Cut the count off with `awk '{ print $2 }'` when only the name is wanted. Your prompt and paths will look different.

## Try it

Three files from Sunday night:

- `syslog.txt`: the Brisbane depot's syslog, as in **Filter the syslog**;
- `flows.csv`: its router's flow export, with the same columns as **Find the top talkers** (`start,src,dst,dport,bytes`). The depot's inside addresses start `10.20.` too;
- `alerts.csv`: the SIEM's last 200 alerts, one per line after the header `time,rule,host,verdict`. `rule` is the rule that fired; `verdict` is `true` for a true alert and `false` for a false one, as triaged.

Save, each in the work folder:

1. `urgent.log`: every line of `syslog.txt` with severity 0 to 3, whole, in `syslog.txt`'s order;
2. `exfil.txt`: the outside destination in `flows.csv` that received the most bytes, alone on one line;
3. `noisy.txt`: the name of the rule that fired most in `alerts.csv`, true and false alike, alone on one line (no two rules fired equally often);
4. stretch: `precision.txt`: the percentage of `alerts.csv`'s alerts whose verdict is `true`, as a number, with or without decimals and with or without a `%` after it.

A newline at the end of each file is fine. Press **Check** to see which goals are met. Press **Reset** to start again.

## Hint

For the percentage, count two things in one awk: every alert (`NR > 1 { n++ }`) and the true ones (`$4 == "true" { t++ }`), then print `t * 100 / n` in `END`. For the others, go back to the lesson each one builds on.

## Check

Four goals, the last a stretch.

- **urgent lines kept:** `urgent.log` must match `check-data/urgent.txt`, the 12 lines with severity 0 to 3, whole and in order. Other edges than the lesson's: PRI 0 (the kernel, Emergency), PRI 9 (Alert), PRI 129 and PRI 187 (three-digit urgent PRIs; 129's message holds `>8C`) in; PRI 28, PRI 188 and PRI 135 (whose message holds `<7>`) out. The lesson's mistakes each get their message (`$2 <= 3`, `/`, `< 3`, the `<` or `>` lines dropped, sorted, repeated, decoy added, other lines, not whole).
- **exfiltration found:** `exfil.txt` must be `203.0.113.210` (about 1.4 GB over SSH, port 22, from `10.20.40.33`), not the lesson's `198.51.100.23`. Flows counted (`198.51.100.163`), inside kept (`10.20.3.10`, the nightly copy to backup-01) and summed by sender (`198.51.100.75`) each get their own message, as do a total left beside it and more than one line.
- **noisiest rule found:** `noisy.txt` must be `vpn-new-country` (52 alerts; the next is 41). The rule with the most true alerts (`large-upload`), a host (`vpn-gw` fired most often), the header's `rule`, a count left in front, another rule and more than one line each get their own message.
- **share of true alerts worked out (stretch):** 30 of 200 alerts are true, so `precision.txt` must be 15: `15`, `15.0`, `15.00`, `15%` and `15 %` pass. 85 (the false share), 30 (the count), 0.15 (a fraction), 17.6 or 18 (true ÷ false), anything over 100, and 14.9 (the header counted) fail, each with its message.

It draws on: **Reading syslog**, **Filter the syslog**, **Find the top talkers** and **Tuning alerts**; the Shell course's awk, sort and uniq.
