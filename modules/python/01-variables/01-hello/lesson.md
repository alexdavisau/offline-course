+++
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15
+++
# Hello

## Assignment

Open `main.py` and make the program print exactly `Hello, world` using `print`. Text in Python goes inside quotes.

Save the file, then press Check. Press Reset to start the lesson over.

## Check

Running `main.py` must print `Hello, world` and nothing else.
