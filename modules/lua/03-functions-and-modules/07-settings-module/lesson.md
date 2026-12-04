+++
key = "settings-module"
work_area = "editor"
editable = ["settings.lua", "main.lua"]
project = true
builds_on = ["functions", "modules", "pcall", "maps", "pairs", "settings-table"]

[check]
type = "criteria"

[[check.items]]
name = "runs without errors"
[check.items.check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
env = { GOAL = "start" }
timeout_secs = 10

[[check.items]]
name = "defaults are the six settings"
[check.items.check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
env = { GOAL = "defaults" }
timeout_secs = 10

[[check.items]]
name = "overrides win"
[check.items.check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
env = { GOAL = "merge" }
timeout_secs = 10

[[check.items]]
name = "defaults left unchanged"
[check.items.check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
env = { GOAL = "unchanged" }
timeout_secs = 10

[[check.items]]
name = "unknown names refused"
[check.items.check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
env = { GOAL = "unknown" }
timeout_secs = 10

[[check.items]]
name = "Run shows the merged settings"
[check.items.check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
env = { GOAL = "main" }
timeout_secs = 10

[run]
cmd = ["nvim", "--clean", "-l", "main.lua"]
+++
# Project: the settings module

## Concept

This is the chapter's project. There's no new idea in it: you'll use this chapter's functions, modules and errors to turn **the settings table** into a module of its own.

A module like this keeps **defaults**, the values you get when you ask for nothing, and lets each caller **override** some of them. It's how most Neovim plugins take their options.

## Example

One step of it, on different data: a function that copies every value of one map into a new one.

```lua
local function copy(t)
  local out = {}
  for k, v in pairs(t) do
    out[k] = v
  end
  return out
end
local a = { x = 1 }
local b = copy(a)
b.x = 2
print(a.x)
```

This shows `1`: `b` is a new table, so changing it leaves `a` alone. `local b = a` would have made `b` another name for the same table.

Copy it into `main.lua` and press **Run** to see it for yourself.

## Try it

The lesson has two files. Finish `settings.lua`; its comments list three steps:

1. `M.defaults`: the six settings from **the settings table**, with the same values;
2. `M.merge(overrides)`: returns a **new** table holding every default, with each override's value in its place; `M.defaults` stays as it was;
3. an override whose name isn't in `M.defaults` is a mistake: stop with `error("unknown setting: " .. name, 0)`.

`main.lua` is ready made, and **Run** runs it. It merges `{ tabstop = 2, shiftwidth = 2 }` and prints the result sorted by name, then tries `{ tabstp = 8 }` through `pcall` and prints the error's message. When `settings.lua` is done, **Run** should print:

```
expandtab = true
number = true
relativenumber = true
shiftwidth = 2
signcolumn = yes
tabstop = 2
unknown setting: tabstp
```

Press **Run** as you go, and **Check** whenever you like: each goal ticks off on its own. Press **Reset** to go back to the starting file.

## Hint

Leave `M.defaults` alone: build the result in a new table, as the Example does.

## Check

Six goals. The check loads `settings.lua` with `require` and calls `merge` itself.

- **runs without errors:** the ready-made `main.lua` runs to the end.
- **defaults are the six settings:** `number`, `relativenumber`, `expandtab` true; `tabstop`, `shiftwidth` 4; `signcolumn` `"yes"`; and nothing else.
- **overrides win:** `merge({ tabstop = 8 })` gives `tabstop` 8 and every other default; `merge({})` gives the defaults.
- **defaults left unchanged:** after a merge, `M.defaults` still holds the defaults, and the result is a different table.
- **unknown names refused:** `merge({ wrapp = true })` stops with the error `unknown setting: wrapp`.
- **Run shows the merged settings:** **Run** prints the lines above, and `settings.lua` prints nothing of its own when it's loaded.

It draws on: Writing a function; Modules and require; Catching errors: pcall; Maps: values by name; Looping over a map: pairs; and Project: the settings table.
