+++
key = "tr"
revision = 1
work_area = "terminal"
editable = ["users-export.txt"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# tr: swapping characters

## Concept

`tr` (translate) swaps characters one for one. Each character in the first set becomes the character in the same place in the second:

- `tr ' ' '_'` makes every space an underscore;
- `tr 'A-Z' 'a-z'` makes capitals lower case (`A-Z` is the range A to Z);
- `tr -d 'x'` **deletes** the characters instead.

Windows ends each line with an invisible **carriage return** before the newline, written `'\r'`. Files from Windows programs carry it, and it breaks comparisons. `tr -d '\r'` removes it.

tr takes no file name: it reads only its input. So feed it a file with `<`, as in the lesson on `$(…)`, or with a pipe:

```
$ tr -d '\r' < notes.txt > clean.txt
```

## Example

```
$ tr 'a-z' 'A-Z' < team.txt
PRIYA
SAM
$ tr ' ' '-' < titles.txt
year-7-maths
```

Your prompt and paths will look different.

## Try it

`users-export.txt` is a list of usernames exported from a Windows program: it has Windows line endings, and some names are in capitals.

Save a clean copy in a new file, `users.txt`: no carriage returns, and every name in lower case, one per line, in the same order.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

That's two jobs for tr. One tr can't delete and swap at once, so join two with a pipe.

## Check

`users.txt` must hold no carriage return at all, and exactly the 7 usernames in lower case, in order (written into the check).

Mistakes and their messages: carriage returns left in; capitals left in; upper case instead of lower; the file named after `tr` instead of fed in with `<` (tr then prints an error and the file is empty); all the lines run together (the newlines deleted too).
