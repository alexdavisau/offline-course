+++
key = "mask-with-sed"
work_area = "terminal"
editable = ["customers.csv"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
timeout_secs = 10
+++
# Mask with sed

## Concept

To mask one field of a CSV file with `sed -E`, describe the field's **shape**, not its place: counting commas breaks on a quoted field holding one (`"Lee, Ann"`), or in a file with other columns.

- **Put the commas round it** in the pattern, and back in the replacement, so it matches only a whole field, never the digits inside an id or a postcode.
- **Pin down what it starts with and how long it is**: `[0-9 ]{4,6}` is four to six digits or spaces.
- **Capture what you keep** in a group, and write the stars yourself: `*` is an ordinary character in a replacement.

```
$ sed -E 's/,7[0-9]{5}([0-9]{2}),/,######\1,/' staff.csv
```

turns the field `,73315208,` into `,######08,` and leaves `,2208,` alone.

Save such a command with `printf '%s\n' '...' > file`: some shells' `echo` turns `\1` into a control character; `printf` writes it exactly.

## Example

A library hides members' card numbers, eight digits starting with 4, sometimes written as two groups of four, showing the last two:

```
$ cat members.csv
17,Ann Moss,4100 2345,3051
18,Bo Li,41007712,3052
$ sed -E 's/,4[0-9 ]{5,6}([0-9]{2}),/,******\1,/' members.csv
17,Ann Moss,******45,3051
18,Bo Li,******12,3052
```

Your prompt and paths will look different.

## Try it

`customers.csv` is Lucia's customer list, 40 rows, which goes each night to the call-centre contractor who answers Larkspur's phones. Staff there confirm a caller by the last digits of their number; they never need the whole number.

A phone number is a **whole field** of ten digits starting with 0, written with no spaces or with single spaces between groups (`0491 570 006`, `02 5550 1234`). Show it as **seven stars and its last three digits**, spaces dropped: `0491 570 006` becomes `*******006`. Leave everything else as it is: ids, postcodes and order numbers, and rows with no phone. Some names hold a comma, inside quotes.

1. Save your command for `sed -E` (the part inside the quotes, starting `s/`) on one line in `mask.txt`, with `printf`. The check also runs it on another customer list, with other columns in another order.
2. Save the masked copy in `customers-masked.csv`, with `sed -E "$(cat mask.txt)" customers.csv > customers-masked.csv`. Leave `customers.csv` as it is.

Press **Check** when both files are saved. Press **Reset** to start again.

## Hint

If a row comes out wrong, compare it with the rule: is its phone written with spaces, is its name quoted, or does another field start with 0? The check's message names the field.

## Check

Two things are checked. `mask.txt` must hold one line, a command for `sed -E`, which the check runs on probe rows one at a time and on a customer list the learner never sees (`check-data/customers.csv`: 14 rows with an eight-digit old account number starting with 0 and then the phone, two quoted names, an empty phone beside Alice Springs' postcode 0870 and a phone beside Darwin's 0810), then on `customers.csv` itself. Every phone must become seven stars and its last three digits, and nothing else may change. The probes are a mobile without spaces, a mobile with them (`0491 574 632`), a landline with and without them, an empty phone, an empty phone beside Darwin's postcode 0800, a quoted name holding a comma, a phone in the second column, and an old account number, `04018822`, before the phone. A wrong probe's message names the field that went wrong: a changed id, name, postcode or account number (a command that masks every run of digits, drops every space, takes 0800 for a phone, or doesn't pin the length, as `,0[0-9 ]+([0-9]{3}),` doesn't), a phone left as it was (no spaces allowed, or found by counting commas), an empty phone given stars, the wrong number of stars, spaces kept, or a comma lost. A command that works on `customers.csv` but not on the probes, such as a list of this file's numbers, is told so. The whole line saved, quotes round the command, a control character (an `echo` that turned `\1` into one), `\d`, `\w`, `\s` or `\b`, and a command sed can't read each fail with their own message.

`customers-masked.csv` must be `customers.csv` with the 37 phones masked (`0491 571 491` becomes `*******491`, `0770108479` becomes `*******479`) and the three empty phones left empty; carriage returns and blanks at line ends are allowed. A missing or empty file, a copy of `customers.csv`, a missing header, missing rows, and a changed `customers.csv` (`sed -i`) each fail with their own message, and a file made by a wrong command is told to fix the command first.

It draws on: Tokenisation and de-identification (masking, from Security basics); the Regex course's sed -E groups and counted repetition; the Shell course's redirection.
