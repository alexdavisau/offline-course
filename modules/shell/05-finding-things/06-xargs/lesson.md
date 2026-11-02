+++
key = "xargs"
revision = 1
work_area = "terminal"
editable = ["build/app.js", "build/index.html", "build/main.tmp", "build/report.tmp", "build/cache/README.txt", "build/cache/page1.tmp", "build/cache/page2.tmp"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# Using xargs

## Concept

`find` makes the list and `xargs` hands it to a command. Together they act on files spread over many folders, which a pattern such as `rm *.log` can't reach:

```
$ find shed -name '*.log' | xargs rm
```

Before you delete, run the `find` part on its own and read its list. It's the same list `xargs` will hand to `rm`, and with `rm` there's no undo.

If `find` finds nothing, some systems run the command anyway, with no arguments, and it complains. That's harmless.

## Example

```
$ find drafts -name '*.old'
drafts/intro.old
drafts/part-one/notes.old
$ find drafts -name '*.old' | xargs rm
$ find drafts -name '*.old'
```

The last `find` prints nothing: both are gone. Your prompt and paths will look different.

## Try it

The tracker's `build/` folder is cluttered with temporary `.tmp` files, some in a folder inside it. Delete **every** `.tmp` file under `build`, and keep everything else.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

`rm build/*.tmp` only reaches the top of `build`. Let `find` make the list.

## Check

No `.tmp` file may be left anywhere under `build`, and the other three files must still hold their starting lines (written into the check). `find build -name '*.tmp' -delete` passes too.

Mistakes and their messages: `rm build/*.tmp` (the two in `build/cache` are left); other files deleted (`rm -r build`).
