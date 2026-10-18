+++
key = "what-is-a-plugin"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((it[’']?s|only)\s+)?(the\s+)?(file\s+|one\s+)?((in\s+)?`?plugin/(clock\.lua)?`?)(\s+(file|one))?(\s+only)?(\s+runs(\s+at\s+start)?)?'''
match = "regex"
hint = "nothing calls require, so only one of the two folders runs by itself."
+++
# What a plugin is

## Concept

A **plugin** adds something to Neovim: a command, a mapping, a new option. It's just a folder of files on the runtime path. Two folders inside it matter:

- files in `plugin/` run **by themselves**, as Neovim starts;
- files in `lua/` **wait**: they run only when something calls `require` for them.

`require` also finds a folder: `require("x")` loads `lua/x/init.lua` when there's no `lua/x.lua`. So a plugin can keep its Lua code in `lua/<its name>/`, and loading it by name works.

## Example

A plugin folder holds `plugin/notes.lua` and `lua/notes/init.lua`, and the config's `init.lua` has the line `require("notes")`.

**Both** files run: `plugin/notes.lua` by itself as Neovim starts, and `lua/notes/init.lua` because the config called `require("notes")`.

## Try it

Predict the result. A plugin folder holds `plugin/clock.lua` and `lua/clock/init.lua`, and nothing calls `require`.

Which file runs at start? Type its path, as written here, in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be `plugin/clock.lua` (also "the one in plugin/" or "plugin/clock.lua only"). `lua/clock/init.lua` and "both" fail.
