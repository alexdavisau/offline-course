+++
key = "what-is-a-config"
work_area = "answer"

[check]
type = "answer"
expected = '(?i)(no|nope|not\s+yet)\b.*'
match = "regex"
hint = "think about when Neovim reads the file: only as it starts."
+++
# What a config file is

## Concept

This module builds on the Vim module's **Moving** and **Changing text** chapters. It uses their keys (`i`, `Esc`, `:w`, `:wq`, `:q!`, the motions, `dd`, `d` and `c`, `.`, `u` and the rest) without teaching them again. Take those two chapters first.

A **config file** (short for configuration) is a list of instructions that Neovim runs once, as it starts: "show line numbers", "make tabs 4 columns wide", and so on. Neovim reads it from top to bottom, carries out each line, and then opens your file.

Because it's read only at start, changing the config file does nothing to a Neovim that's already running. The change shows the **next** time Neovim starts: quit, start it again, and the new instruction runs.

## Example

Leo opens his config file, adds an instruction to show line numbers, and saves with `:wq`. Neovim closes. He starts Neovim again, and now the line numbers are there.

## Try it

Mia adds a line to her config file and saves it with `:w`, staying in Neovim. Has the change happened yet? Answer yes or no in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Hint

Saving writes the file to disk. When does Neovim read it?

## Check

The answer must be "no" (any capitals; "no, not yet" and "not yet" also pass). "yes" fails.
