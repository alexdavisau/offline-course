+++
key = "what-is-a-glob"
revision = 1
work_area = "answer"

[check]
type = "answer"
expected = "2"
match = "number"
hint = "a pattern must match the whole name, so *.txt matches only names that end in .txt."
+++
# Patterns: * and ?

## Concept

A **pattern** (also called a **glob**) is a word that stands for several file names at once. Two characters do the work:

- `*` stands for any run of characters, including none;
- `?` stands for exactly one character.

So `*.csv` means "every name that ends in `.csv`", and `day?.log` matches `day1.log` and `day2.log`, but not `day10.log`.

A pattern has to match the **whole** name. And it's the shell, not the command, that reads it: before the command runs, the shell swaps the pattern for the matching names in that folder. `rm *.tmp` reaches `rm` as `rm a.tmp b.tmp`.

If no name matches, shells differ. Some (zsh, on a Mac) stop with `no matches found`; others (bash) pass the pattern on unchanged, and the command then can't find a file of that name.

## Example

A folder holds `shed.png`, `rake.png`, `rake.jpg` and `plans.pdf`.

- `*.png` matches 2 names: `shed.png` and `rake.png`.
- `rake.*` matches 2: `rake.png` and `rake.jpg`.
- `p????.pdf` matches 1: `plans.pdf` (`p`, four more characters, then `.pdf`).

## Try it

A folder holds these five files:

```
report.txt
notes.txt
cat.jpg
dog.jpeg
list.txt.bak
```

How many names does the pattern `*.txt` match? Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 2 (`report.txt` and `notes.txt`); `2`, `2.0`, `two` and `2 files` pass. `3` counts `list.txt.bak`, which doesn't end in `.txt`; `5` counts every name.
