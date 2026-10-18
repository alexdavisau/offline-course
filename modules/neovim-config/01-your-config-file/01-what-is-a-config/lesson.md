+++
key = "what-is-a-config"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)(no\b|nope\b|not\s+(yet|until)\b).*'''
match = "regex"
hint = "think about when Neovim reads its config file."
+++
# What a config file is

## Concept

This module builds on the Vim module's chapters **Moving** and **Changing text**. You'll use their keys, such as `i`, `Esc`, `j`, `w`, `$`, `x`, `dd`, `u`, `:w`, `:wq` and `:q!`, and nothing else is assumed.

A **config file** is a list of instructions you write for Neovim: "show line numbers", "make tabs 4 columns wide", "when I press this key, do that instead". Neovim's config file is called `init.lua`.

Neovim runs those instructions **once, as it starts**. After that it doesn't read the file again. So a change you save to `init.lua` shows the next time Neovim starts, not before.

In this course the Neovim panel has a **Reopen** button: after `:wq`, press **Reopen** to start Neovim again with your changed config.

## Example

Leo adds a line to `init.lua` that turns on line numbers. He saves and quits with `:wq`, then starts Neovim again.

Has the change happened? **Yes**: Neovim read `init.lua` again as it started, so the line numbers show.

## Try it

Predict the result. Mia adds a line to `init.lua` and saves with `:w`, staying in Neovim.

Has the change happened yet? Answer yes or no in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be no (any capitals; "No, not yet" and "not until a restart" pass too). "Yes" fails.
