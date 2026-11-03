+++
key = "grep"
revision = 1
work_area = "terminal"
editable = ["logs/auth.log"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# grep: lines that contain some text

## Concept

`grep` prints only the lines of a file that contain some text:

```
$ grep 'oat milk' orders.txt
```

prints every line of `orders.txt` with `oat milk` in it, in the file's order, and nothing else. It's **case-sensitive**: `Oat milk` with a capital doesn't match.

Put the search text in **single quotes**. Without them, the shell splits `oat milk` at the space, and grep searches for `oat` in two files, `milk` and `orders.txt`. Quotes also stop the shell reading characters such as `*` as a file name pattern.

grep's search text is itself a kind of pattern, a **regular expression**, where `*` and `.` mean something else again. Plain letters, digits and spaces just match themselves, and that's all this chapter needs.

Like `head`, grep reads its input from a pipe when you give it no file.

## Example

```
$ grep 'pie' menu.txt
apple pie 9.50
pie of the day 11.00
```

Your prompt and paths will look different.

## Try it

`logs/auth.log` is the tracking server's login log. Tom wants every failed password attempt in one place.

Save the lines that contain `Failed password` in a new file, `failed.txt`.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

Both words, with the space between them, go inside one pair of single quotes, and `Failed` has a capital F.

## Check

`failed.txt` must hold exactly the 9 `Failed password` lines of the log, in the log's order (written into the check).

Mistakes and their messages: unquoted (`password` read as a file, so each line starts with the log's name); lower-case `failed` (no lines); other lines included.
