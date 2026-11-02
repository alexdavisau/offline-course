+++
key = "head"
revision = 1
work_area = "terminal"
needs_setup = "get-set-up"
editable = ["logs/access.log"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# head: the first lines

## Concept

A log file can hold thousands of lines, far too many for `cat`. `head` prints only the **first** lines of a file:

```
$ head -n 3 diary.txt
```

prints the first 3 lines of `diary.txt`. `-n` means "this many lines", and the number goes straight after it. Without `-n`, `head` prints the first 10.

A word starting with `-`, like `-n`, is an **option**: it changes how the command works, and it goes before the file's name.

`head` only reads the file: the file itself stays exactly as it was. Add `>` and a file name to save the lines instead of printing them.

## Example

```
$ head -n 2 menu.txt
pancakes 12.50
eggs on toast 14.00
$ head -n 2 menu.txt > specials.txt
```

The second line prints nothing: the same two lines went into `specials.txt`.

Your prompt and paths will look different.

## Try it

Tom Ellery, the IT lead at Larkspur Freight, wants a quick look at the tracking website's log before he reads the rest. Your work folder holds `logs/access.log`, one line per visit to the site.

Save the **first 4 lines** of `logs/access.log` in a new file, `first.txt`, in the work folder. Look at them with `cat first.txt`.

Press **Check** when you're done. Press **Reset** to start again from the starting files.

## Hint

Put the number straight after `-n`, then the log's path, then `>` and the new file's name.

## Check

`first.txt` must hold exactly the first 4 lines of the log, in order (spaces at line ends and blank lines at the end are ignored). The lines are written into the check, not read from the log. `head -4`, the older spelling, passes too.

Mistakes and their messages: 10 lines (no `-n`); the last 4 lines (used `tail`); some other number of lines; `first.txt` missing or empty.
