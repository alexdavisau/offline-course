+++
key = "help"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "vim notes\nw moves by word\n}\n"
+++
# Reading Neovim's built-in help

## Concept

Neovim carries its own manual, so you never need the internet to look something up. `:help` followed by a topic opens that topic's page in a new window, above your file. `:q` closes the help window and leaves your file open.

Every help topic has a **tag**: its exact name. On the help page, the tag is written between two asterisks, like `*w*`. The tag is the text inside, without the asterisks.

## Example

`:help w` then `Enter` opens the help for the `w` motion. The cursor lands on a line ending in `*w*`, so the tag is `w`. The text under it explains what `w` does. `:help motion.txt` opens the whole page of motions. `:q` closes the help again.

## Try it

Use `:help }` to find the help for the `}` key. Read the tag on the line the cursor lands on, then close the help with `:q`.

The last line of `practice.txt` says `TAG`. Replace that word with the tag you found: go to the line, delete the word with `dw`, then type the tag in Insert mode. Save and quit with `:wq`.

Press **Check** when Neovim has closed. Press **Reset** to start again.

## Hint

Leave the asterisks out. The tag is only the characters between them.

## Check

`practice.txt` must keep its first two lines, and its last line must hold the help tag for `}`, which is `}`.
