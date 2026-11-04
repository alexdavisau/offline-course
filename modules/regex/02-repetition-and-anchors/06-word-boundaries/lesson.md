+++
key = "word-boundaries"
work_area = "editor"
editable = ["pattern.txt"]

[check]
type = "python"
script = "../../_lib/regexcheck.py"
timeout_secs = 15
+++
# \b: whole words

## Concept

`\b` is an anchor for the edge of a word: the position between a word character (a letter, digit or underscore) and anything else. The start and end of the line count as "anything else".

So `\bcat\b` finds `cat` only as a whole word: there must be no word character just before it and none just after. It finds the `cat` in `the cat sat` and in `cat.`, but not in `bobcat` or `cats`.

Write one backslash. `pattern.txt` is plain text, not a string in a program, so there is nothing to double: `\\b` would mean a backslash followed by `b`.

## Example

A school timetable searched for the subject `art`:

| Text | `\bart\b` | `art` |
| --- | --- | --- |
| `art room 4` | yes | yes |
| `Year 9: art` | yes | yes |
| `start of term` | no | yes |
| `party` | no | yes |

## Try it

Tom Ellery wants every line of a server log that mentions the user `root` as a word, not as part of a longer word.

- Must match: `user root logged in`, `root:x:0:0`
- Must not match: `chroot`, `rooted`, `roots`

Write your pattern in `pattern.txt`, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

A word can have something attached at either end, so both ends need an edge.

## Check

Mode `find`. Matches `user root logged in`, `root:x:0:0` and, hidden, `login by root`, `(root)`; rejects `chroot`, `rooted`, `roots` and, hidden, `root_backup` (an underscore is a word character, so that's one word).
