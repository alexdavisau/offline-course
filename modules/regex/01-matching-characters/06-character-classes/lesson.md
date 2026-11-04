+++
key = "character-classes"
work_area = "editor"
editable = ["pattern.txt"]

[check]
type = "python"
script = "../../_lib/regexcheck.py"
timeout_secs = 15
+++
# Writing a class

## Concept

Write a class wherever one position can hold one of several characters. A few rules:

- Order inside doesn't matter: `[xyz]` and `[zyx]` are the same class.
- Everything inside counts, commas and spaces too: `[x, y]` holds four characters, `x`, `,`, a space and `y`.
- A dot inside a class is plain: `[.]` matches only a full stop.
- A class can hold a single space, `[ ]`. Use it for a space at the start or end of a pattern, where the check would otherwise trim it away.

## Example

A school marks work `A`, `B` or `C`:

```
Grade [ABC]
```

| Text | Matches? |
| --- | --- |
| `Grade B` | yes |
| `Grade D` | no |
| `Grade AB` | no: one letter only |
| `Grade b` | no: capitals count |

## Try it

Larkspur's shipment status codes are `ST-` and then one capital letter: `O` (out for delivery), `P` (picked up), `D` (delivered) or `C` (cancelled).

- Must match: `ST-O`, `ST-D`, and the other two codes (hidden)
- Must not match: `ST-A`, `ST-OP`, `ST-o`, `st-O`

Write your pattern in `pattern.txt`, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Only the last position varies, so only it needs a class. List the four letters with nothing between them.

## Check

Mode `whole`. Matches `ST-O`, `ST-D` and, hidden, `ST-P`, `ST-C`; rejects `ST-A`, `ST-OP`, `ST-o`, `st-O` and, hidden, `ST-,` and `ST- ` (a comma or a space put inside the class).
