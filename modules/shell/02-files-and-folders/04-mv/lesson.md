+++
key = "mv"
revision = 1
work_area = "terminal"
editable = ["letter.txt", "archive/old.txt"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# mv: moving a file

## Concept

`mv` ("move") moves a file to another folder. Give it the file, then the folder:

```
$ mv rake.txt shed/
```

Afterwards `rake.txt` is inside `shed`, with the same name and the same text, and it's no longer where it was. Unlike `cp`, nothing is left behind.

The `/` after the folder's name is optional, but it's a good habit: it says "this is a folder". If you mistype the folder's name, `mv` then stops with an error instead of doing something else with your file.

Be careful with the last word. If it names a file rather than a folder, `mv` replaces that file with yours, and the old one is lost.

## Example

```
$ mv seeds.txt garden/
$ ls
garden
$ ls garden
beds.txt  seeds.txt
```

Your prompt and paths will look different.

## Try it

Your work folder holds `letter.txt` and a folder `archive`, which already holds `old.txt`.

Move `letter.txt` into `archive`. Use `ls` and `ls archive` to see the result.

Press **Check** when you're done. Press **Reset** to start again from the starting files.

## Hint

The file comes first and the folder last. If `letter.txt` is still at the top as well as in `archive`, it was copied, not moved.

## Check

`archive/letter.txt` must hold the starting letter's line (written into the check), the work folder must no longer hold `letter.txt`, and `archive/old.txt` must be unchanged. Names are compared case-exactly; a `letter.txt` in any capitals at the top counts as still there.

`mv letter.txt archive/`, `mv letter.txt archive` and `mv -i letter.txt archive/` pass, and so does `cd archive` then `mv ../letter.txt .` (`.` is not taught, but works).

Mistakes and their messages: `cp` used ("letter.txt is still at the top: mv moves, cp copies"); `mv letter.txt archive/old.txt` (replaces `old.txt`); a rename at the top instead of a move.

The solution lists `letter.txt` in `.removed`, since the overlay can't delete it.
