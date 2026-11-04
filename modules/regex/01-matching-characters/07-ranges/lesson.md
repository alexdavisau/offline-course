+++
key = "ranges"
work_area = "editor"
editable = ["pattern.txt"]

[check]
type = "python"
script = "../../_lib/regexcheck.py"
timeout_secs = 15
+++
# Ranges: [0-9] and [A-Z]

## Concept

Inside a class, a `-` between two characters means the whole run from one to the other:

- `[0-9]` is any digit;
- `[a-z]` is any lower-case letter, `[A-Z]` any capital;
- runs can share a class: `[A-Za-z]` is any letter, `[a-fx]` is `a` to `f` or `x`.

A class is still one character, so two digits need two classes, one after the other. `[0-99]` doesn't mean "0 to 99": it's the run `0-9` and then `9` again, which is one digit.

A `-` first or last in the class is plain: `[-+]` matches a minus or a plus.

## Example

A school's rooms are a letter from `A` to `D`, then one digit:

```
[A-D][0-9]
```

| Text | Matches? |
| --- | --- |
| `C4` | yes |
| `A0` | yes |
| `E4` | no: `E` is past `D` |
| `C10` | no: two digits |

## Try it

The loading bays at Larkspur's depot are numbered `B` and then two digits.

- Must match: `B07`, `B42`
- Must not match: `B7`, `BA1`, `b07`, `B100`

Write your pattern in `pattern.txt`, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Each digit is its own position, so it needs its own class.

## Check

Mode `whole`. Matches `B07`, `B42` and, hidden, `B00`, `B99`; rejects `B7`, `BA1`, `b07`, `B100` and, hidden, `B0O` (a letter O) and `C07`.
