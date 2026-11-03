+++
key = "tail"
revision = 1
work_area = "terminal"
editable = ["logs/temps.log"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# tail: the last lines

## Concept

`tail` is `head`'s partner: it prints the **last** lines of a file. Logs add each new line at the bottom, so the end of a log is where the latest news is.

```
$ tail -n 5 diary.txt
```

prints the last 5 lines of `diary.txt`, in their usual order (the very last line comes last). As with `head`, `-n` sets how many, and without it you get 10.

## Example

`scores.txt` holds a line for each round of a quiz night, round 1 to round 8:

```
$ tail -n 2 scores.txt
round 7: 18 points
round 8: 21 points
```

Your prompt and paths will look different.

## Try it

Ben Tasker's cold room at the Sydney depot records its temperature every hour. Your work folder holds `logs/temps.log`, with a day of readings, oldest first.

Save the **3 latest** readings in a new file, `latest.txt`.

Press **Check** when you're done. Press **Reset** to start again from the starting files.

## Hint

The latest readings are at the bottom of the log, so this is a job for `tail`, not `head`.

## Check

`latest.txt` must hold exactly the last 3 lines of `logs/temps.log`, in order. The lines are written into the check.

Mistakes and their messages: the first 3 lines (`head`); 10 lines (no `-n`); another number of lines.
