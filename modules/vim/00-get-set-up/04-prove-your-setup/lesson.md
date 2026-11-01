+++
key = "prove-your-setup"
work_area = "answer"
project = true
builds_on = ["what-neovim-does", "get-set-up", "start-screen"]

[check]
type = "answers"

[[check.items]]
label = "Your Neovim version"
match = "regex"
expected = '(?i)(nvim\s+)?v?(0\.(1\d|[2-9]\d)|[1-9]\d*\.\d+)(\.\d+)*\S*'
hint = "copy the number after NVIM v on the first line of nvim --version. It must be 0.10 or later."

[[check.items]]
label = 'The command shown "to optimize Nvim"'
match = "regex"
expected = '(?i)(type\s+)?:checkhealth(\s*<enter>|\s+(and\s+)?(press\s+)?enter)?'
hint = "open the start screen with nvim and find the line ending \"to optimize Nvim\"."
+++
# Project: prove your setup

## Concept

This project brings no new idea. It collects two things from the computer you practise on, which together show that Neovim is installed and working: its version, and a line from its start screen.

## Example

Ana runs `nvim --version`, and its first line reads:

```
NVIM v0.11.3
```

Her version is **0.11.3**: the number after `NVIM v`. It's later than 0.10, so it's new enough.

## Try it

On the computer you practise on:

1. Run `nvim --version` and note the version on its first line.
2. Start Neovim with `nvim` and find the start screen's line that ends "to optimize Nvim". Note its command, then close Neovim the way the start screen says.

Type the version in the first box and the command in the second, without the `<Enter>`. Press **Check** when both boxes are filled in. Press **Reset** to clear the boxes.

## Hint

The command starts with a `:` and is one long word.

## Check

Box 1 must be a version of 0.10 or later, with or without `NVIM v` in front (`0.10.4`, `v0.11.3`). 0.9 and earlier fail. Box 2 must be `:checkhealth` (also with `<Enter>` or a leading "type"); `checkhealth` without the colon fails. Draws on **Which Neovim you need**, **Install Neovim** and **Neovim's start screen**.
