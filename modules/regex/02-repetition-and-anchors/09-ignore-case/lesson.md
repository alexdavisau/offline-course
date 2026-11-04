+++
key = "ignore-case"
work_area = "editor"
editable = ["pattern.txt"]

[check]
type = "python"
script = "../../_lib/regexcheck.py"
timeout_secs = 15
+++
# (?i): any mix of capitals

## Concept

Capitals count in a pattern: `error` doesn't match `Error`. Writing `[Ee][Rr][Rr][Oo][Rr]` works, but it's hard to read.

`(?i)` at the very start of a pattern turns on **ignore case**: every letter in the rest of the pattern then matches its capital and its lower-case form. `(?i)ok` matches `ok`, `OK` and `Ok`.

It must be the first thing in the pattern, before even `^`. Python 3.11 and later refuse it anywhere else, with the message "global flags not at the start of the expression".

grep turns on ignore case with an option instead; **Regex in real tools** shows how.

## Example

```
(?i)gr[ae]y
```

| Text | Matches? |
| --- | --- |
| `grey` | yes |
| `GREY` | yes |
| `Gray` | yes |
| `green` | no |

## Try it

Larkspur's servers log messages in any mix of capitals. Tom Ellery wants the lines that **start** with the word error, however it's written.

- Must match: `ERROR disk full`, `Error: retry`
- Must not match: `errors: 0`, `no error`

Write your pattern in `pattern.txt`, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

`errors` starts with `error` too, so say where the word must end.

## Check

Mode `find`. Matches `ERROR disk full`, `Error: retry` and, hidden, `error`, `eRRoR 42`; rejects `errors: 0`, `no error` and, hidden, `errored at 03:00`, `Errors found`. `^[Ee][Rr][Rr][Oo][Rr]\b` passes too.
