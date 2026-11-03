+++
key = "uniq-count"
revision = 1
work_area = "terminal"
editable = ["logs/access.log"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# uniq -c: counting each line

## Concept

Three filters in a row answer "how many of each, most first?":

```
$ sort votes.txt | uniq -c | sort -rn
```

1. `sort` puts every copy of each line together;
2. `uniq -c` keeps one of each, with its count in front;
3. `sort -rn` sorts those lines by the count, biggest first.

`uniq -c` pads the count with spaces, more on Linux than on a Mac. That's only layout.

Put a `cut` at the front, and you count one column instead of whole lines.

## Example

```
$ cut -d ',' -f 2 orders.csv | sort | uniq -c | sort -rn
      4 flat white
      2 long black
      1 chai
```

Your prompt and paths will look different.

## Try it

Each line of `logs/access.log` has a **status code**, the number that says how the request went (200 is fine, 404 is not found, 301 is moved, 500 is a server fault). With spaces as the delimiter, it's **field 8**.

Count how many times each status code appears, most first, and save the result in a new file, `status-counts.txt`: one line per code, its count in front.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

Start with `cut` on field 8, then the three filters from the Concept, then `>`.

## Check

`status-counts.txt` must hold, in order, `21 200`, `5 404`, `3 301` and `1 500` (written into the check), compared word by word so the padding doesn't matter. Every count is different by design, so the order is fixed.

Mistakes and their messages: no first `sort` (a code on more than one line); no final `sort -rn` (right counts, wrong order); whole lines counted instead of field 8.
