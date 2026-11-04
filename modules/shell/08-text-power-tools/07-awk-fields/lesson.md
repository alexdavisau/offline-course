+++
key = "awk-fields"
revision = 1
work_area = "terminal"
editable = ["logs/auth.log"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# awk: printing fields

## Concept

Lines don't always have the same number of fields, but they often end the same way. Then count from the **end**: `NF` is the number of fields, so `$(NF-1)` is the one before the last, `$(NF-2)` the one before that, and so on.

```
awk '{ print $(NF-1) }' trips.txt
```

The brackets matter. `$NF-1` is the last field's value minus 1, not a field at all, so for a word it prints `-1`.

## Example

```
$ cat loans.txt
Ana borrowed Dune due Friday
Sam Lee borrowed Emma due Monday
$ awk '{ print $(NF-2) }' loans.txt
Dune
Emma
```

`$3` would print `Dune` and then `borrowed`, since Sam's name is two words. Your prompt and paths will look different.

## Try it

`logs/auth.log` is the tracking server's SSH log. Each `Failed password` line names the address the attempt came from, then `port`, a number and `ssh2`.

Save the address of each `Failed password` line, one per line, in the log's order, in a new file, `attackers.txt`.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

The `invalid user` lines have two more words in the middle than the others, so the address isn't always in the same field from the left. It is from the right.

## Check

`attackers.txt` must hold the 9 addresses of the `Failed password` lines, in the log's order, repeats included (written into the check).

Mistakes and their messages: `$9` (on the `invalid user` lines that's the username); `$NF-3` without brackets (every line reads `-3`); every line of the log, not only the `Failed password` ones; sorted or with repeats removed.
