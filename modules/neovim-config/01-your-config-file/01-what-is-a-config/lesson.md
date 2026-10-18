+++
key = "what-is-a-config"
work_area = "answer"

[check]
type = "answer"
expected = '(?i)(no\b|nope\b|not\s+(yet|until)\b).*'
match = "regex"
hint = "think about when Neovim reads the file."
+++
# What a config file is

## Concept

This module starts where the Vim module's **Moving** and **Changing text** chapters end. It uses their keys (`i`, `Esc`, `x`, `dd`, `:w`, `:wq`, motions and the rest) without teaching them again.

A **config file** is a list of instructions that Neovim runs **once, as it starts**: turn this on, make that key do something else, load this plugin. After that, Neovim doesn't look at the file again.

So changing the file changes nothing straight away. Saving it with `:w` puts the new text on disk, but the Neovim that's already running read the old version when it started. The change shows the next time Neovim starts: quit, and start it again.

In this course, that's `:wq`, then the **Reopen** button.

## Example

Jo adds a line to her config file that turns on line numbers. She saves and quits with `:wq`, then starts Neovim again.

Neovim reads the file as it starts, so this time the new line runs. Has the change happened? **Yes**: the line numbers are there.

## Try it

Mia adds a line to `init.lua`, her config file, and saves it with `:w`. She stays in Neovim: she doesn't quit.

Has the change happened yet? Type yes or no in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be no (any capitals, with or without a reason after it, such as "no, not yet" or "not until a restart").
