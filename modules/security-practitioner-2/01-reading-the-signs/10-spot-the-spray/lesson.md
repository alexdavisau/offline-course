+++
key = "spot-the-spray"
work_area = "editor"
editable = ["spray.sh", "auth.log"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
timeout_secs = 10

[run]
cmd = ["sh", "-c", "bash spray.sh; for f in sprayer.txt bruteforced.txt; do if [ -f \"$f\" ]; then echo \"== $f\"; cat \"$f\"; fi; done"]
+++
# Spot the spray

## Concept

**Credential attacks** described the two patterns; in a log they're the same failure lines, counted two ways. Spraying is one address failing against many **different** accounts. Brute force is many failures for one account from one address.

To count different accounts, drop repeats first: `sort -u` on `address account` lines keeps each pair once, so `uniq -c` on the addresses then counts accounts, not failures.

When lines hold different numbers of fields, count from the end: `$NF` and `$(NF-2)` stay put either way.

Busy isn't the same as hostile: an office's shared address can sign in hundreds of times a night.

## Example

A library's gates log refused cards. Which gate refused the most different cards?

```
$ cat scans.log
refused card 41 at gate-a
refused card 41 at gate-a
refused card 52 at gate-a
refused expired card 63 at gate-b
$ awk '{ print $NF, $(NF-2) }' scans.log | sort -u | cut -d ' ' -f 1 | uniq -c
      2 gate-a
      1 gate-b
```

Gate A refused two different cards, though it logged three refusals.

## Try it

`auth.log` is last night's sign-in log for the tracking site's staff accounts. Each line ends with the address the attempt came from, and a failed one says `failed`. An unknown account's line has two more words, `unknown user`, than a known one's. The head office's shared address, `192.0.2.40`, signs in all night.

Write `spray.sh` so that `bash spray.sh`, run in the work folder, writes:

1. `sprayer.txt`: the address that failed against the most **different** accounts;
2. `bruteforced.txt`: the account with the most failures from **one** address.

Save only the address, and only the account: cut `uniq -c`'s count off with awk or cut.

**Run** runs `bash spray.sh` and shows the two files. The check also runs your script on another night's log, so work everything out from the file. Press **Check** when you're done. Press **Reset** to go back to the starting files.

## Hint

If `sprayer.txt` names an address that failed many times against one account, you counted failures, not accounts: drop repeated address and account pairs with `sort -u` before `uniq -c`.

## Check

The check runs a copy of `spray.sh` with `bash` in a fresh copy of the work folder, with any `sprayer.txt` and `bruteforced.txt` already there removed: once on the starter's `auth.log`, and once on another night's (`check-data/auth.log`: other addresses and accounts, the same kinds of edge), so typed-in answers, and files made by hand rather than by the script, fail. Each file must hold one line; a count in front, as `uniq -c` prints it, is allowed.

- `sprayer.txt` is `203.0.113.77`, which failed against 24 different accounts, 33 times in all. Counting failures instead of accounts gives the brute-forcing `198.51.100.23` (40 failures, all for kmori); counting every line, successes too, gives the head office's `192.0.2.40`; on the other night, fields counted from the start (`$6`, `$8`) give the wrong address. Each has its own message.
- `bruteforced.txt` is `kmori`. Counting failures per account across every address gives `admin`, which 50 addresses tried once each; the address instead of the account fails with its own message.

It draws on: Credential attacks; the Shell course's awk fields (`$NF`), sort, uniq -c and scripts.
