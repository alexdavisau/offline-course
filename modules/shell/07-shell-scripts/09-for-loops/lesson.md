+++
key = "for-loops"
revision = 1
work_area = "editor"
editable = ["sizes.sh", "logs/brisbane.log", "logs/melbourne.log", "logs/sydney.log", "logs/README.txt"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
timeout_secs = 10

[run]
cmd = ["sh", "-c", "exec bash \"$WORK_DIR/sizes.sh\""]
+++
# Loops: for

## Concept

A `for` loop runs the same lines once for each item in a list, with a variable holding the current item:

```
for f in photos/*.jpg; do
    echo "photo: $f"
done
```

The lines between `do` and `done` run once per matching file, with `$f` set to each name in turn (`photos/beach.jpg`, then `photos/dog.jpg`…), in sorted order. A pattern such as `photos/*.jpg` lists only the names that match it.

Inside the loop, write `"$f"` in double quotes: a file name with a space in it must stay one word.

## Example

```
#!/usr/bin/env bash
for f in minutes/*.txt; do
    n=$(wc -l < "$f")
    echo "$f has $n lines"
done
```

Press **Run**, and it prints a line for each `.txt` file in `minutes/`:

```
minutes/april.txt has 12 lines
minutes/may.txt has 9 lines
```

## Try it

`logs/` holds one log per depot, plus a `README.txt`. Make `sizes.sh` print one line for each `.log` file in `logs/`, in this form:

```
logs/brisbane.log: 4 lines
```

Use a loop, so a new log is counted too. Press **Run** to try it, then press **Check**. Press **Reset** to go back to the starting files.

## Hint

If the check says a log with a space in its name broke the loop, put `"$f"` in double quotes everywhere inside the loop.

## Check

The check runs a copy of `sizes.sh` with `bash`, then adds a fourth log, `logs/alice springs.log`, to the copy and runs it again. Each run must print one `NAME: N lines` line per `.log` file, with the right counts. The `logs/` in front of each name may be left out, and runs of spaces are made single, so a Mac's padded number passes.

Mistakes and their messages: the lines typed in (the new log is missing); `$f` unquoted (the name with a space breaks it); every file in `logs/`, not just the `.log` files; `wc -l "$f"` without `<` (the number and name the wrong way round).
