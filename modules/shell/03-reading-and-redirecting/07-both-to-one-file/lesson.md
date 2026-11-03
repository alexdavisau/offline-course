+++
key = "both-to-one-file"
revision = 1
work_area = "terminal"
editable = ["noisy.sh"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# Both outputs in one file: 2>&1

## Concept

Sometimes you want everything in one file, results and errors together, in the order they happened. `2>&1` means "send standard error (2) wherever standard output (1) is going right now":

```
$ sh job.sh > everything.txt 2>&1
```

**Order matters.** The shell reads the line from left to right. `> everything.txt` first points standard output at the file, then `2>&1` points standard error at the same place. Written the other way round, `2>&1 > everything.txt`, standard error is pointed at the screen (where standard output was at that moment), and only then is standard output moved, so the errors still show on the screen.

zsh and bash also have the shorter `&> file`, but `sh` doesn't, so this course uses `2>&1`.

## Example

```
$ sh ping-depots.sh > all-depots.txt 2>&1
$ cat all-depots.txt
SYD depot answered
warning: PER depot didn't answer
MEL depot answered
```

Your prompt and paths will look different.

## Try it

Your work folder holds `noisy.sh` again. Run it so that **all five** of its lines, the status lines and the warnings, go into one file, `all.txt`, and nothing shows on the screen.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

If the warnings still show on the screen, look at the order: the file comes first, then `2>&1`.

## Check

`all.txt` must hold the five lines `noisy.sh` prints (written into the check), in any order, and nothing else. `&>` passes too, wherever it works.

Mistakes and their messages: the wrong order, `2>&1 > all.txt` (only the 3 status lines, and a note on the order); no `2>&1` (the same); `all.txt` empty or missing.
