+++
key = "stderr-to-file"
revision = 1
work_area = "terminal"
editable = ["noisy.sh"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
+++
# Saving errors: 2>

## Concept

`2>` sends **standard error** to a file, the way `>` sends standard output. The 2 is standard error's number (standard output is 1, which `>` uses without saying so). Write it with no space between the `2` and the `>`.

One command can use both: results to one file, errors to another.

```
$ ls photos nothere > found.txt 2> problems.txt
```

`/dev/null` is a special file that keeps nothing: whatever goes in is thrown away. `2>/dev/null` hides error messages you expect and don't care about. Use it with care: a hidden error is still an error.

A file of commands is a **script**. `sh noisy.sh` runs the commands in `noisy.sh`, one after another, as if you had typed them.

## Example

`ping-depots.sh` prints one line per depot that answers, and a warning for each that doesn't:

```
$ sh ping-depots.sh > answered.txt 2> warnings.txt
$ cat warnings.txt
warning: PER depot didn't answer
```

Nothing shows on the screen: both kinds of output went into files. Your prompt and paths will look different.

## Try it

Your work folder holds `noisy.sh`, a stand-in for the nightly backup job. It prints three status lines and two warnings. Run it with `sh noisy.sh` first, to see them all on the screen.

Then run it again so that its **status lines** go to `out.txt` and its **warnings** go to `errors.txt`.

Press **Check** when you're done. Press **Reset** to start again.

## Hint

One line does it: `sh noisy.sh`, then `>` and one file, then `2>` and the other. If the warnings still show on the screen, standard error hasn't been sent anywhere yet.

## Check

`out.txt` must hold exactly the three status lines and `errors.txt` exactly the two warnings (both written into the check). A discard with `2>/dev/null` can't be checked: the warnings leave no trace, so `errors.txt` would be missing.

Mistakes and their messages: no `2>` (the warnings went to the screen, so `errors.txt` is missing); everything in `out.txt`; `errors.txt` empty.
