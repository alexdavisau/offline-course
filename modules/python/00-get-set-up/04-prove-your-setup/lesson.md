+++
key = "prove-your-setup"
work_area = "answer"
project = true
builds_on = ["what-python-does", "get-set-up", "python-prompt"]

[check]
type = "answers"

[[check.items]]
label = "Your Python version"
match = "regex"
expected = '(?i)(python\s+)?(3\.(1\d|[2-9]\d)|[4-9]\.\d+)(\.\d+)*\S*'
hint = "copy the number your version command printed after the word Python. It must be 3.10 or later."

[[check.items]]
label = 'What Python shows for "all set"'
match = "regex"
expected = "'all set'"
hint = "type what Python printed under your line, quotes and all."
+++
# Project: prove your setup

## Concept

This project brings no new idea. It collects two things from the computer you practise on, which together show that Python is installed and working: its version, and its reply to one line typed at its prompt.

## Example

Ana runs her version command, and it prints:

```
Python 3.11.9
```

Her version is **3.11.9**: the number after the word Python. It's later than 3.10, so it's new enough.

## Try it

On the computer you practise on:

1. Run the version command from **Install Python** and note the number it prints.
2. Start Python's prompt, type `"all set"` (with the double quotes) and press Enter. Note Python's reply, then leave with `exit()`.

Type the version in the first box and Python's reply in the second, exactly as shown. Press **Check** when both boxes are filled in. Press **Reset** to clear the boxes.

## Hint

Python writes text back in single quotes, whichever quotes you typed.

## Check

Box 1 must be a version of 3.10 or later, with or without the word Python in front (`3.12.4`, `Python 3.10`). 3.9 and earlier fail. Box 2 must be `'all set'`, in single quotes: `all set` without quotes, or `"all set"` as typed, fail. Draws on **What Python is, and which one you need**, **Install Python** and **Python's prompt**.
