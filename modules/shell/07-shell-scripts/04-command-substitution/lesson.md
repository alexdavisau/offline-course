+++
key = "command-substitution"
revision = 1
work_area = "editor"
editable = ["count.sh", "orders.txt"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
timeout_secs = 10

[run]
cmd = ["sh", "-c", "exec bash \"$WORK_DIR/count.sh\""]
+++
# A command's output in a variable: $(…)

## Concept

`$(command)` runs the command and puts what it prints in its place. So a variable can hold a command's output:

```
today=$(date +%Y-%m-%d)
members=$(wc -l < members.txt)
```

`date +%Y-%m-%d` prints today's date as `2026-11-04`.

`<` feeds a file to a command's input, as if it were typed in. `wc -l members.txt` names the file in its answer (`42 members.txt`); `wc -l < members.txt` only reads it, so it prints just the number.

On a Mac, `wc` pads its number with spaces, so `"$members"` may read `      42`. That's fine: the number is the same.

## Example

```
#!/usr/bin/env bash
books=$(wc -l < loans.txt)
echo "Books out: $books"
```

Press **Run**, and it prints `Books out: 17` (on a Mac, `Books out:       17`).

## Try it

Your work folder holds `orders.txt`, one order per line. Make `count.sh` print one line:

```
orders.txt has N lines
```

where N is the number of lines in `orders.txt`, counted by `wc -l`, not typed in. Press **Run** to try it, then press **Check**. Press **Reset** to go back to the starting files.

## Hint

If the line has `orders.txt` in it twice, `wc` printed the file's name too: feed the file in with `<`.

## Check

The check runs a copy of `count.sh` with `bash`, then runs it again with a longer `orders.txt` in the copy. Each time the line must read `orders.txt has N lines` with the right N. Runs of spaces are made single before comparing, so a Mac's padded number passes.

Mistakes and their messages: the number typed in (the longer file gives the same number); `wc -l orders.txt` without `<` (the file's name in the line twice); another wording.
