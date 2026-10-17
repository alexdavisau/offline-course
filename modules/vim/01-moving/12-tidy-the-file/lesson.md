+++
key = "tidy-the-file"
work_area = "neovim"
editable = ["practice.txt"]
project = true
builds_on = ["save-and-quit", "delete-lines", "words", "file-ends", "line-ends", "find", "counts"]

[check]
type = "criteria"

[[check.items]]
name = "extra lines deleted"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" extra-lines"]

[[check.items]]
name = "doubled and stray words trimmed"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" trimmed"]

[[check.items]]
name = "typo fixed"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" typo"]

[[check.items]]
name = "file matches the target exactly"
[check.items.check]
type = "file_equals"
file = "practice.txt"
expected = """
Packing list for the beach
- towel
- sunscreen
- hat
- book
- snacks
- water bottle
- umbrella
- phone charger
"""
+++
# Project: tidy the file

## Concept

This is the chapter's project. There's no new idea in it. Instead, you'll use what this chapter taught, all together, to tidy up a messy file.

`practice.txt` is a packing list that someone left half-finished. It has lines that shouldn't be there, words doubled up, notes tacked on the end of lines, and a spelling mistake. Choosing the quickest motion for each fix is the skill you're practising.

You'll draw on these lessons:

- **Deleting lines** and **Counts**, to remove whole lines.
- **Jumping to the top and bottom**, to reach the first and last lines.
- **Moving by word**, **Jumping along a line** and **Finding a character on a line**, to reach a spot on a line and delete part of it.
- **Typing, saving and quitting**, to type a missing letter and save.

## Example

A smaller messy file, with the cursor on line 1:

```
REMOVE ME
- apples apples
- pears (ripe ones)
```

| You press | What happens |
|---|---|
| `dd` | `REMOVE ME` is gone |
| `w` `w` then `D` | `- apples ` is left; Check ignores spaces at the end of a line |
| `j` `0` `f(` `h` `D` | `- pears` is left |

The file afterwards:

```
- apples
- pears
```

There's more than one way to make each fix. Any keys are fine, as long as the file ends up right.

## Try it

Tidy `practice.txt` so that it reads exactly this:

```
Packing list for the beach
- towel
- sunscreen
- hat
- book
- snacks
- water bottle
- umbrella
- phone charger
```

That means:

- delete the first and last lines, the second `- hat` and the three `junk line` lines;
- trim `- sunscreen sunscreen`, `- book (the one …)` and `DRAFT DRAFT - water bottle` down to the words above;
- fix the spelling of `umbrela`.

Save and quit with `:wq`, then press **Check**. Each goal ticks off on its own, so you can check part-way: save with `:w`, press **Check**, and carry on. Press Reset to start again.

## Hint

Three lines in a row can go with one count and `dd`. For `DRAFT DRAFT - water bottle`, find the `-` and delete back to the start of the line.

## Check

Four named goals, each checked on its own:

- **extra lines deleted:** no `XXX`, `junk line` or `end of draft` lines are left, and `- hat` appears once.
- **doubled and stray words trimmed:** there are lines reading exactly `- sunscreen`, `- book` and `- water bottle`.
- **typo fixed:** there's a line reading exactly `- umbrella`.
- **file matches the target exactly:** `practice.txt` is the nine lines above. Spaces at the end of a line are ignored.

It draws on: Typing, saving and quitting; Moving with h, j, k and l; Motions and operators; Deleting lines; Moving by word; Jumping to the top and bottom; Jumping along a line; Finding a character on a line; and Counts.
