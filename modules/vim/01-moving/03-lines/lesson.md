+++
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "red\ngreen\nblue\n"
+++
# Lines

## Assignment

`0` jumps to the start of a line, `^` to its first non-blank character, and `$` to the end. `gg` goes to the first line of the file and `G` to the last.

Delete the first line and the last line of `practice.txt`. Use `gg`, `dd`, then `G`, `dd`.

Keys in this lesson: `0`, `^`, `$`, `gg`, `G`.

When you are done, save and quit with `:wq`. If you get into a mess, press Reset to start the lesson over.

## Check

Only the three colour lines (`red`, `green`, `blue`) must be left.
