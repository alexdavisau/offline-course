+++
key = "grep-invert"
revision = 1
work_area = "terminal"
editable = ["logs/access.log"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# grep -v: the lines that don't match

## Concept

`-v` turns grep around: it prints the lines that **don't** contain the text.

```
$ grep -v 'draft' files.txt
```

prints every line of `files.txt` without `draft` in it.

It's how you drop noise: lines you know about and don't care about, so that what's left is what needs reading.

## Example

```
$ cat rsvps.txt
Priya: yes
Sam: maybe
Lee: yes
$ grep -v 'yes' rsvps.txt
Sam: maybe
```

Your prompt and paths will look different.

## Try it

A monitor checks the tracking site every few minutes by asking for the page `/healthz`. Those checks fill `logs/access.log` and hide the real visits.

Save every line of `logs/access.log` that does **not** mention `healthz` in a new file, `real.txt`.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

The same grep that would find the health checks, plus one option.

## Check

`real.txt` must hold exactly the 22 lines without `healthz`, in the log's order (written into the check).

Mistakes and their messages: no `-v` (only the health checks); some health checks left; lines missing.
