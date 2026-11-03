+++
key = "spaces-in-names"
revision = 1
work_area = "answer"

[check]
type = "answer"
expected = "3"
match = "number"
hint = "xargs splits at every space as well as at every new line."
+++
# The spaces trap

## Concept

`xargs` splits what it reads into words at **every space**, not only at the ends of lines. That's fine for names like `notes.txt`, and a trap for names with spaces in them, which are common on shared drives.

The name `old notes.tmp` reaches `rm` as two arguments, `old` and `notes.tmp`. Neither is a real file, so `rm` complains and deletes nothing. Worse, if a file called `old` did exist, it would be deleted.

The next lesson shows the fix.

## Example

`find` prints one name, `my file.txt`. `xargs` splits it at the space, so the command gets **2** arguments: `my` and `file.txt`.

## Try it

`find` prints two names, one per line:

```
old notes.tmp
draft.tmp
```

Piped into `xargs rm`, how many arguments does `rm` get? Type the number (a whole number), then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 3: `old`, `notes.tmp` and `draft.tmp`. `2` is what you'd hope for.
