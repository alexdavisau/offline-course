+++
key = "who-attacked-the-tracking-site"
work_area = "editor"
editable = ["night.sh", "access.log", "auth.log"]
project = true
builds_on = ["injection", "find-the-injection", "traversal-and-forgery", "credential-attacks", "spot-the-spray"]

[check]
type = "criteria"

[[check.items]]
name = "attacking addresses listed"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" attackers"]
timeout_secs = 10

[[check.items]]
name = "traversal attempts counted"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" traversal"]
timeout_secs = 10

[[check.items]]
name = "sprayer found"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" sprayer"]
timeout_secs = 10

[[check.items]]
name = "its first success found"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" first"]
timeout_secs = 10

[[check.items]]
name = "the scanner's user agent saved"
optional = true
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" ua"]
timeout_secs = 10

[run]
cmd = ["sh", "-c", "bash night.sh; for f in attackers.txt traversal.txt sprayer.txt first-success.txt ua.txt; do if [ -f \"$f\" ]; then echo \"== $f\"; cat \"$f\"; fi; done"]
+++
# Project: who attacked the tracking site?

## Concept

This is the chapter's project. There's no new idea in it: you'll put **Find the injection** and **Spot the spray** together on one night's logs, in one script, and answer the questions that follow any attack: who tried, what they tried, and whether they got in.

It's for Tom. Hollin Pharma's auditors want to know by noon whether anyone reached a staff account on the night of 31 October.

## Example

One step of the pattern, on different data: a dental practice's booking log, and the first time the address `203.0.113.5` booked successfully. The log is in time order, so the first matching line is the earliest.

```
$ ip=203.0.113.5
$ grep ' booked ' bookings.log | awk '{ print $NF, $1 }' | grep "^$ip " | head -n 1
203.0.113.5 2026-10-12T09:14:02+11:00
```

`"^$ip "` matches the address and a space at the start, so `203.0.113.50` isn't picked up.

## Try it

Your work folder holds the night of 31 October: `access.log`, the tracking site's requests, and `auth.log`, its staff sign-ins. An injection attempt is as **Find the injection** described it; a traversal attempt is two dots (`.` or `%2e`) then a slash (`/` or `%2f`), in any capitals.

Write `night.sh` so that `bash night.sh`, run in the work folder, writes:

1. `attackers.txt`: each address that sent an injection or a traversal attempt, once each, one per line;
2. `traversal.txt`: how many requests were traversal attempts, as a whole number. A request counts once, however many times it climbs, and whether it's plain, encoded or both;
3. `sprayer.txt`: the address that failed against the most different accounts;
4. `first-success.txt`: the timestamp of that address's first successful sign-in, as the log writes it.

Stretch: `ua.txt`, the user agent (the last quoted part of a line) of the address that sent the most requests.

Find addresses with a pattern that can't match a longer one, as the Example's does.

**Run** runs `bash night.sh` and shows the five files. Press **Check** at any point: each goal ticks off on its own. The check also runs your script on another night's logs, so work everything out from the files. Press **Reset** to go back to the starting files.

## Hint

If `first-success.txt` holds a time before the spraying began, look at which address matched: an address such as `203.0.113.5` is also the start of `203.0.113.50`.

## Check

Four goals and a stretch, each checked on its own. Each goal runs a copy of `night.sh` with `bash` in a fresh copy of the work folder, with any result files already there removed: once on the starter's logs, and once on another night's (`check-data/access.log` and `check-data/auth.log`: other addresses, the same kinds of edge). So typed-in answers, files made by hand rather than by the script, and a script that knows this night's values fail. Lines are compared in any order where the order isn't asked for, with spaces at line ends and Windows line endings ignored.

- **attacking addresses listed:** `attackers.txt` lists the six addresses: `203.0.113.33` (encoded quotes), `198.51.100.71` (`UNION` and `UnIoN` only), `203.0.113.120` (a real quote and spaces), `198.51.100.66` (`..%2f` and `..%2F`), `198.51.100.88` (one request that is both traversal and injection) and the scanner `203.0.113.9` (traversal among its 130 requests). Injection only, traversal only, case-sensitive matching, and an address listed twice fail with their own messages. The O'Brien search, a Union Street booking and `manual..v2.pdf` are decoys.
- **traversal attempts counted:** `traversal.txt` holds 9. Case-sensitive matching (7), the plain form only (2), plain and fully encoded forms but not mixed ones such as `..%2f` (5), `grep -o` counting each climb (18), a plain grep and an encoded grep added together (6) and two dots with no slash (10, which counts `manual..v2.pdf`) fail with their own messages.
- **sprayer found:** `sprayer.txt` is `198.51.100.4`, as in **Spot the spray**; the brute-forcing `203.0.113.212` (failures counted, not accounts) and the head office's `192.0.2.40` (successes counted) fail with their own messages.
- **its first success found:** `first-success.txt` is `2026-11-01T01:24:03+11:00`. Its last success (02:13:50), `198.51.100.44`'s first (an unanchored match, 2026-10-31T22:02:48), the night's first success by anyone, and the whole line instead of the timestamp fail with their own messages. The log is in time order and its ISO timestamps sort as text, so taking the first line or sorting both work.
- **the scanner's user agent saved (stretch):** `ua.txt` is `webprobe/3.1 (+https://webprobe.example/bot)`, quotes round it allowed. `203.0.113.91`'s user agent (an unanchored match: it appears first) fails with its own message.

It draws on: Injection; Find the injection; Traversal and forgery; Credential attacks; and Spot the spray, with the Shell course's grep, cut, sort, uniq, awk, head, wc and scripts.
