+++
key = "what-is-a-path"
work_area = "answer"

[check]
type = "answer"
expected = '''/home/sam/shop/data/stock\.csv/?'''
match = "regex"
hint = "a relative path starts from the folder the program runs in: put that folder first, then the relative path after it."
+++
# What a file and a path are

## Concept

A **file** is a named run of bytes kept on a disk, so it's still there after the program ends. Files sit in **folders**, and folders can sit inside other folders.

A **path** is the route to a file, folder by folder, with a separator between the names: `/` on macOS and Linux, `\` on Windows.

- An **absolute** path starts at the very top: `/home/ana/notes.txt`, or `C:\Users\ana\notes.txt` on Windows.
- A **relative** path starts from the **current folder**, the folder the program is running in. `notes.txt` means "in the current folder", and `docs/notes.txt` means "in the `docs` folder inside it".

In these lessons the current folder is your lesson's own folder, where `main.py` lives.

## Example

A program runs in `/srv/club`. It opens `members.txt`, then `reports/june.txt`. Their full paths are `/srv/club/members.txt` and `/srv/club/reports/june.txt`: the current folder, a `/`, then the relative path.

## Try it

Predict the result. A program runs in the folder `/home/sam/shop`. It opens the relative path `data/stock.csv`.

What is that file's full (absolute) path? Type it in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be `/home/sam/shop/data/stock.csv` (a `/` at the end is allowed). `data/stock.csv` on its own is still relative; `/data/stock.csv` starts at the top of the disk instead of the current folder.
