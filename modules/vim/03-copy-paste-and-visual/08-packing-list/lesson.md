+++
key = "packing-list"
work_area = "neovim"
editable = ["practice.txt"]
project = true
builds_on = ["save-and-quit", "counts", "file-ends", "undo-redo", "what-is-a-register", "yank-and-put", "put-above", "visual", "visual-line", "visual-block", "block-insert"]

[check]
type = "criteria"

[[check.items]]
name = "socks doubled"
[check.items.check]
type = "python"
script = "check.py"
args = ["socks"]

[[check.items]]
name = "toiletries together"
[check.items.check]
type = "python"
script = "check.py"
args = ["toiletries"]

[[check.items]]
name = "every item has a dash"
[check.items.check]
type = "python"
script = "check.py"
args = ["dashes"]

[[check.items]]
name = "file matches the target exactly"
[check.items.check]
type = "file_equals"
file = "practice.txt"
expected = """
# packing list
## clothes
- socks
- socks
- jumper
## toiletries
- toothbrush
- toothpaste
- sunscreen
## documents
- passport
- tickets
"""
+++
# Project: the packing list

## Concept

This is the chapter's project. There's no new idea in it: you'll copy, move and add to lines with registers and Visual mode, all together.

`practice.txt` is a packing list for a weekend away, written in a hurry: one pair of socks for two days, the toothpaste and sunscreen filed under documents, and no marks to tick things off with. Picking between `yy`, `dd`, `V` and a block for each job is the skill you're practising.

## Example

A smaller list, with the cursor on line 1:

```
## food
bread
## drinks
cheese
juice
```

| You press | What happens |
|---|---|
| `3j` then `dd` | `cheese` is cut; the cursor lands on `juice` |
| `gg` then `p` | `cheese` goes in below `## food` |
| `j` then `Ctrl-v`, `j`, `I`, type `* `, `Esc` | `* cheese` and `* bread` |

The file afterwards:

```
## food
* cheese
* bread
## drinks
juice
```

## Try it

Tidy `practice.txt` so that it reads exactly this:

```
# packing list
## clothes
- socks
- socks
- jumper
## toiletries
- toothbrush
- toothpaste
- sunscreen
## documents
- passport
- tickets
```

That means:

- copy the `socks` line, so there are two;
- move `toothpaste` and `sunscreen`, together, to just under `toothbrush`;
- put `- ` in front of every item, but not the `#` headings.

Save and quit with `:wq`, then press **Check**. Each goal ticks off on its own, so you can check part-way: save with `:w`, press **Check**, and carry on. Press **Reset** to start again.

## Hint

Do the copying and moving first, so each group's items sit together. Then each group needs just one block for its dashes.

## Check

Four named goals, each checked on its own:

- **socks doubled:** exactly two lines reading `socks` (with or without `- ` in front), both under `## clothes`.
- **toiletries together:** `toothbrush`, `toothpaste` and `sunscreen` under `## toiletries`, and neither of the moved two still under `## documents` (copied rather than moved fails).
- **every item has a dash:** every line that isn't a `#` heading starts with `- `, and none with two dashes.
- **file matches the target exactly:** `practice.txt` is the twelve lines above.

Spaces at the end of a line, and blank lines at the end of the file, are ignored by the first three goals; the last one ignores spaces at the end of a line. The check sees only the saved file, so any keys that get it there pass.

It draws on: Typing, saving and quitting; Counts; Jumping to the top and bottom; Undo and redo; What a register is; Copying with y, pasting with p; Putting above with P, and moving lines; Selecting text with v; Selecting whole lines with V; Selecting a block with Ctrl-v; and Typing on every line: I and A in a block.
