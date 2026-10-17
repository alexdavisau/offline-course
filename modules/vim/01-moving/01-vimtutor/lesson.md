+++
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "shopping list\nmilk\nbread\ntea\n"
+++
# Vimtutor first

## Assignment

Start with the built-in tutorial. In Neovim, run `:Tutor`, work through lessons 1 and 2, then leave it with `:q`.

Then open `practice.txt` and delete line 3, the one that says `eggs`. Put the cursor on it and press `dd`.

Keys in this lesson: `:Tutor`, `:q`, `:wq`.

When you are done, save and quit with `:wq`. If you get into a mess, press Reset to start the lesson over.

## Check

`practice.txt` must be the same as before, with the `eggs` line gone.
