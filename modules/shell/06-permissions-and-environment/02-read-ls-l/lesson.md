+++
key = "read-ls-l"
revision = 1
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = """
Tom's folder, listed with `ls -l` (the size and date columns are left out):

```
-rw-r--r--  tellery  ops  handover.txt
-rw-rw-rw-  tellery  ops  rota.csv
-rwxr-x---  tellery  ops  backup.sh
drwxrwxrwx  tellery  ops  drop
drwxr-x---  tellery  ops  scans
-rw-------  tellery  ops  api.key
```

Which two can anyone on the computer change?"""
hint = "anyone means others: look at the last three of the ten characters."

[[check.items.options]]
text = "`handover.txt`"
why = "Others have `r--`: they can read it, not change it."

[[check.items.options]]
text = "`rota.csv`"
correct = true
why = "Others have `rw-`, so anyone can change the file."

[[check.items.options]]
text = "`backup.sh`"
why = "Others have `---`: nothing at all."

[[check.items.options]]
text = "`drop`"
correct = true
why = "A folder with `rwx` for others lets anyone add or delete files in it."

[[check.items.options]]
text = "`scans`"

[[check.items.options]]
text = "`api.key`"
why = "Only the owner can read or change it."
+++
# Reading ls -l

## Concept

`ls -l` (long listing) shows a file's permissions as its first 10 characters:

```
-rwxr-x---
```

- Character 1 is the **type**: `-` for a file, `d` for a folder.
- Then three groups of three, for the **owner**, the **group** and **others**, always in that order and always `r`, `w`, `x` in that order. A letter means yes; a `-` in its place means no.

So `rwx` `r-x` `---` reads: the owner may read, write and run it; the group may read and run it; others may do nothing.

Two of the columns after it name the **owner** and the **group**. The other columns (sizes, dates) differ between systems, so this course never compares them.

Some systems add `@`, `+` or `.` straight after the ten characters, to say the file has extra settings. Ignore it.

## Example

```
$ ls -l returns.txt
-rw-r-----  1 mia  staff  210 Nov  3 09:12 returns.txt
```

A file (`-`) owned by `mia`, in the group `staff`. Mia can read and write it (`rw-`), the group can read it (`r--`), and others get nothing (`---`). Your prompt, paths and columns will look different.

## Try it

Choose 2 answers, then press **Check**. Press **Reset** to clear your picks.

## Check

Choices (b) and (d): `rota.csv` (`-rw-rw-rw-`, others may write it) and the folder `drop` (`drwxrwxrwx`, others may add and delete files in it). The listing is printed in the lesson rather than run, because real `ls -l` columns differ between systems.
