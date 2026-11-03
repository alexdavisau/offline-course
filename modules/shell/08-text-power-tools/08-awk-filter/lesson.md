+++
key = "awk-filter"
revision = 1
work_area = "terminal"
editable = ["readings.csv"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# awk: choosing lines by a condition

## Concept

A **condition** in front of the braces makes awk run them only on the lines where it's true:

```
awk -F, '$3 > 100 { print $1 }' sales.csv
```

prints the first field of each line whose third field is more than 100. The comparisons are `>`, `<`, `>=` (at least), `<=` (at most), `==` (equal) and `!=` (not equal).

`NR` is the line's number, counting from 1. A CSV's first line is usually a **header** naming the columns, and `NR > 1` skips it. Join two conditions with `&&` (and):

```
awk -F, 'NR > 1 && $3 > 100 { print $1, $2 }' sales.csv
```

If a file has Windows line endings, its last field ends with a carriage return; clean it first with `tr -d '\r'`.

## Example

```
$ cat rainfall.csv
town,mm
Bega,31
Cooma,8
$ awk -F, 'NR > 1 && $2 < 10 { print $1 }' rainfall.csv
Cooma
```

Your prompt and paths will look different.

## Try it

`readings.csv` holds the cold-room sensor readings from last night, with the header `room,celsius,time`. Anything **above** 5 degrees is too warm.

Save the room and time of every reading above 5 degrees, the room then a space then the time, one reading per line in the file's order, in a new file, `warm.txt`.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

A reading of exactly 5 isn't above 5.

## Check

`warm.txt` must hold, in order, the 4 readings above 5 degrees as `room time` (written into the check). Runs of spaces count as one.

Mistakes and their messages: `>=` (the reading of exactly 5 is included); the header line not skipped; no `-F,` (awk splits at spaces, and this file has none, so nothing is printed); whole lines printed; the time before the room.
