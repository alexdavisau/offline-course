+++
key = "what-is-a-pipe"
revision = 1
work_area = "answer"

[check]
type = "answer"
expected = "5"
match = "number"
hint = "head keeps the first 6 lines; tail then sees only those 6, and keeps the last 2 of them."
+++
# What a pipe is

## Concept

A **pipe**, the `|` character, joins two commands: the first command's standard output becomes the second command's input.

```
$ cat names.txt | head -n 1
```

`cat` prints `names.txt`, but not onto the screen: its lines go straight into `head`, which keeps the first one. Nothing is saved in between, and the file itself never changes.

Many commands read their input this way when you don't give them a file's name. A command used like this is called a **filter**: lines go in, some or changed lines come out. You can chain as many as you like, each one working on what the one before it let through.

On most keyboards `|` is on the backslash key, with Shift.

## Example

`days.txt` holds the lines `day 1` to `day 9`, one per line, in order.

```
$ head -n 3 days.txt | tail -n 1
day 3
```

`head` lets through days 1, 2 and 3. `tail` sees only those three lines, and keeps the last: **day 3**.

## Try it

`shifts.txt` has 10 lines, numbered 1 to 10 in order. Predict what this prints first:

```
$ head -n 6 shifts.txt | tail -n 2
```

Type the number of the line that's printed **first** (a whole number), then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 5: `head` passes lines 1 to 6, and `tail` keeps the last two of those, 5 and 6. `9` is `tail -n 2` on the whole file; `6` is the line printed second.
