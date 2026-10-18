+++
key = "plugin-managers"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)(:?\s*packadd\s+ruler|vim\.cmd\.packadd\s*\(\s*["']ruler["']\s*\)|vim\.cmd\s*\(\s*["']packadd\s+ruler["']\s*\))'''
match = "regex"
hint = "ruler is under opt, so it waits: which command loads a waiting plugin?"
+++
# Plugin managers

## Concept

A **plugin manager** is a plugin that fetches other plugins for you, usually from GitHub, puts them in folders like the ones in this chapter, and loads them. Many people use one: it saves typing a folder path for every plugin, and keeps them up to date.

But it does nothing Neovim can't do itself. Underneath, a plugin is still a folder on the runtime path, a `start` folder still loads at start, and an `opt` folder still waits for `:packadd`. Some managers name their folders differently, but the same rules apply.

This course works offline, so it uses Neovim's own packages, with no manager.

## Example

A manager has downloaded `tidy` into `pack/mgr/start/tidy`. What do you need to do to load it?

**Nothing**: it's under `start`, so it loads as Neovim starts.

## Try it

Predict the answer. A manager has downloaded `ruler` into `pack/mgr/opt/ruler`. What one command loads it now?

Type the command in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be `:packadd ruler` (with or without the `:`), or the Lua form `vim.cmd.packadd("ruler")` or `vim.cmd("packadd ruler")`. `require("ruler")` and a manager's own command, such as `:Lazy`, fail.
