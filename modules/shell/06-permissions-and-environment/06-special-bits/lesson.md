+++
key = "special-bits"
revision = 1
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = "Which of these runs with its owner's permissions, whoever starts it?"
hint = "look for a letter other than x in the owner's execute place."

[[check.items.options]]
text = "`-rwxr-xr-x`"
why = "An ordinary program: it runs with the permissions of whoever starts it."

[[check.items.options]]
text = "`-rwsr-xr-x`"
correct = true
why = "The `s` in the owner's execute place is SUID: the program runs as its owner."

[[check.items.options]]
text = "`drwxrwxrwt`"
why = "The `t` is the sticky bit on a shared folder: only a file's owner may delete it there."

[[check.items.options]]
text = "`-rw-r--r--`"
why = "Nobody can run this file at all."
+++
# SUID, SGID and the sticky bit

## Concept

Three extra bits can sit in a mode. You'll mostly meet them when looking for trouble, so learn to spot them:

- **SUID** (set user ID): an `s` in the owner's execute place, `-rwsr-xr-x`. The program runs as its **owner**, not as whoever started it. `passwd` needs this to change a protected file. A SUID program owned by the administrator account, `root`, runs as `root`, so an unexpected one deserves a close look.
- **SGID** (set group ID): an `s` in the group's execute place. The program runs with the file's group.
- **Sticky**: a `t` in others' execute place on a shared folder such as `/tmp`, `drwxrwxrwt`. Anyone may add files, but only a file's owner may delete it.

As numbers they're a fourth digit in front: 4000 SUID, 2000 SGID, 1000 sticky. `find -perm -4000` finds SUID files: more on `-perm` soon.

## Example

```
$ ls -ld /tmp/
drwxrwxrwt  12 root  wheel  384 Nov  3 09:12 /tmp/
```

The `t` at the end: everyone may write in `/tmp`, but nobody can delete another person's files. The `/` at the end matters on a Mac, where `/tmp` is a link to the real folder. Your columns will look different.

## Try it

Pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

Choice (b): `-rwsr-xr-x`, the `s` in the owner's execute place. The sticky `t` in (c) protects files in a shared folder; it doesn't change who a program runs as.
