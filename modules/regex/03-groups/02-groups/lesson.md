+++
key = "groups"
work_area = "editor"
editable = ["pattern.txt"]

[check]
type = "python"
script = "../../_lib/regexcheck.py"
timeout_secs = 15
+++
# Grouping: ( )

## Concept

Brackets make a **group**: a part of the pattern that counts as one item. Whatever comes straight after the closing bracket applies to the whole group.

- `(ab)+` repeats `ab`: it matches `ab` and `abab`, where `ab+` would repeat only the `b`.
- `(-[0-9]{2})?` makes the hyphen and both digits optional together: all three or none.
- A `|` inside a group stays inside it: `^(cat|dog)s$` matches `cats` and `dogs`, with the anchors and the `s` shared by both alternatives.

To match a bracket itself, escape it: `\(` and `\)`.

## Example

A sports club records each runner's lap times as whole seconds separated by commas. The group `(,[0-9]+)` is a comma and its number, repeated any number of times:

```
^[0-9]+(,[0-9]+)*$
```

| Text | Matches? |
| --- | --- |
| `71` | yes: the group repeated zero times |
| `71,68,70` | yes |
| `71,,68` | no: a comma must have its number |
| `71,68,` | no |

## Try it

Ben Tasker's depot readings record times as `HH:MM`, sometimes with seconds as well, `HH:MM:SS`. A valid line is exactly one such time, with two digits in each part.

- Must match: `09:30`, `17:45:20`
- Must not match: `9:30`, `09:30:5`, `09:30:`

Write your pattern in `pattern.txt`, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

The colon and the seconds come together or not at all: put both in one group.

## Check

Mode `find`, so pin both ends. Matches `09:30`, `17:45:20` and, hidden, `00:00`, `23:59:59`; rejects `9:30`, `09:30:5`, `09:30:` and, hidden, `09:3045` (seconds without their colon), `09:30:15:20`, `09:3O` (a letter O), `at 09:30` and `09:30 ` (a space at the end). `^[0-9]{2}(:[0-9]{2}){1,2}$` passes too.
