+++
key = "append"
revision = 1
work_area = "terminal"
editable = ["shift-notes.txt"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# Adding to a file: >>

## Concept

`>` replaces a file's contents. To **add** to the end instead, use `>>`:

```
$ echo "milk" >> list.txt
```

`>>` puts the new output after the lines already in the file, and leaves those lines alone. If the file doesn't exist yet, `>>` creates it, just as `>` does.

A notebook you keep adding to, such as a log, is a job for `>>`. One slip to `>` wipes everything before it, so check the line before you press Enter.

Text with spaces goes in double quotes, so `echo` gets it as one piece.

## Example

`jobs.txt` holds one line, `water the plants`:

```
$ echo "feed the cat" >> jobs.txt
$ cat jobs.txt
water the plants
feed the cat
```

Your prompt and paths will look different.

## Try it

Your work folder holds `shift-notes.txt`, the night shift's notes, with two lines in it. Add a third line at the end, exactly:

```
14:00 handover to Ben
```

Keep the two lines that are already there. Use `cat shift-notes.txt` to see the result.

Press **Check** when you're done. Press **Reset** to put the file back as it was.

## Hint

Two `>` signs, not one. If the first lines have gone, press **Reset** and try again.

## Check

`shift-notes.txt` must hold its two starting lines (written into the check), unchanged and in order, then `14:00 handover to Ben` as the third and last line.

Mistakes and their messages: `>` instead of `>>` (only the new line is left: "`>>` adds, `>` replaces"); the line added twice; a different line added; the starting lines changed.
