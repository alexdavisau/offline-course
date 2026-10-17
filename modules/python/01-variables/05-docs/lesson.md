+++
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15
+++
# Reading the docs offline

## Assignment

Python carries its own documentation, so you never need a browser. In the terminal, run:

```
python3 -m pydoc str.upper
```

Read what `str.upper` does. Then, in `main.py`, set `answer` to the text you would get from `"abc".upper()`.

Save the file, then press Check. Press Reset to start the lesson over.

## Check

`answer` must equal what `"abc".upper()` returns.
