+++
key = "named-groups"
work_area = "editor"
editable = ["pattern.txt"]

[check]
type = "python"
script = "../../_lib/regexcheck.py"
timeout_secs = 15
+++
# Named groups: (?P<name>…)

## Concept

A number says where a group is; a name says what it holds. Python writes a **named group** as `(?P<name>…)`: a `?P` and the name in angle brackets just inside the opening bracket, then the pattern as usual. `(?P<year>[0-9]{4})` captures four digits under the name `year`. A program then asks for the group by name, and adding a group earlier in the pattern doesn't change which one it gets.

A name is letters, digits and underscores, and doesn't start with a digit. Each name is used once in a pattern.

This form works wherever Python runs. Some other tools write `(?<name>…)` without the `P`; Python's `re` refuses that ("unknown extension"). **Regex in real tools** says which tools take which.

In this lesson the check compares each named group with the text it should hold. Extra groups are fine.

## Example

A school's sign-in lines, with two named groups:

```
^(?P<room>[A-Z][0-9]+) signed in by (?P<teacher>\w+)$
```

| Text | `room` | `teacher` |
| --- | --- | --- |
| `B12 signed in by ochen` | `B12` | `ochen` |
| `A3 signed in by rpatel` | `A3` | `rpatel` |
| `B12 signed out` | no match | |

## Try it

Tom Ellery wants to know who logged in to Larkspur's server, and from where. Write one pattern with a group named `user` and a group named `ip` (the IPv4 address) for each successful login, an `Accepted` line, and no match on any other line.

| Line | `user` | `ip` |
| --- | --- | --- |
| `Accepted password for kmori from 192.0.2.15 port 51234 ssh2` | `kmori` | `192.0.2.15` |
| `Accepted publickey for tellery from 198.51.100.20 port 50022 ssh2` | `tellery` | `198.51.100.20` |
| `Accepted publickey for btasker from 203.0.113.8 port 2222 ssh2` | `btasker` | `203.0.113.8` |

No match on `Failed password for kmori from 192.0.2.15 port 51230 ssh2`, `Connection closed by 192.0.2.7 port 40022` or `Disconnected from user tellery 198.51.100.20 port 50022`.

Write your pattern in `pattern.txt`, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

The user comes straight after `for `, and the address straight after `from `. A failed attempt has `for` and `from` too: what does only a login start with?

## Check

Mode `groups`: each `Accepted` line must match with `user` and `ip` as shown; the other lines must not match at all. Hidden: logins for `lferraro` from `198.51.100.200` for `svc_backup` (an underscore) from `192.0.2.7` and for `deploy2` (a digit) from `203.0.113.8`; no match on `Postponed publickey for kmori from 192.0.2.15 port 51240 ssh2 [preauth]` or on a failed attempt for an invalid user. `^Accepted \w+ for (?P<user>\w+) from (?P<ip>[0-9.]+)` passes, and so does `(?P<ip>\S+)` for the address.
