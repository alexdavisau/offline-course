+++
key = "strict-mode"
revision = 1
work_area = "editor"
editable = ["nightly.sh", "scans/tonight.txt"]

[check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\""]
timeout_secs = 10

[run]
cmd = ["sh", "-c", "exec bash \"$WORK_DIR/nightly.sh\""]
+++
# Stopping on errors: set -euo pipefail

## Concept

By default a bash script carries on after a failing command, so one missing file can lead to a wrong result and a cheerful "done". One line after the shebang makes it stop instead:

```
set -euo pipefail
```

- `-e`: stop at the first command that fails, with its exit code;
- `-u`: using a variable that was never set is an error, not an empty value;
- `-o pipefail`: a pipeline fails if **any** part of it fails. Without it, only the last command counts, so `cat missing.txt | wc -l` "succeeds" and prints `0`.

This is called **strict mode**. Older versions of `sh`, such as Ubuntu 24.04's, have no `pipefail`, so scripts that use it should run with `bash`, as this course's do.

## Example

```
#!/usr/bin/env bash
set -euo pipefail
cat rota.txt | wc -l
echo 'rota checked'
```

With no `rota.txt`, `cat` fails, the pipeline fails, and the script stops before `rota checked`, with exit code 1.

## Try it

`nightly.sh` counts tonight's scans into `summary.txt` and says `done`. If `scans/tonight.txt` is missing, it still writes a summary and says `done`. Make it stop at the first error instead, and still work as before when the file is there.

Press **Run** to try it; to see the failure, rename `tonight.txt` in the line `input=scans/tonight.txt` for a moment. Then press **Check**. Press **Reset** to go back to the starting files.

## Hint

If it still says `done` with the file missing, look at where the error happens: inside a pipeline, which `-e` alone doesn't see.

## Check

The check runs a copy of `nightly.sh` with `bash` twice. With `scans/tonight.txt` missing, it must exit with a code other than 0, print no `done` and leave no `summary.txt`. With a longer `scans/tonight.txt` in place, it must exit with 0, print `done` and write the right count to `summary.txt`.

Mistakes and their messages: unchanged; `set -e` without `-o pipefail` (the failure inside the pipeline isn't seen); strict mode set after the line that fails; an `exit 1` that fails good input too.
