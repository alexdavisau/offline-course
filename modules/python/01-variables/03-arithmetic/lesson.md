+++
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15
+++
# Arithmetic

## Assignment

Three prices are already set at the top of `main.py`. Use them to define:

- `total`: the three prices added together
- `average`: `total` divided by 3, using `/` (always gives a float)
- `groups`: how many whole groups of 4 fit in `total`, using `//`
- `remainder`: what is left over after those groups, using `%`

Don't type the answers in by hand; let Python calculate them.

Save the file, then press Check. Press Reset to start the lesson over.

## Check

All four values must be correct, including the type: `/` gives a float, while `//` and `%` on whole numbers give ints.
