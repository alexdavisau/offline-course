+++
key = "what-are-stdout-and-stderr"
revision = 1
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = "`menu.txt` exists and `missing.txt` doesn't. You run `cat menu.txt missing.txt > both.txt`. What ends up in `both.txt`?"
hint = "> catches only one of the two kinds of output."

[[check.items.options]]
text = "menu.txt's lines"
correct = true
why = "cat's results, menu.txt's lines, are standard output, which > catches. The complaint about missing.txt is standard error, so it shows on the screen instead."

[[check.items.options]]
text = "menu.txt's lines and the error about missing.txt"
why = "The error goes to standard error, which > doesn't catch."

[[check.items.options]]
text = "only the error about missing.txt"

[[check.items.options]]
text = "nothing: the command failed"
why = "cat still prints the file it could read; only the missing one fails."
+++
# Two kinds of output

## Concept

Every command has two ways to print:

- **standard output** (often "stdout"), for its results: the lines of a file, a count, a list of names;
- **standard error** ("stderr"), for errors and warnings: a file it couldn't find, a folder it couldn't open.

In a terminal both show on the screen, mixed together, so they look the same. They are different streams, though, and the shell can send each one somewhere else.

`>` catches **only standard output**. Errors still come to the screen, which is usually what you want: if something went wrong, you see it, and the file holds only real results.

The exact wording of an error differs from system to system, so this course never asks you to match it.

## Example

`nothere` doesn't exist:

```
$ ls nothere > list.txt
ls: nothere: No such file or directory
$ cat list.txt
$
```

The error shows on the screen, because it's standard error. `list.txt` is still made, because `>` creates its file before the command runs, but it's empty: `ls` had no results to print. Your prompt, paths and error wording will look different.

## Try it

Pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

Choice (a): `menu.txt`'s lines. `>` catches standard output only, so the error about `missing.txt` stays on the screen.
