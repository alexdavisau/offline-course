+++
key = "touch"
revision = 1
work_area = "terminal"
editable = ["desk/readme.txt"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# touch: making an empty file

## Concept

`touch` creates a new, **empty** file with the name you give it: a file with nothing in it yet, ready for something to be written into it later.

If the file already exists, `touch` leaves what's in it alone, so running it twice does no harm.

The name is a path, like the names you gave `mkdir`. `touch labels.txt` makes the file in the working folder, and `touch shelf/labels.txt` makes it inside the folder `shelf`, which has to exist already.

## Example

```
$ touch drawer/socks.txt
$ ls drawer
socks.txt
```

`socks.txt` is now inside `drawer`, and it's empty.

Your prompt and paths will look different.

## Try it

Your work folder holds a folder `desk`, with a file `readme.txt` inside it.

Create an empty file called `ideas.txt` inside `desk`. Use `ls` to check that it's there.

Press **Check** when you're done. Press **Reset** to put everything back and start again.

## Hint

You're in the work folder, not in `desk`. Either give `touch` a path that goes into `desk`, or move into `desk` first.

## Check

There must be a file named exactly `ideas.txt` inside `desk`, and it must be empty. A file holding only spaces or blank lines counts as empty. A file made next to `desk` instead of inside it, a different name, and a file with text in it each fail with their own message.
