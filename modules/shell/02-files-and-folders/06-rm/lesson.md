+++
key = "rm"
revision = 1
work_area = "terminal"
editable = ["junk.txt", "keep.txt"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# rm: deleting a file

## Concept

`rm` ("remove") deletes the files you name:

```
$ rm old-list.txt
```

**There's no bin and no undo.** A file deleted with `rm` doesn't go to the Trash or the Recycle Bin. It's simply gone, and `rm` doesn't ask "are you sure?" first. Several names delete several files, so check every word before you press Enter. (One exception: on a Mac, the terminal asks once before `rm *` empties a folder. Answer `n` unless you're sure. On Linux it doesn't ask.)

Three safe habits:

- if you've used `cd`, run `pwd` first, to check you're where you think;
- run `ls`, and copy the name exactly as it's listed;
- add `-i` (`rm -i old-list.txt`) and `rm` asks before each file. Type `y` and Enter to delete, or anything else to keep it.

In these lessons, only ever name files inside the work folder.

## Example

```
$ ls
old-list.txt  plants.txt
$ rm old-list.txt
$ ls
plants.txt
```

Your prompt and paths will look different.

## Try it

Your work folder holds `junk.txt` and `keep.txt`. Delete `junk.txt` only, and leave `keep.txt` alone. Use `ls` before and after.

Press **Check** when you're done. If you delete the wrong file, press **Reset**: in this lesson the course can bring it back, but on your own computer nothing can.

## Hint

Name only the one file after `rm`. If you're unsure, add `-i`, and answer `y` only for `junk.txt`.

## Check

`junk.txt` must be gone (in any capitals), and `keep.txt` must still hold its starting line (written into the check). `rm junk.txt` and `rm -i junk.txt` pass, from the work folder.

Mistakes and their messages: both files gone; `keep.txt` deleted instead; `junk.txt` still there; `keep.txt` changed.

The solution lists `junk.txt` in `.removed`.
