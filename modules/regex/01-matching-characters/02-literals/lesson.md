+++
key = "literals"
work_area = "editor"
editable = ["pattern.txt"]

[check]
type = "python"
script = "../../_lib/regexcheck.py"
timeout_secs = 15
+++
# Plain characters

## Concept

Letters, digits and spaces are **plain characters**: each one in a pattern must match the same character in the text, exactly. One space matches one space, not two.

In these lessons your pattern goes in `pattern.txt`, in the editor, on a line of its own:

- lines starting with `#` are notes for you, and the check skips them, as it skips blank lines;
- spaces at the start and end of the pattern's line are ignored; spaces between characters count (**Writing a class**, later in this chapter, shows how to match one at an end).

**Check** saves the file and tries your pattern on sample texts: some it must match, some it must not. It reports up to three samples that went wrong. The lesson lists most samples; a few more are hidden, and a hidden one is named when it goes wrong.

## Example

A library's hold shelf shows `Ready to collect`. This `pattern.txt` matches that text and nothing else:

```
# the hold shelf's status
Ready to collect
```

| Text | Matches? |
| --- | --- |
| `Ready to collect` | yes |
| `ready to collect` | no: `r` isn't `R` |
| `Ready to  collect` | no: two spaces |
| `Ready to collect!` | no: `!` is extra |

## Try it

Larkspur Freight's tracking site shows each parcel's status. Tom Ellery, the IT lead, wants a pattern for one status, `Out for delivery`, exactly.

- Must match: `Out for delivery`
- Must not match: `out for delivery`, `Out for  delivery` (two spaces), `Out for delivery.`

Write your pattern in `pattern.txt`, below the notes, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Copy the status exactly: a capital `O`, one space between the words, and nothing after the last word.

## Check

Mode `whole`. Matches `Out for delivery`; rejects `out for delivery`, `Out for  delivery`, `Out for delivery.` and, hidden, `Out for delivery today`.
