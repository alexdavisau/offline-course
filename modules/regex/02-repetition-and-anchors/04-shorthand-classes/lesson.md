+++
key = "shorthand-classes"
work_area = "editor"
editable = ["pattern.txt"]

[check]
type = "python"
script = "../../_lib/regexcheck.py"
timeout_secs = 15
+++
# Shortcuts: \d, \w and \s

## Concept

Three classes are common enough to have short names:

| Shortcut | Matches one | Capital form |
| --- | --- | --- |
| `\d` | digit | `\D`: anything but a digit |
| `\w` | word character: a letter, digit or underscore | `\W`: anything else |
| `\s` | blank: a space, a tab or a line break | `\S`: anything but a blank |

They repeat like any class: `\w+` is a run of word characters.

In Python they go further than `[0-9]` and `[A-Za-z0-9_]`: `\d` also matches digits from other scripts, such as the Arabic-Indic `٣`, and `\w` letters such as `é`. When only 0 to 9 will do, write `[0-9]`.

grep and sed don't all understand these shortcuts; **Regex in real tools** shows what they use instead.

## Example

A sports club's score lines are a team name, a blank, then the score:

```
\w+\s\d+
```

| Text | Matches? |
| --- | --- |
| `Hawks 12` | yes |
| `Hawks_2 7` | yes: `_` is a word character |
| `Hawks` | no: no blank or score |
| `Hawks: 12` | no: `:` isn't a word character |

## Try it

Larkspur's web logs record who did what as `user_id=` and then the user's ID: one or more word characters.

- Must match: `user_id=kmori`, `user_id=btasker_2`
- Must not match: `user_id=`, `user_id=ab-c`

Write your pattern in `pattern.txt`, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

An ID can't be empty, and a hyphen isn't a word character.

## Check

Mode `whole`. Matches `user_id=kmori`, `user_id=btasker_2` and, hidden, `user_id=42`, `user_id=JAdeyemi`; rejects `user_id=`, `user_id=ab-c` and, hidden, `user_id=kmori tellery` (a space), `user_id=kmori.` and `user_id=k^mori`. `[A-Za-z0-9_]+` passes as well as `\w+`.
