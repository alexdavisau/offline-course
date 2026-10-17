+++
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "vim notes\nw moves by word\n}\n"
+++
# Help offline

## Assignment

Neovim ships with its own manual. `:help w` opens the help for the `w` motion, and `:help motion.txt` opens the whole page of motions. Close a help window with `:q`.

Use `:help }` to find the help topic for the `}` key. The topic's name is its help tag, which sits between asterisks on the heading line. Add that tag as a new last line of `practice.txt`, on a line by itself.

Keys in this lesson: `:help w`, `:help motion.txt`, `:help }`.

When you are done, save and quit with `:wq`. If you get into a mess, press Reset to start the lesson over.

## Check

`practice.txt` must keep its two lines and gain one new last line holding the help tag.
