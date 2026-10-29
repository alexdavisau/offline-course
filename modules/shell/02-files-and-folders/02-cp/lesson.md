+++
key = "cp"
revision = 1
work_area = "terminal"
needs_setup = "get-set-up"
editable = ["recipes/soup.txt"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# cp: copying a file

## Concept

`cp` ("copy") makes a copy of a file. Give it two paths: the file to copy **from**, then the new file to copy **to**.

```
$ cp shed/list.txt shed/list-old.txt
```

The original stays where it was, untouched. The copy holds exactly the same text, under the new name. Both paths count from the working folder, so the copy lands wherever its path says: `cp shed/list.txt list-old.txt` puts it next to `shed`, not inside it.

If a file already has the new name, `cp` replaces it without asking, so pick a name that isn't taken.

## Example

```
$ cp garden/plan.txt garden/plan-spare.txt
$ ls garden
plan-spare.txt  plan.txt
```

`garden` now holds the original and its copy. Your prompt and paths will look different.

## Try it

Your work folder has a folder `recipes`, holding `soup.txt`.

Make a copy of `soup.txt` called `soup-copy.txt`, **inside** `recipes`, and keep the original. Use `ls recipes` to see the result.

Press **Check** when you're done. Press **Reset** to start again from the starting files.

## Hint

The copy's path needs the folder in front of its name too, or it lands in the folder you're in. You can also `cd recipes` first: then both names are just the file names.

## Check

`recipes/soup-copy.txt` must exist and hold the same line as the starting `soup.txt`, and `recipes/soup.txt` must still be there, unchanged. The line is written into the check, not read from the starter. Names are compared case-exactly.

Any route passes: `cp recipes/soup.txt recipes/soup-copy.txt` from the work folder, or `cd recipes` and then `cp soup.txt soup-copy.txt`; extra flags such as `-i` or `-p` too.

Mistakes and their messages: the copy next to `recipes` ("next to recipes, not inside it"); `mv` instead of `cp` (`soup.txt` has gone, so press **Reset**); a new file written by hand (different text); different capital letters.
