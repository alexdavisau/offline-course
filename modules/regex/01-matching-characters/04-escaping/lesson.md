+++
key = "escaping"
work_area = "editor"
editable = ["pattern.txt"]

[check]
type = "python"
script = "../../_lib/regexcheck.py"
timeout_secs = 15
+++
# Escaping: a backslash makes it plain

## Concept

These characters are **special** in a pattern: `. * + ? ( ) [ ] { } ^ $ | \`. You've met the dot; later lessons teach the rest.

To match a special character as itself, put a backslash `\` in front of it. This is called **escaping**: `\.` matches only a full stop, `\$` only a dollar sign, `\\` one backslash.

Escape only the special ones. A backslash before a letter or digit isn't plain: `\d`, for one, means something else (a later lesson). A hyphen, `-`, isn't special here, so it needs no backslash.

## Example

A bakery's price list. Unescaped, the dot in `4.50` matches any character:

| Pattern | Text | Matches? |
| --- | --- | --- |
| `4.50` | `4.50` | yes |
| `4.50` | `4050` | yes, by accident |
| `4\.50` | `4.50` | yes |
| `4\.50` | `4050` | no |

## Try it

Tom keeps an allow-list of Larkspur's own sites. Write a pattern that matches the host name `track.larkspur-freight.example` and nothing else.

- Must match: `track.larkspur-freight.example`
- Must not match: `Track.larkspur-freight.example`, `track.larkspur-freight.examples`

Two hidden lookalikes must not match either. Write your pattern in `pattern.txt`, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Every `.` in the host name should match a full stop and nothing else.

## Check

Mode `whole`. Matches the host; rejects `Track.larkspur-freight.example`, `track.larkspur-freight.examples` and, hidden, `trackxlarkspur-freight.example` and `track.larkspur-freightXexample`, whose why explains the lookalike domain.
