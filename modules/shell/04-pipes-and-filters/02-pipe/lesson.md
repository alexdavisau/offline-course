+++
key = "pipe"
revision = 1
work_area = "terminal"
needs_setup = "get-set-up"
editable = ["photos/dock/bay-01.jpg", "photos/dock/bay-02.jpg", "photos/dock/bay-03.jpg", "photos/dock/bay-04.jpg", "photos/dock/bay-05.jpg", "photos/dock/bay-06.jpg", "photos/dock/bay-07.jpg", "photos/dock/bay-08.jpg", "photos/dock/bay-09.jpg", "photos/dock/bay-10.jpg", "photos/dock/bay-11.jpg", "photos/dock/bay-12.jpg", "photos/dock/bay-13.jpg", "photos/dock/bay-14.jpg", "photos/dock/bay-15.jpg", "photos/dock/bay-16.jpg", "photos/dock/bay-17.jpg", "photos/dock/bay-18.jpg", "photos/dock/bay-19.jpg", "photos/dock/bay-20.jpg", "photos/dock/bay-21.jpg", "photos/dock/bay-22.jpg", "photos/dock/bay-23.jpg"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# Your first pipe

## Concept

Type `|` between two commands to pipe the first into the second. A `>` at the very end saves what the **last** command prints:

```
$ ls letters | wc -l > letter-count.txt
```

Read it left to right: `ls` lists `letters`, `wc -l` counts the lines it's given, and `>` saves the count.

When `ls` prints into a pipe instead of onto the screen, it puts **one name per line**, so counting lines counts names. With no file name to read, `wc` prints the number alone.

## Example

```
$ ls recipes
cakes.txt  pies.txt  soups.txt
$ ls recipes | wc -l
3
```

Your prompt and paths will look different.

## Try it

Larkspur's dock crew photographed every loading bay. Your work folder holds `photos/dock/`, with one photo per bay.

Count the files in `photos/dock/` with a pipe, and save the count in a new file, `photo-count.txt`.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

Start with the command that lists the folder, then `|`, then the command that counts lines, then `>`.

## Check

The first whole number in `photo-count.txt` must be 23, the number of photos (written into the check). A Mac's spaces before the number don't matter.

Mistakes and their messages: `ls -l` (24: "the extra line is ls -l's total line"); `wc -l` with no pipe; a count of something else.
