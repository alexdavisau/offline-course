+++
key = "plugin-managers"
work_area = "answer"

[check]
type = "answer"
expected = '(?i)[\x22\x27\x60]?(:?\s*packadd!?\s+ruler|vim\.cmd\.packadd\s*\(\s*[\x22\x27]ruler[\x22\x27]\s*\)|vim\.cmd\s*\(\s*[\x22\x27]packadd!?\s+ruler[\x22\x27]\s*\))[\x22\x27\x60]?'
match = "regex"
hint = "the manager only put the folder there. Which command loads a plugin from opt/?"
+++
# What a plugin manager does

## Concept

Most Neovim users install plugins with a **plugin manager**, a plugin whose job is other plugins. You list the plugins you want, and the manager:

1. **downloads** each one, usually from GitHub, into a folder on your computer, often a `pack/<group>/start/` or `opt/` folder like the ones you've made;
2. **loads** them, at start or when they're needed, with the same steps you've used: putting folders on the runtime path, `:packadd`, `require`, `setup`.

So a manager does nothing Neovim can't do itself. It saves typing and keeps plugins up to date.

This course stays offline, so it uses Neovim's own packages and no manager. What you've learned is what a manager does for you.

## Example

A manager downloads `notes` into `pack/mgr/start/notes`. Because it's under `start/`, Neovim loads it at the next start, with no command at all.

## Try it

A manager has downloaded `ruler` into `pack/mgr/opt/ruler`. What one command loads it now? Type the command in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Hint

It's under `opt/`, so it waits. You met the command in **Plugins that wait: packadd**.

## Check

The answer must be `:packadd ruler` (with or without the `:`), or `vim.cmd.packadd("ruler")`. `require("ruler")` and `:Lazy` fail.
