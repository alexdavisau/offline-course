+++
key = "remove-a-folder"
revision = 1
work_area = "terminal"
editable = ["old-photos/a.txt", "old-photos/b.txt", "photos/c.txt"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# Removing a folder

## Concept

`rm` on its own deletes files, not folders. There are two ways to remove a folder:

- `rmdir shed` removes `shed` only if it's **empty**. If anything is inside, it refuses with `Directory not empty`, so it's the safe one.
- `rm -r shed` removes `shed` **and everything inside it**, files and folders, all the way down. `-r` means "recursive", as in `cp -R`.

`rm -r` is the most dangerous command in this course: one word can delete a whole tree of files, with no undo. Before you press Enter, run `pwd` to check where you are, read the folder's name back, and make sure it's the one you mean. Never point it at `~`, `/` or `..`. In these lessons, only ever name folders inside the work folder.

## Example

```
$ ls
seedlings  tools
$ rmdir seedlings
rmdir: seedlings: Directory not empty
$ rm -r seedlings
$ ls
tools
```

Your prompt and messages will look different.

## Try it

Your work folder holds two folders: `old-photos`, with two files inside, and `photos`, with one.

Remove `old-photos` and everything in it. Keep `photos` and its file. Use `ls` before and after.

Press **Check** when you're done. If you remove the wrong thing, press **Reset** to start again.

## Hint

`rmdir` refuses while `old-photos` holds files. You can delete the files first and then `rmdir` the empty folder, or remove it all in one go with `rm -r`.

## Check

`old-photos` must be gone (in any capitals), and `photos/c.txt` must still hold its starting line (written into the check). `rm -r old-photos`, `rm -R old-photos`, `rm -ri old-photos` (answering `y`), and `rm old-photos/a.txt old-photos/b.txt` then `rmdir old-photos` all pass.

Mistakes and their messages: only the files deleted ("old-photos is empty but still there"); `rmdir` on the full folder (nothing happens); `photos` removed too.

The solution lists `old-photos` in `.removed`.
