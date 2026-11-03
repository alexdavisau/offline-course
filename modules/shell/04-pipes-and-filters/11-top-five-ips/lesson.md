+++
key = "top-five-ips"
revision = 1
work_area = "terminal"
editable = ["logs/access.log"]
project = true
builds_on = ["head", "wc", "pipe", "grep", "grep-invert", "cut", "sort", "sort-unique", "what-uniq-needs", "uniq-count"]

[check]
type = "criteria"

[[check.items]]
name = "health checks left out"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" monitor"]

[[check.items]]
name = "top five saved, busiest first"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" top"]

[[check.items]]
name = "counts right"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" counts"]

[[check.items]]
name = "not-found requests counted"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" notfound"]

[[check.items]]
name = "different addresses counted"
optional = true
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" distinct"]
+++
# Project: the top five addresses

## Concept

This is the chapter's project. There's no new idea in it: you'll chain this chapter's filters into pipelines that answer questions about a real-sized log.

Like the error excerpt, it's for Tom, this time from the tracking site's web log. A pipeline of small filters is how log triage is done, on any system, at any size.

## Example

One step of the pattern, on a different file: the two most borrowed books in a library's loans file, leaving out the returns.

```
$ grep -v 'returned' loans.txt | cut -d ' ' -f 2 | sort | uniq -c | sort -rn | head -n 2
     12 dune
      9 emma
```

Your prompt and paths will look different.

## Try it

`logs/access.log` holds 400 requests to the tracking site. The monitor, `192.0.2.10`, makes many of them, all to `/healthz`. In the work folder:

1. Find the **five addresses** that sent the most requests, leaving out the monitor's health checks. Save them, busiest first, each with its count in front as `uniq -c` prints it, in `top.txt`.
2. Count the requests that came back **not found** (status 404, field 8), and save the number in `notfound.txt`.

Stretch: save how many **different** addresses appear in the whole log, monitor included, in `distinct.txt`.

Press **Check** at any point: each goal ticks off on its own. Press **Reset** to start again.

## Hint

For the 404s, look at where else `404` could turn up in a line. Cutting out the status column first keeps the count honest.

## Check

Four goals and a stretch, each checked on its own; addresses and counts are written into the check.

- **health checks left out:** `top.txt` doesn't name `192.0.2.10`.
- **top five saved, busiest first:** `top.txt` holds 5 lines whose addresses are the five busiest, in order (every count is different by design).
- **counts right:** each line is the count then the address, compared word by word, so `uniq -c`'s padding doesn't matter.
- **not-found requests counted:** the first number in `notfound.txt` is 7. More than 7 gets "a 404 can also be part of a path or a size" (one path is `/track/40412` and one response is 404 bytes, so `grep 404` counts 9).
- **different addresses counted (stretch):** the first number in `distinct.txt` is 41.

It draws on: head: the first lines; wc: counting lines, words and bytes; Your first pipe; grep: lines that contain some text; grep -v: the lines that don't match; cut: picking columns; sort: putting lines in order; sort -u: each line once; uniq only sees neighbours; and uniq -c: counting each line.
