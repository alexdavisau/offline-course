+++
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "line one\nline two\nline three\nline seven\nline eight\n"
+++
# Counts

## Assignment

Most motions and commands take a count first: `3j` moves down three lines, `5w` moves forward five words, and `2dd` deletes two lines.

Delete lines 4 to 6, the three lines that start with `remove`. Move to line 4 with `3j` from the top, then delete all three at once with `3dd`.

Keys in this lesson: `3j`, `5w`, `2dd`, `3dd`.

When you are done, save and quit with `:wq`. If you get into a mess, press Reset to start the lesson over.

## Check

The three `remove` lines must be gone, and the other five lines must be unchanged.
