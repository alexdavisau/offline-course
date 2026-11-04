+++
key = "grep-extended"
work_area = "terminal"
editable = ["logs/app.log"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# grep -E and grep -o

## Concept

Plain `grep` reads the POSIX basic flavour, where `{4}`, `+` and `( )` are ordinary characters. **`-E`** switches it to the extended flavour, so the counts, groups and `|` from earlier in this course work as you know them.

**`-o`** changes what grep prints: only the part of each line that matched, each match on its own line. A line with three matches gives three lines; a line with none gives nothing.

```
$ grep -oE '[A-Z]{3}-[0-9]+' notes.txt
```

Keep patterns in single quotes, and use `[0-9]` or `[[:digit:]]` for a digit. `\d` is the trap: GNU grep on Linux reads `grep -E '\d'` as a plain `d` and finds nothing, without an error. `grep -P` understands `\d`, but only GNU grep has `-P`: macOS's grep refuses it.

## Example

A library's loan notes, and the shelf numbers in them:

```
$ cat loans.txt
Ana borrowed 823.91 and 641.5 on Monday
Ben returned 005.13
Chloe paid 2.50
$ grep -oE '[0-9]{3}\.[0-9]+' loans.txt
823.91
641.5
005.13
```

Your prompt and paths will look different.

## Try it

`logs/app.log` is a night of Larkspur's tracker log. Every line starts with an ISO timestamp such as `2026-11-02T22:14:07+11:00`, and some messages hold another ISO date, such as a delivery day.

Save **every ISO date** in the log (`2026-11-04`: four digits, a hyphen, two digits, a hyphen, two digits) in a new file, `dates.txt`: one per line, in the order they appear, repeats included. The date at the start of a timestamp counts. Leave `logs/app.log` as it is.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

The log also holds an invoice number, a phone number, a version and a date written `03/11/2026`, which isn't ISO: count the digits in each part.

## Check

`dates.txt` must hold the 12 ISO dates of `logs/app.log`, one per line, in order (written into the check), and `logs/app.log` must be unchanged.

Mistakes and their messages: no `-o` (whole lines); `\d` with `grep -E` on Linux, no `-E`, or `-P` on a Mac (nothing found); `grep -r` on the folder (each line starts with the file name); a pattern loose enough to catch the invoice, phone or version number; `^` in the pattern (only the timestamps' dates); `-w` or a `\b` after the date (the timestamps' dates are missed, since a `T` follows them); `-n` (each line starts with a line number); `-c` (a count instead of the dates); `sort` or `uniq` (repeats lost). `grep -P` gives the right file on Linux, and the check can't tell what you typed: it still fails on a Mac.
