+++
key = "awk-sums"
revision = 1
work_area = "terminal"
editable = ["failed-pairs.txt"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# awk: counts and totals per group

## Concept

awk can keep a tally for each different value in a field, in an **array**: a set of named boxes, here one per value, each starting at 0.

- `n[$2]++` adds 1 to the box named by field 2;
- `t[$2] += $3` adds field 3 to it: a running total;
- `END { … }` runs once, after the last line;
- `for (k in n)` goes through the boxes, with `k` holding each name in turn.

```
awk '{ n[$2]++ } END { for (k in n) print k, n[k] }' visits.txt
```

`for … in` goes through the boxes in no fixed order, so pipe the result to `sort` when the order matters.

## Example

```
$ cat sales.txt
mon scones 12
tue pies 8
wed scones 5
$ awk '{ t[$2] += $3 } END { for (k in t) print k, t[k] }' sales.txt | sort
pies 8
scones 17
```

Your prompt and paths will look different.

## Try it

Each line of `failed-pairs.txt` is a failed login on the tracking server: the address it came from, a space, then the username tried.

Count the failures from each address, and save one line per address in a new file, `per-ip.txt`: the address, a space, then its count. Any order will do.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

The address is the first field; that's the box to count in.

## Check

`per-ip.txt` must hold the 5 addresses, each once, with its number of failures (written into the check), in any order. A count before the address, as `uniq -c` prints it, passes too.

Mistakes and their messages: counted per username (`$2`) instead of per address; printed on every line instead of in `END` (each address several times); one total for the whole file.
