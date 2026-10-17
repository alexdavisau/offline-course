+++
key = "cat"
revision = 1
work_area = "terminal"
editable = ["poem/first.txt", "poem/second.txt"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# cat: joining files

## Concept

`cat` prints what's inside the files you name, in the order you name them. With one file it simply shows that file. With two, it prints the first file and then, straight after it, the second.

Add `>` and a new file name, and the joined text is saved in that file instead of printed. That's where the name comes from: `cat` is short for "concatenate", which means joining things end to end.

The files' names are paths, so they can be in other folders.

## Example

`a.txt` holds the line `one`, and `b.txt` holds the line `two`:

```
$ cat a.txt
one
$ cat a.txt b.txt
one
two
$ cat a.txt b.txt > ab.txt
```

The last line prints nothing. `ab.txt` now holds `one`, then `two`.

Your prompt and paths will look different.

## Try it

Your work folder holds a folder `poem` with two files in it, `first.txt` and `second.txt`. Use `cat` to see what each one says.

Then save both, `first.txt` and then `second.txt`, in a new file called `whole.txt`. Make `whole.txt` in the work folder, next to `poem`, not inside it.

Press **Check** when you're done. Press **Reset** to put everything back and start again.

## Hint

From the work folder, the two files' paths start with `poem/`. The new file's name goes after `>`.

## Check

`whole.txt`, in the work folder, must hold `Roses are red,` then `Violets are blue.` and nothing else (spaces at line ends and blank lines at the end are ignored). The two lines are written into the check, not read from the fixtures, so editing the poem doesn't help. Running `cat` twice (`>` then `>>`) is fine when the result is the same. The lines in the wrong order, one line missing, `whole.txt` inside `poem`, or an empty `whole.txt` each fail with their own message.
