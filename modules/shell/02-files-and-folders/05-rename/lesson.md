+++
key = "rename"
revision = 1
work_area = "terminal"
editable = ["draft.txt"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# mv: renaming a file

## Concept

There's no separate rename command: renaming is a move that stays in the same folder. Give `mv` the old name, then the new one:

```
$ mv notes.txt shed-notes.txt
```

The file keeps its text; only its name changes. The old name is gone.

`mv` reads its last word as a folder only when a folder of that name exists. Otherwise it's the file's new name. That's why the last lesson's `/` habit helps: `mv notes.txt shed/` can only mean "into `shed`".

As with a move, if a file already has the new name, `mv` replaces it.

## Example

```
$ mv todo.txt done.txt
$ ls
done.txt
```

Your prompt and paths will look different.

## Try it

Your work folder holds `draft.txt`. Rename it `final.txt`. Use `ls` to see the result.

Press **Check** when you're done. Press **Reset** to start again from the starting file.

## Hint

Making an empty `final.txt` with `touch` isn't a rename: the story's text is still in `draft.txt`. Rename the file itself, old name first.

## Check

`final.txt` must hold the starting draft's line (written into the check), and `draft.txt` must be gone (in any capitals). Names are compared case-exactly.

`mv draft.txt final.txt` and `mv -i draft.txt final.txt` pass; so do a `cp` followed by deleting `draft.txt`, and `cat draft.txt > final.txt` followed by deleting it, which the check can't tell apart.

Mistakes and their messages: `final.txt` made with `touch` (empty); `cp` only (`draft.txt` is still there); new name without `.txt` or with capitals.

The solution lists `draft.txt` in `.removed`.
