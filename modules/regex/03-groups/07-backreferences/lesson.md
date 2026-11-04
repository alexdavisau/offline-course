+++
key = "backreferences"
work_area = "editor"
editable = ["pattern.txt"]

[check]
type = "python"
script = "../../_lib/regexcheck.py"
timeout_secs = 15
+++
# Backreferences: \1

## Concept

A **backreference** matches the same text again. `\1` means "exactly what group 1 matched, here", `\2` what group 2 matched, and so on.

It repeats the text, not the pattern. In `([0-9])\1` the group matches any digit, and `\1` must then be that same digit: `77` matches, `78` doesn't. `([0-9])[0-9]` would match both.

So `(['"]).*?\1` finds a quoted piece that ends with the same kind of quote it started with: `'hi'` or `"hi"`, but not `'hi"`.

As with `\b`, write one backslash: `\\1` would mean a backslash and then `1`.

## Example

A school checks its locker codes for a letter written twice in a row:

```
([A-Z])\1
```

| Text | Matches? |
| --- | --- |
| `LOCKER-AA7` | yes: `AA` |
| `LOCKER-AB7` | no |
| `LOCKER-A7A` | no: the second `A` isn't straight after the first |

## Try it

Lucia Ferraro proofreads Larkspur's delivery notes. Find every note with a word typed twice in a row, with one space between.

- Must match: `Parcel left at the the front door`, `Please check check the label`
- Must not match: `the theme`, `a b a`

Write your pattern in `pattern.txt`, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Capture a word, then a space, then the same text again. `the theme` starts with `the the`: the second copy must be a whole word, and so must the first.

## Check

Mode `find`. Matches the two notes above and, hidden, `Signed for by by Kenji`, `Sent to Sydney Sydney depot`, `Leave it at the depot depot` (at the end of the line), `Kenji Kenji signed for the parcel` (at the start); rejects `the theme`, `a b a` and, hidden, `Bathe the dog before pickup` (bathe ends in the), `Drop a box at a bay` and `Out for delivery`. `\b(\w+) \1\b` passes, and so does `\b(\w+)\s+\1\b`.
