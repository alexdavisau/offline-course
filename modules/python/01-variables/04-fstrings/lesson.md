+++
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15
+++
# f-strings

## Assignment

An f-string puts variables straight into text: `f"Hi {name}"`. Put an `f` before the opening quote, and wrap each variable in braces.

`name` and `age` are set in `main.py`. Build `summary` as an f-string that produces exactly:

```
Sam is 17 years old.
```

Save the file, then press Check. Press Reset to start the lesson over.

## Check

`summary` must equal the text above, and must be built with an f-string using the variables rather than typed out in full.
