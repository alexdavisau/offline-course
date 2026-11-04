+++
key = "chmod-octal"
revision = 1
work_area = "terminal"
editable = ["kit/backup.sh", "kit/api.key", "kit/roster.csv"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# chmod with numbers

## Concept

`chmod` also takes a number of three digits, one each for the owner, the group and others, in that order. Each digit adds up the permissions it gives:

| Permission | Worth |
| --- | --- |
| read, `r` | 4 |
| write, `w` | 2 |
| execute, `x` | 1 |

So 7 is `rwx` (4 + 2 + 1), 6 is `rw-` (4 + 2), 5 is `r-x` (4 + 1), 4 is `r--` and 0 is `---`.

```
$ chmod 755 tidy.sh
```

gives the owner `rwx` and the group and others `r-x`. A number always sets all three exactly, like `=`, whatever the file had before. That's why admins often prefer it: one short command, and you know the result.

## Example

```
$ chmod 664 timetable.txt
$ ls -l timetable.txt
-rw-rw-r--  1 sam  staff  96 Nov  3 09:12 timetable.txt
```

6 gives the owner and the group `rw-`; 4 gives others `r--`. Your prompt, paths and columns will look different.

## Try it

Tom's `kit/` folder in your work folder holds three more files. Set each one with a number:

- `kit/backup.sh`: you can read, change and run it; the group can read and run it; others get nothing.
- `kit/api.key`: you can read and change it; nobody else gets anything.
- `kit/roster.csv`: you can read and change it; the group can read it; others get nothing.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

Work out one digit at a time, owner first: add 4 for read, 2 for write and 1 for execute.

## Check

The files' permissions must now be `kit/backup.sh` `-rwxr-x---` (750), `kit/api.key` `-rw-------` (600) and `kit/roster.csv` `-rw-r-----` (640). Each wrong file gets its own message naming what it should be. If every file shows `-rwxrwxrwx`, the message points to the Windows steps in **chmod: changing permissions**.
