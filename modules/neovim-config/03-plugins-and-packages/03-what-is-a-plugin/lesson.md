+++
key = "what-is-a-plugin"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((it[’']?s|it is|the one in|the file in|the file|the one|only|just)\s+)?(the\s+)?plugin(/(clock(\.lua)?)?)?(\s+(one|file|folder))?(\s+(one|file))?(\s+(only|alone))?'''
match = "regex"
hint = "only one of the two folders runs its files by itself."
+++
# What a plugin is

## Concept

A **plugin** adds something to Neovim: a command, a mapping, a feature. There's nothing special about it. A plugin is just a folder of files that Neovim adds to the runtime path, laid out the way Neovim expects:

- files in its `plugin/` folder **run by themselves** as Neovim starts, after your `init.lua`;
- files in its `lua/` folder **wait**: they run only when something calls `require` for them.

`require("name")` finds `lua/name.lua`, or `lua/name/init.lua` when the plugin keeps its Lua in a folder of that name.

So a plugin's `plugin/` files usually do the small things that must happen at start, such as making a command, and its `lua/` files hold the rest until it's needed.

## Example

A plugin folder holds `plugin/weather.lua` and `lua/weather/init.lua`, and `init.lua` calls `require("weather")`.

`plugin/weather.lua` runs by itself at start, and `require` loads `lua/weather/init.lua`. So **both** files run.

## Try it

A plugin folder holds `plugin/clock.lua` and `lua/clock/init.lua`, and nothing calls `require`.

Which file runs at start? Type its path, as written above, in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be `plugin/clock.lua` (also accepted: `plugin/clock`, `plugin/`, "the plugin one", "only plugin/clock.lua"). `lua/clock/init.lua` and "both" fail.
