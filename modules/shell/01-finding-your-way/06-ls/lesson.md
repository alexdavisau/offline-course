+++
key = "ls"
revision = 1
work_area = "terminal"
editable = ["listing.txt", "pantry/flour.txt", "pantry/salt.txt", "pantry/sugar.txt"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# ls: what is in here?

## Concept

`ls` (short for "list") prints the names of the files and folders inside a folder.

On its own, with no arguments, it lists the working folder. Give it a path as an argument and it lists that folder instead, without moving you there.

Different computers lay the names out a little differently: in columns, or one per line. The names are what matter.

Its reply can be saved with `>`, like any other command's.

## Example

Sam's working folder holds a folder `photos` and a file `todo.txt`:

```
$ ls
photos  todo.txt
$ ls photos
beach.jpg  cat.jpg
$ ls photos > names.txt
```

The last line prints nothing: the names inside `photos` went into `names.txt` instead, one name per line.

Your prompt and paths will look different.

## Try it

The terminal starts in your work folder. It holds a file `listing.txt` and a folder called `pantry`. First run `ls` on its own to see them.

Then save the names of the files inside `pantry` in `listing.txt`, replacing what's there now.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

You want the list of `pantry`, not of the folder you're in, so `pantry` is the argument to `ls`.

## Check

`listing.txt` must hold the names `flour.txt`, `salt.txt` and `sugar.txt`, and no others. Order, spacing, columns, colours and marks such as a trailing `/` or `*` are ignored, and so are the extra details of a long listing (`ls -l`, `ls -la`), whose last word on each line is the name, and a folder in front of each name (`ls pantry/*`). Listing the work folder instead (`listing.txt` and `pantry`), and saving the list inside `pantry`, each get their own message.
