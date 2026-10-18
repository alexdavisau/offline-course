+++
key = "mkdir"
revision = 1
work_area = "terminal"

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# mkdir: making a folder

## Concept

`mkdir` ("make directory") creates a new, empty folder with the name you give it.

The name is a path, counted like any other. `mkdir boxes` makes `boxes` in the working folder. `mkdir boxes/small` makes `small` inside `boxes`, and `boxes` has to exist already.

Give `mkdir` two names side by side and it makes two separate folders, both in the working folder.

Names are **case-sensitive**: `Boxes` and `boxes` are different names. Some computers let a wrong capital slip by, but many don't, so type names exactly.

## Example

```
$ mkdir shed
$ mkdir shed/tools
$ ls
shed
$ ls shed
tools
```

`shed` is in the working folder, and `tools` is inside `shed`.

Your prompt and paths will look different.

## Try it

This lesson's work folder starts empty.

Make a folder called `recipes`, and inside it, a folder called `soups`. Use `ls` to see what you've made.

Press **Check** when you're done. Press **Reset** to empty the work folder and start again.

## Hint

Make the outer folder first. Then make the inner one by putting the outer folder's name, and a `/`, in front of its name. If you made `soups` in the wrong place, press **Reset** and start again.

## Check

There must be a folder named exactly `recipes` in the work folder, and a folder named exactly `soups` inside it. Names are compared case-exactly, even on a computer whose disk ignores case. Anything else in the work folder is ignored. `mkdir -p recipes/soups`, or `cd recipes` then `mkdir soups`, also pass.

The solution holds `recipes/soups/keep.txt`, because an empty folder can't be stored (and a dotfile such as `.keep` isn't carried in a module download); the check never looks at files, and **Show answer** lists it as new.
