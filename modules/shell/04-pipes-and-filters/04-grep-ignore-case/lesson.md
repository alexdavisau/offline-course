+++
key = "grep-ignore-case"
revision = 1
work_area = "terminal"
editable = ["logs/app.log"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# grep -i: any mix of capitals

## Concept

Programs don't agree on capitals. One writes `error`, another `Error`, a third `ERROR`. The option `-i` tells grep to **ignore case**, so one search finds them all:

```
$ grep -i 'warning' build.log
```

matches `warning`, `Warning`, `WARNING` and any other mix.

Attackers know this too: a filter that only looks for lower case misses the same words in capitals.

## Example

```
$ grep 'sold out' stock.txt
muffins: sold out
$ grep -i 'sold out' stock.txt
muffins: sold out
scones: SOLD OUT
```

Your prompt and paths will look different.

## Try it

`logs/app.log` is the tracking site's application log. Save every line that mentions a timeout, however it's written, in a new file, `timeouts.txt`.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

The option goes after `grep` and before the search text. Look at the log first: the word is written three different ways.

## Check

`timeouts.txt` must hold exactly the 6 lines that contain `timeout` in any capitals, in the log's order (written into the check).

Mistakes and their messages: no `-i` (only the 2 lower-case lines); other lines included.
