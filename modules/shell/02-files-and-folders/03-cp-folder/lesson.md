+++
key = "cp-folder"
revision = 1
work_area = "terminal"
editable = ["photos/beach.txt", "photos/park.txt"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# cp -R: copying a folder

## Concept

On its own, `cp` copies files only. Give it a folder and it refuses, with a message such as `is a directory (not copied)` or `-r not specified`.

To copy a folder and everything inside it, add `-R` after `cp`:

```
$ cp -R shed shed-spare
```

A word that starts with `-` is an **option**: it changes how the command works, rather than naming a file. `-R` stands for "recursive", which means "and everything inside, all the way down". `-r` (lower case) does the same.

If no folder has the new name yet, `cp -R` makes it, holding copies of everything in the original. If one already exists, the copy goes **inside** it instead.

## Example

```
$ cp -R tools tools-spare
$ ls tools-spare
hammer.txt  saw.txt
```

`tools` is unchanged, and `tools-spare` holds copies of its files. Your prompt and paths will look different.

## Try it

Your work folder has a folder `photos`, holding `beach.txt` and `park.txt`.

Copy the whole `photos` folder to a new folder called `photos-backup`, and keep `photos` as it is. Use `ls photos-backup` to see the result.

Press **Check** when you're done. Press **Reset** to start again from the starting files.

## Hint

If `ls photos-backup` shows a folder called `photos` inside it, the copy ran when `photos-backup` already existed (perhaps you ran it twice, or made the folder first). Press **Reset** and copy once, to a name that doesn't exist yet.

## Check

`photos-backup` must hold exactly `beach.txt` and `park.txt`, each with the same line as the original (written into the check). `photos` must still hold both files, unchanged. Names starting with `.` are ignored, and names are compared case-exactly.

`cp -R` and `cp -r` both pass, with or without a `/` after `photos`, and so does `mkdir photos-backup` followed by copying the two files into it.

Mistakes and their messages: no `-R` (nothing copied: "cp copies a folder only with -R"); a nested `photos-backup/photos`; `mv` instead (`photos` has gone).
