+++
key = "extract-log-fields"
work_area = "editor"
editable = ["pattern.txt"]
project = true
builds_on = ["alternation", "groups", "capture-groups", "named-groups", "non-capturing", "anchors", "shorthand-classes"]

[check]
type = "criteria"

[[check.items]]
name = "every login line matches"
[check.items.check]
type = "python"
script = "../../_lib/regexcheck.py"
args = ["every login line matches"]
timeout_secs = 15

[[check.items]]
name = "other lines ignored"
[check.items.check]
type = "python"
script = "../../_lib/regexcheck.py"
args = ["other lines ignored"]
timeout_secs = 15

[[check.items]]
name = "result captured"
[check.items.check]
type = "python"
script = "../../_lib/regexcheck.py"
args = ["result captured"]
timeout_secs = 15

[[check.items]]
name = "user captured, invalid users too"
[check.items.check]
type = "python"
script = "../../_lib/regexcheck.py"
args = ["user captured, invalid users too"]
timeout_secs = 15

[[check.items]]
name = "address captured"
[check.items.check]
type = "python"
script = "../../_lib/regexcheck.py"
args = ["address captured"]
timeout_secs = 15

[[check.items]]
name = "port captured as digits"
optional = true
[check.items.check]
type = "python"
script = "../../_lib/regexcheck.py"
args = ["port captured as digits"]
timeout_secs = 15
+++
# Project: fields from login lines

## Concept

This project brings no new idea. It puts together what this chapter taught, alternatives, groups, named groups and groups that don't capture, with anchors and shortcuts from **Repetition and anchors**, in one pattern that pulls four fields out of every login line of a real log format and matches nothing else.

## Example

One step, on a library's door log: a named group for the badge number, with the rest of the line there only to find it.

```
^Badge (?P<badge>[0-9]+) opened door [0-9]+$
```

| Text | `badge` |
| --- | --- |
| `Badge 4471 opened door 3` | `4471` |
| `Badge 85 opened door 12` | `85` |
| `Door 3 left open` | no match |

## Try it

Tom Ellery is watching Larkspur's server for password guessing. Its SSH server, sshd, writes a line for every login attempt, and many lines about other things. Write one pattern in `pattern.txt` with four named groups for every login line, `Failed` or `Accepted`, and no match on any other line:

| Group | Holds | From `Failed password for invalid user admin from 203.0.113.45 port 52114 ssh2` |
| --- | --- | --- |
| `result` | `Failed` or `Accepted` | `Failed` |
| `user` | the user name tried, even when sshd calls it an invalid user | `admin` |
| `ip` | the IPv4 address | `203.0.113.45` |
| `port` | the port, as digits (the stretch goal) | `52114` |

The method between the result and `for` varies: `password`, `publickey`, `none` and `keyboard-interactive/pam` all appear. Extra groups are fine: only the four names are compared.

Login lines:

- `Failed password for invalid user admin from 203.0.113.45 port 52114 ssh2`
- `Accepted publickey for tellery from 198.51.100.20 port 50022 ssh2`
- `Failed password for root from 203.0.113.45 port 52200 ssh2`
- `Accepted password for kmori from 192.0.2.15 port 51234 ssh2`
- `Failed password for invalid user test from 203.0.113.45 port 52316 ssh2`
- `Failed password for nkovac from 198.51.100.34 port 49822 ssh2`
- `Accepted password for nkovac from 198.51.100.34 port 49830 ssh2`
- `Failed password for invalid user oracle from 203.0.113.9 port 40404 ssh2`
- `Accepted keyboard-interactive/pam for jadeyemi from 198.51.100.61 port 60111 ssh2`
- `Failed publickey for btasker from 192.0.2.30 port 2222 ssh2`
- `Accepted publickey for btasker from 192.0.2.30 port 2224 ssh2`
- `Failed password for invalid user ubuntu from 203.0.113.250 port 33012 ssh2`
- `Failed none for invalid user admin from 203.0.113.9 port 40410 ssh2`
- `Accepted publickey for lferraro from 192.0.2.7 port 55001 ssh2`
- `Failed password for mosei from 198.51.100.3 port 61000 ssh2`
- `Accepted password for mosei from 198.51.100.3 port 61004 ssh2`
- `Failed password for root from 203.0.113.250 port 33100 ssh2`
- `Failed password for invalid user test from 203.0.113.9 port 40422 ssh2`
- `Accepted publickey for tellery from 198.51.100.20 port 50110 ssh2`
- `Failed password for invalid user oracle from 203.0.113.45 port 52401 ssh2`

Other lines:

- `Connection closed by 192.0.2.7 port 40022`
- `Invalid user admin from 203.0.113.45 port 52114`
- `Disconnected from user tellery 198.51.100.20 port 50022`
- `pam_unix(sshd:session): session opened for user kmori(uid=1003) by (uid=0)`
- `Received disconnect from 203.0.113.45 port 52114:11: Bye Bye [preauth]`
- `Disconnected from invalid user admin 203.0.113.45 port 52114 [preauth]`
- `pam_unix(sshd:auth): authentication failure; logname= uid=0 euid=0 tty=ssh ruser= rhost=203.0.113.45 user=root`
- `Server listening on :: port 22.`
- `Connection reset by authenticating user root 203.0.113.250 port 33100 [preauth]`
- `Postponed publickey for kmori from 192.0.2.15 port 51230 ssh2 [preauth]`

| Goal | Samples |
| --- | --- |
| every login line matches | the 20 login lines above, and 13 hidden |
| other lines ignored | the 10 other lines above, and 7 hidden |
| result captured | `Failed` or `Accepted` from each login line |
| user captured, invalid users too | `admin`, not `invalid` |
| address captured | the IPv4 address |

Stretch goal: capture the port as digits in a group named `port`.

Press **Check** to see which goals you've met. Press **Reset** to go back to the starting file.

## Hint

Build it in pieces: the result at the start of the line, any method, `for`, then the user, with `invalid user ` before it made optional by a group. A group around a `|` that you don't need back can be non-capturing.

## Check

Mode `groups`, one goal per `goal` in `cases.toml`; every login line is tried in each goal. Hidden login lines include a user really named `user`, a user `svc_backup`, a user `test123`, a line ending `ssh2: ED25519 SHA256:p2Xk9vLq` (so a pattern can't demand that `ssh2` ends the line), a 4-digit port and `keyboard-interactive/pam` for an invalid user. Hidden other lines include `error: maximum authentication attempts exceeded for root from 203.0.113.45 port 52200 ssh2 [preauth]`, a `Postponed` line and `Accepted key ED25519 SHA256:p2Xk9vLq found at /home/tellery/.ssh/authorized_keys:1`, so the result must be `Failed` or `Accepted` followed by a method and `for`. Draws on **Either-or: |**, **Grouping: ( )**, **Pulling out a field**, **Named groups: (?P<name>…)**, **Groups that don't capture: (?:…)**, **Anchors: ^ and $** and **Shortcuts: \d, \w and \s**.
