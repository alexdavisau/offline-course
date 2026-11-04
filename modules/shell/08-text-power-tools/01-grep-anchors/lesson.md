+++
key = "grep-anchors"
revision = 1
work_area = "terminal"
needs_setup = "get-set-up"
editable = ["config/sshd_config"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# ^ and $: start and end of a line

## Concept

grep's search text is a **regular expression**, and two of its characters don't match text at all. They match a place:

- `^` matches the **start** of a line, so `'^Total'` finds lines that begin with `Total`;
- `$` matches the **end** of a line, so `'done$'` finds lines that end with `done`;
- `'^$'` is a start straight followed by an end: an **empty line**.

Without `^`, `'Total'` matches it anywhere in a line. Anchors make a search say exactly what you mean.

Keep the pattern in single quotes: in double quotes, the shell reads `$` itself. This is a first taste of regular expressions; the Regex course goes much further.

## Example

```
$ cat menu.txt
apple pie 7.00
pie of the day 9.50
fish pie 12.00
$ grep '^pie' menu.txt
pie of the day 9.50
$ grep 'pie$' menu.txt
$ grep '00$' menu.txt
apple pie 7.00
fish pie 12.00
```

`'pie$'` finds nothing: no line ends with `pie`. Your prompt and paths will look different.

## Try it

`config/sshd_config` holds the tracking server's SSH settings, with comment lines (starting `#`) and blank lines between them.

Save only the active settings, every line that is neither a comment nor blank, in a new file, `active.txt`, in the file's order.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

A comment is a line whose first character is `#`; a `#` later in a line doesn't make it a comment.

## Check

`active.txt` must hold exactly the 14 settings of `config/sshd_config`, in order (written into the check), with no comment lines and no blank lines.

Mistakes and their messages: `grep -v '#'` without `^` (it also drops `SetEnv SUPPORT_TICKET=OPS#4471`, whose value holds a `#`); blank lines left in; comment lines left in; only the comments kept.
