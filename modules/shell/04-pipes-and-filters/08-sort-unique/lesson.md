+++
key = "sort-unique"
revision = 1
work_area = "terminal"
editable = ["failed-users.txt"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# sort -u: each line once

## Concept

`sort -u` sorts and keeps only one of each line: **u**nique. Repeats disappear, wherever they were in the file.

```
$ sort -u visitors.txt
```

It answers "which different things are in here?". Pipe it into `wc -l` and it answers "how many different things?".

## Example

`fruit.txt` holds `pear`, `apple`, `pear`, `fig` and `apple`:

```
$ sort -u fruit.txt
apple
fig
pear
```

Your prompt and paths will look different.

## Try it

`failed-users.txt` holds the user name from each failed login on the tracking server, one per line, many of them repeated. Save each **different** name once, sorted, in a new file, `users.txt`.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

Plain `sort` puts the repeats next to each other but keeps them all.

## Check

`users.txt` must hold the 6 different names, each once, in sorted order (written into the check; every name is lower-case plain letters, so every system sorts them the same).

Mistakes and their messages: plain `sort` (repeats left: "add -u"); unsorted; names missing.
