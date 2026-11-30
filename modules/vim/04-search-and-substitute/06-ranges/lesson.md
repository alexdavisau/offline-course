+++
key = "ranges"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "Week 1\ntodo: paint the fence\ntodo: fix the gate\nWeek 2\ndone: clean the gutters\ndone: trim the hedge\ndone: mow the lawn\nWeek 3\ntodo: wash the windows\n"
+++
# Choosing the lines: ranges

## Concept

`%` is one **range**: all lines. A range can name any run of lines, written between the `:` and the command:

| Range | Lines |
|---|---|
| `:3,6s/…` | lines 3 to 6 |
| `:.,$s/…` | from the cursor's line (`.`) to the last line (`$`) |
| `:.,+2s/…` | the cursor's line and the two after it |
| `:'<,'>s/…` | the lines selected in Visual mode |

The last one is the easiest: select the lines with `V`, then press `:`. Vim types `:'<,'>` for you, and you carry on with `s/old/new/`.

To see line numbers while you work, type `:set number`. They show down the side, and aren't part of the file.

## Example

A file of ten numbered steps, where steps 4 to 6 say `soon`:

| You type | What changes |
|---|---|
| `:4,6s/soon/now/` | `soon` becomes `now` on lines 4, 5 and 6 only |
| `V`, `2j`, `:` then `s/now/later/` | the three selected lines |

## Try it

In `practice.txt`, the Week 2 jobs are finished. Change `todo` to `done` on those three lines only, with one `:s` and a range. Week 1 and Week 3 keep their `todo`.

Save and quit with `:wq`, then press **Check**. Press **Reset** to start again.

## Hint

`:set number` shows that the Week 2 jobs are lines 5 to 7. Or select them with `V` and let Vim fill the range in.

## Check

`practice.txt` must read with `todo` changed to `done` on lines 5, 6 and 7 only (spaces at the end of a line are ignored). The check sees only the saved file, so `:5,7s`, `:'<,'>s`, `:.,+2s` and three `cw` changes all pass.
