+++
key = "alternation"
work_area = "editor"
editable = ["pattern.txt"]

[check]
type = "python"
script = "../../_lib/regexcheck.py"
timeout_secs = 15
+++
# Either-or: |

## Concept

`|` means "or": `cat|dog` finds `cat` or `dog`. Each side is a whole alternative, and `|` binds more loosely than anything else in a pattern.

So everything to the left of a `|` is one alternative and everything to the right is the other. `^GET|POST` is not "GET or POST at the start": it is `^GET`, or `POST` anywhere in the line. An anchor or a space written on one side belongs to that side only.

To pin every alternative to the start, write the anchor in each one: `^cat|^dog`. The next lesson shows a shorter way with brackets.

## Example

A library's catalogue lines, searched for a format at the start with two patterns:

```
^book|^dvd
^book|dvd
```

| Text | First pattern | Second pattern |
| --- | --- | --- |
| `book: Dune` | yes | yes |
| `dvd: Up` | yes | yes |
| `audio: Dune (dvd copy)` | no | yes: `dvd` anywhere |

## Try it

Tom Ellery wants the lines of Larkspur's web log whose method, the first word of the line, is `GET` or `DELETE`.

- Must match: `GET /status`, `DELETE /parcels/7`
- Must not match: `POST /x`, `xGET /`, `GETTER /`

Write your pattern in `pattern.txt`, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Each alternative needs its own `^`, and something after the method so that a longer word doesn't count. A space at the end of the line is trimmed, so write it there as `[ ]`.

## Check

Mode `find`. Matches `GET /status`, `DELETE /parcels/7` and, hidden, `GET /parcels?status=POST`, `DELETE /`; rejects `POST /x`, `xGET /`, `GETTER /` and, hidden, `xDELETE /`, `DELETED /parcels/7` and `POST /parcels/DELETE /7`. `^GET |^DELETE[ ]` passes too, and so does a grouped answer such as `^(GET|DELETE)\b`.
