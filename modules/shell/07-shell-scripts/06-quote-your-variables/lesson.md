+++
key = "quote-your-variables"
revision = 1
work_area = "answer"

[check]
type = "answer"
expected = "2"
match = "number"
hint = "in a bash script, an unquoted variable is split at every space."
+++
# Quote your variables

## Concept

In a bash script, a variable written **without** double quotes, `$f`, is cut into separate words at every space before the command sees it, and any `*` in it is expanded into file names.

So a file name with a space in it reaches the command as two names, neither of them real. Shared drives are full of such names.

Written **with** double quotes, `"$f"` stays one word, spaces and all. So in a script, always write `"$f"`, `"$1"` and `"$name"`.

zsh, the Mac's course shell, doesn't split variables typed at its prompt, which hides the problem there. bash scripts do split them, on every computer.

## Example

```
f='my notes.txt'
wc -l "$f"
```

With the quotes, `wc` gets **1** file name: `my notes.txt`.

## Try it

A bash script holds:

```
f='Q3 report.txt'
wc -l $f
```

How many file names does `wc` get? Type the number (a whole number), then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 2: without quotes, `$f` is split at its space into `Q3` and `report.txt`. 1 is what `"$f"` would give.
