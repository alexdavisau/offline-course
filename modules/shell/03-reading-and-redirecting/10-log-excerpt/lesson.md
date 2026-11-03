+++
key = "log-excerpt"
revision = 1
work_area = "terminal"
editable = ["tracker.sh"]
project = true
builds_on = ["redirect", "head", "tail", "wc", "what-are-stdout-and-stderr", "append", "stderr-to-file", "fingerprint-a-file"]

[check]
type = "criteria"

[[check.items]]
name = "output and errors kept apart"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" apart"]

[[check.items]]
name = "last 20 errors saved"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" last20"]

[[check.items]]
name = "errors counted"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" count"]

[[check.items]]
name = "report put together"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" report"]

[[check.items]]
name = "errors fingerprinted"
optional = true
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" hash"]
+++
# Project: the error excerpt

## Concept

This is the chapter's project. There's no new idea in it: you'll use what this chapter taught, together, to turn a noisy log into a short report.

Larkspur's parcel tracker ran all night. Tom wants to know what went wrong, without reading every line of what went right.

## Example

One step of the pattern, on a different script: keeping a stocktake's warnings and putting the last two under a heading.

```
$ sh stocktake.sh > counted.txt 2> short.txt
$ echo "Short items" > shortlist.txt
$ tail -n 2 short.txt >> shortlist.txt
```

Your prompt and paths will look different.

## Try it

Your work folder holds `tracker.sh`, which replays last night's run: progress lines (`INFO`) on standard output and problems (`ERROR`) on standard error. Run `sh tracker.sh` once to see it scroll past. Then, in the work folder:

1. Run it again so that the progress lines go to `info.log` and the errors to `errors.log`.
2. Save the **last 20** errors in `last20.txt`.
3. Count the lines in `errors.log`, and save `wc`'s output in `error-count.txt`.
4. Make `report.txt`: first the heading line `Tracker errors, night of 2 November`, exactly, then the **last 5** errors under it.

Stretch: save the SHA-256 of `errors.log` in `errors.sha256`, so anyone can later prove the log wasn't changed.

Press **Check** at any point: each goal ticks off on its own. Press **Reset** to start again from `tracker.sh` alone.

## Hint

For the report, the heading goes in first with `echo` and `>`, then the errors are added after it. If the heading disappears, the second step replaced the file instead of adding to it.

## Check

Four goals and a stretch, each checked on its own. Lines and counts are written into the check, never worked out by running `tracker.sh`.

- **output and errors kept apart:** `info.log` holds exactly the 120 `INFO` lines and `errors.log` the 37 `ERROR` lines (count, first and last line, and nothing of the other kind).
- **last 20 errors saved:** `last20.txt` is the last 20 `ERROR` lines.
- **errors counted:** the first number in `error-count.txt` is 37.
- **report put together:** `report.txt` is the heading then the last 5 errors, 6 lines. Only the 5 errors: "the heading is gone: … add them with `>>`".
- **errors fingerprinted (stretch):** `errors.sha256` holds the SHA-256 of the learner's own `errors.log`, which must itself be right.

It draws on: Saving a command's output to a file; head: the first lines; tail: the last lines; wc: counting lines, words and bytes; Two kinds of output; Adding to a file: >>; Saving errors: 2>; and A file's fingerprint: SHA-256.
