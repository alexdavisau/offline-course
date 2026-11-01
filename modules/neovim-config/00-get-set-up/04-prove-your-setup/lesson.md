+++
key = "prove-your-setup"
work_area = "answer"
project = true
builds_on = ["which-neovim", "get-set-up", "ask-the-version"]

[check]
type = "answers"

[[check.items]]
label = "Your Neovim version"
match = "regex"
expected = '(?i)(nvim\s+)?v?(0\.(1\d|[2-9]\d)|[1-9]\d*\.\d+)(\.\d+)*\S*'
hint = "copy the number after NVIM v on the first line of nvim --version. It must be 0.10 or later."

[[check.items]]
label = "What has('nvim-0.10') shows"
match = "number"
expected = "1"
hint = "type the number Neovim showed at the bottom of the screen."
+++
# Project: prove your setup

## Concept

This project brings no new idea. It collects two things from the computer you practise on, which together show that Neovim is installed and new enough for this module: its version as it prints it, and its own answer when asked about 0.10.

## Example

Ana runs `nvim --version`, and its first line reads:

```
NVIM v0.11.3
```

Her version is **0.11.3**: the number after `NVIM v`. It's later than 0.10, so it's new enough.

## Try it

On the computer you practise on:

1. Run `nvim --version` and note the version on its first line.
2. Start Neovim with `nvim --clean`, type `:echo has('nvim-0.10')` and press Enter. Note what it shows, then close Neovim with `:q`.

Type the version in the first box and what Neovim showed in the second (a whole number). Press **Check** when both boxes are filled in. Press **Reset** to clear the boxes.

## Hint

If the second answer is 0, your Neovim is older than 0.10: go back to **Install Neovim**.

## Check

Box 1 must be a version of 0.10 or later, with or without `NVIM v` in front (`0.10.4`, `v0.11.3`). 0.9 and earlier fail. Box 2 must be the number 1. Draws on **Which Neovim a config needs**, **Install Neovim** and **Asking Neovim its version**.
