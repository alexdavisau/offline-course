+++
key = "sed-extended"
work_area = "terminal"
editable = ["deliveries.txt"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# sed -E: rearranging with groups

## Concept

`sed -E` reads the extended flavour, as `grep -E` does. Its groups capture, as Python's do, and the replacement can put back what each group matched: `\1` for the first group, `\2` for the second, in any order, as often as you like.

```
$ sed -E 's/([a-z]+)=([0-9]+)/\2 \1/' settings.txt
```

This turns `size=12` into `12 size`. The text around the groups that the pattern matched is replaced too, so `=` is gone unless the replacement writes it again.

`-E` works in GNU sed and macOS's sed. `-r` is GNU's older spelling, which not every sed takes. When the text holds `/`, use another separator, such as `#`, so nothing needs escaping. And never `-i`, which changes the file itself, with options that differ between macOS and Linux: write to a new file with `>`.

## Example

A school's term dates, rewritten year first:

```
$ cat terms.txt
Term 4, 2026: exams
Term 1, 2027: enrolments
$ sed -E 's#Term ([0-9]), ([0-9]{4})#\2 T\1#' terms.txt
2026 T4: exams
2027 T1: enrolments
```

Your prompt and paths will look different.

## Try it

`deliveries.txt` is Larkspur's delivery list, with dates written the Australian way, day first: `03/11/2026` is 3 November 2026. Tom wants ISO dates, `2026-11-03`, so the list sorts in date order.

Save a copy in a new file, `deliveries-iso.txt`, with every date written `yyyy-mm-dd` and everything else unchanged. Leave `deliveries.txt` as it is.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

Three groups, one each for the day, the month and the year; then put them back in a new order. One line has two dates, and one has a slash that isn't in a date.

## Check

`deliveries-iso.txt` must hold the 5 lines of `deliveries.txt` with every `dd/mm/yyyy` date written `yyyy-mm-dd` (written into the check), and `deliveries.txt` must be unchanged.

Mistakes and their messages: the day and month swapped; the year left last; no `g` (the second date on a line stays); every `/` replaced (`3/4` changes too); nothing replaced (`\d` in GNU sed); no `-E`, so `\1` refers to nothing and sed stops with an error; `sed -i` (the original changes). Both `#` and an escaped `\/` as the separator pass, and so do `[[:digit:]]` and `[0-9]`.
