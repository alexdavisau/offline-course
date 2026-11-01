+++
key = "redirect"
revision = 1
work_area = "terminal"
needs_setup = "get-set-up"
editable = ["status.txt"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# Saving a command's output to a file

## Concept

Most commands print their reply on the screen, where it scrolls away. To keep it, put `>` and a file name at the end of the line, after the command and its arguments. The reply then goes into that file instead of onto the screen.

If the file doesn't exist, `>` creates it. If it does exist, `>` **replaces** everything in it.

To try this you need a command with a reply. `echo` is the simplest: it prints its arguments back.

```
$ echo hello there
hello there
$ echo hello there > greeting.txt
```

The second line prints nothing, because the reply went into `greeting.txt`.

## Example

```
$ echo apples > fruit.txt
$ echo pears > fruit.txt
```

After the first line, `fruit.txt` holds `apples`. The second line replaces that, so `fruit.txt` ends up holding only `pears`.

Your prompt and paths will look different.

## Try it

From now on, a terminal opens in the work area. It starts in this lesson's own work folder, which holds a file called `status.txt`. The file holds the word `draft`.

Make `status.txt` hold the single word `ready` instead, using `echo` and `>`.

Then press **Check**. Press **Reset** to put `status.txt` back as it was and start again.

## Hint

The word you want saved goes straight after `echo`, and the file name goes after `>`.

## Check

`status.txt` must hold one line, exactly `ready` (spaces at the end and blank lines after it don't matter). The old `draft` must be gone, and `Ready` with a capital fails with a note about lower case.
