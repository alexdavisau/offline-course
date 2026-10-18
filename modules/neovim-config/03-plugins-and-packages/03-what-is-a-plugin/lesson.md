+++
key = "what-is-a-plugin"
work_area = "answer"

[check]
type = "answer"
expected = '(?i)[\x22\x27\x60]?(the\s+)?(file\s+)?plugin/clock(\.lua)?[\x22\x27\x60]?(\s+(file|only))?'
match = "regex"
hint = "only one of the two folders runs by itself; the other waits to be asked."
+++
# What a plugin is

## Concept

A **plugin** adds something to Neovim: a command, a mapping, a new feature. It isn't anything special. A plugin is just a folder that's on the runtime path, holding Lua files in two kinds of folder:

- files in its `plugin/` folder **run by themselves** when Neovim starts;
- files in its `lua/` folder **wait** until some code loads them with `require`.

So a plugin's `plugin/` files usually do the small set-up work (make a command, say), and the bulk of its code sits in `lua/`, loaded only when it's needed. A file in `lua/<name>/init.lua` is what `require("<name>")` loads for a folder.

## Example

A plugin folder holds `plugin/notes.lua` and `lua/notes/init.lua`. At start, `plugin/notes.lua` runs. `lua/notes/init.lua` runs only once something calls `require("notes")`.

## Try it

A plugin folder holds `plugin/clock.lua` and `lua/clock/init.lua`, and nothing calls `require`. Which file runs at start? Type its path in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Hint

Which of the two folders waits for `require`?

## Check

The answer must be `plugin/clock.lua` (`plugin/clock` passes too). `lua/clock/init.lua` and "both" fail.
