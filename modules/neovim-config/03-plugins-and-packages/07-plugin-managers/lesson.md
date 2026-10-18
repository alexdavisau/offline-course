+++
key = "plugin-managers"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((it[’']?s|it is|run|type|use)\s+)?(:?\s*packadd\s+ruler|vim\.cmd\.packadd\s*\(\s*["']ruler["']\s*\)|vim\.cmd\s*\(\s*["']packadd\s+ruler["']\s*\))'''
match = "regex"
hint = "the manager's work is done once the folder is there: think about what loads a plugin under opt/."
+++
# Plugin managers

## Concept

Most people's configs use a **plugin manager**: a plugin that downloads other plugins, usually from GitHub, and loads them.

It does nothing Neovim can't do by itself. It puts each plugin's folder in a package folder like the ones in the last two lessons, then loads it: plugins under `start/` load at start, and the ones under `opt/` wait for `:packadd`, which the manager runs for you when it's time. Its extras are the downloading, updating and choosing *when* to load.

So a manager is a convenience, not a requirement. Once you know packages, you can read any manager's folders and see what it did.

This course works offline, so it doesn't download anything and uses packages directly.

## Example

A manager has downloaded `marks` into `pack/mgr/start/marks`. What loads it? **Nothing more**: it's under `start/`, so it loads by itself the next time Neovim starts.

## Try it

A manager has downloaded `ruler` into `pack/mgr/opt/ruler`. What one command loads it now? Type it in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be `:packadd ruler` (with or without the `:`), or its Lua form, `vim.cmd.packadd("ruler")` or `vim.cmd("packadd ruler")`. `require("ruler")` and a manager's own command fail.
