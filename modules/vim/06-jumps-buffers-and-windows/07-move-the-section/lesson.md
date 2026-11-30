+++
key = "move-the-section"
work_area = "neovim"
editable = ["notes.txt", "archive.txt"]
project = true
builds_on = ["save-and-quit", "counts", "file-ends", "yank-and-put", "visual-line", "search", "marks", "jump-list", "buffers-windows-tabs", "buffers", "splits"]

[check]
type = "criteria"

[[check.items]]
name = "2025 section gone from the notes"
[check.items.check]
type = "python"
script = "check.py"
args = ["gone"]

[[check.items]]
name = "2025 section at the end of the archive"
[check.items.check]
type = "python"
script = "check.py"
args = ["archived"]

[[check.items]]
name = "archive's 2024 section kept"
[check.items.check]
type = "python"
script = "check.py"
args = ["kept"]

[[check.items]]
name = "notes.txt matches the target exactly"
[check.items.check]
type = "file_equals"
file = "notes.txt"
expected = """
# Garden notes

## 2026
- new veggie bed
- compost bin from the council
"""

[[check.items]]
name = "archive.txt matches the target exactly"
[check.items.check]
type = "file_equals"
file = "archive.txt"
expected = """
# Archive

## 2024
- moved in
- cleared the back yard

## 2025
- planted the lemon tree
- fixed the fence
- the tomatoes failed
"""
+++
# Project: move the section

## Concept

This is the chapter's project. There's no new idea in it: you'll move text from one file to another, with buffers or windows and the jumps that get you around.

`notes.txt` holds this year's garden notes, and last year's are still in it. They belong at the end of `archive.txt`, which keeps the older years. The register is shared by every buffer and window, so a cut in one file can be put in the other.

## Example

One step of the pattern, on different files: moving the `## Old` heading and its two lines from `a.txt` to the end of `b.txt`, with the cursor on the heading:

| You type | What happens |
|---|---|
| `V`, `2j`, `d` | the three lines are cut |
| `:w` | `a.txt` is saved without them |
| `:e b.txt` | `b.txt` fills the window |
| `G`, `p` | the lines go in at the end |
| `:w` | `b.txt` is saved |

## Try it

Move the `## 2025` section from `notes.txt` to the end of `archive.txt`, so the two files read:

`notes.txt`:

```
# Garden notes

## 2026
- new veggie bed
- compost bin from the council
```

`archive.txt`:

```
# Archive

## 2024
- moved in
- cleared the back yard

## 2025
- planted the lemon tree
- fixed the fence
- the tomatoes failed
```

Each file has one blank line before each `##` heading. Open `archive.txt` with `:e` or in a split. Save both and quit with `:wqa`, then press **Check**. Each goal ticks off on its own, so you can check part-way: save with `:wa`, press **Check**, and carry on. Press **Reset** to start again.

## Hint

Cut the blank line above `## 2025` together with the section: five lines with `V`. Then the notes keep one blank line, and the archive gets the blank line it needs before the new heading.

## Check

Five named goals, each checked on its own:

- **2025 section gone from the notes:** none of the four 2025 lines left in `notes.txt`, and the 2026 section still at its end.
- **2025 section at the end of the archive:** `archive.txt` ends with the 2025 heading and its three lines, in order, with a blank line before them.
- **archive's 2024 section kept:** `archive.txt` starts with its title, a blank line and the 2024 section, unchanged.
- **notes.txt matches the target exactly** and **archive.txt matches the target exactly:** the two files above.

Spaces at the end of a line, and blank lines at the end of a file, are ignored by the first three goals; the last two ignore spaces at the end of a line. The check sees only the saved files, so retyping also passes, as does yanking first and deleting after.

It draws on: Typing, saving and quitting; Counts; Jumping to the top and bottom; Copying with y, pasting with p; Selecting whole lines with V; Searching with / and ?; Bookmarks in a file: marks; Going back: the jump list; Buffers, windows and tabs; Opening another file: :e, :ls and :b; and Two files side by side: splits.
