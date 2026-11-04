+++
key = "what-are-flavours"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = "Choose 2: which patterns find a 4-digit number with `grep -E` on both a Mac and Linux?"
hint = "grep -E speaks the POSIX extended flavour: think about what Python has that it doesn't."

[[check.items.options]]
text = "`[0-9]{4}`"
correct = true
why = "A range and a count are in every flavour, POSIX extended included."

[[check.items.options]]
text = "`[[:digit:]]{4}`"
correct = true
why = "`[[:digit:]]` is POSIX's own name for a digit, and `grep -E` knows it on both systems."

[[check.items.options]]
text = "`\\d{4}`"
why = "`\\d` is Python's shortcut. GNU grep -E reads it as a plain `d`, so on Linux it finds `dddd`, not digits."

[[check.items.options]]
text = "`(?:[0-9]){4}`"
why = "POSIX has no non-capturing groups: GNU grep finds nothing (newer versions also warn about the `?`), and macOS's grep refuses the pattern."
+++
# One idea, several flavours

## Concept

Every pattern so far has been in Python's **flavour**. Other tools read patterns too, mostly the same way, but not quite:

- **POSIX extended**: `grep -E`, `sed -E` and awk, on macOS and Linux alike.
- **POSIX basic**: plain `grep` and `sed`, without `-E`. Here `+ ? | ( ) { }` aren't special; GNU's tools take some with a backslash (`\+`), macOS's not all.
- **Others**: PCRE (`grep -P`, Linux only), JavaScript, Rust and Vim.

A pattern that works with `grep -E` and `sed -E` on both systems uses `[0-9]` or `[[:digit:]]` for a digit and `[[:space:]]` for a blank, and `grep -i` to ignore case. It has no `\d`, `\w` or `\s`, no lazy `*?`, no lookahead and no named groups.

This chapter builds on the Shell course's **Pipes and filters**, where grep was introduced, and **Text power tools**, where sed was.

## Example

The same ideas in the two flavours (in Python, `[[:space:]]` isn't a blank at all: it's a class of the characters `[ : s p a c e`, followed by `]`):

| Idea | Python | `grep -E` and `sed -E` |
| --- | --- | --- |
| a word character | `\w` | `[[:alnum:]_]` |
| one blank | `\s` | `[[:space:]]` |
| ignore case | `(?i)` at the start | `grep -i` |
| as few as possible | `.*?` | none |
| a named group | `(?P<day>…)` | none: groups are only numbered (PCRE, `grep -P`, and JavaScript write `(?<day>…)`) |

## Try it

Pick two answers, then press **Check**. Press **Reset** to clear your picks.

## Check

Choice (a) and (b): `[0-9]{4}` and `[[:digit:]]{4}`. `\d` is Python's shortcut, which GNU grep reads as a plain `d`, and `(?:…)` is a Python group that POSIX doesn't have.
