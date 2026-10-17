+++
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "morning notes\nthe quick brown jumps over the lazy dog\nthis line stays as it is\n"
+++
# Words

## Assignment

`w` jumps to the start of the next word, `b` back to the start of the previous one, and `e` to the end of the current one. Put `d` in front of a motion to delete across it: `dw` deletes to the start of the next word.

On line 2, delete the fourth word (`fox`) using `dw`. Try `www` to get there first.

Keys in this lesson: `w`, `b`, `e`, `dw`.

When you are done, save and quit with `:wq`. If you get into a mess, press Reset to start the lesson over.

## Check

Line 2 must read `the quick brown jumps over the lazy dog`. The other lines must not change.
