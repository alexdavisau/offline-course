+++
key = "apply-settings"
work_area = "editor"
editable = ["settings.lua", "main.lua"]
project = true
builds_on = ["options", "headless-testing", "settings-module", "pairs", "modules"]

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
name = "apply sets every option"
[check.items.check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
env = { GOAL = "apply" }
timeout_secs = 10

[[check.items]]
name = "overrides reach Neovim"
[check.items.check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
env = { GOAL = "overrides" }
timeout_secs = 10

[[check.items]]
name = "line numbers on"
[check.items.check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
env = { GOAL = "numbers" }
timeout_secs = 10

[[check.items]]
name = "tabs are four spaces"
[check.items.check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
env = { GOAL = "tabs" }
timeout_secs = 10

[[check.items]]
name = "sign column always shown"
[check.items.check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
env = { GOAL = "signs" }
timeout_secs = 10

[run]
cmd = ["nvim", "--clean", "-l", "main.lua"]
+++
# Project: apply the settings

## Concept

This is the chapter's project, and the end of the running project. There's no new idea in it: the settings module from **Functions and modules** gets one more function, which sets its settings in a running Neovim, and a headless test checks the result.

The six settings are the same ones the Neovim config course's first config sets by hand, so the finished `settings.lua` can go straight into a real config.

## Example

One step of it, on a different option: setting an option whose name is held in a variable.

```lua
local name = "scrolloff"
vim.o[name] = 3
print(name .. " is " .. vim.o[name])
```

Output:

```
scrolloff is 3
```

`vim.o` is a table too, so `vim.o[name]` reads or sets the option whose name is in `name`.

Copy it into `main.lua` and press **Run** to see it for yourself.

## Try it

The lesson has two files. `settings.lua` starts as **the settings module** project left it. Add the step its comment describes:

- `M.apply(overrides)`: merges the overrides with the defaults, sets every merged setting as a Neovim option, and returns the merged table.

`main.lua` is ready made, and **Run** runs it: a headless test that applies the settings with no overrides, checks each option with `assert`, and prints `settings applied` last. Until `apply` works, it stops with an error. When it's done, **Run** should print:

```
settings applied
```

Press **Run** as you go, and **Check** whenever you like: each goal ticks off on its own. Press **Reset** to go back to the starting file.

## Hint

`apply` can use `M.merge` for the merging, so unknown names are still refused.

## Going further

To use the module in your own Neovim, copy `settings.lua` into the `lua` folder beside your `init.lua`, and add one line to `init.lua`:

```lua
require("settings").apply({})
```

If you did the Neovim config course, its small config already has a `lua/settings.lua` that sets the same six options. This one replaces it: copy it over that file, and change that config's `require("settings")` line to the one above. A module only returns its table, so without `.apply({})` the options are never set.

## Check

Six goals. Each runs in a fresh Neovim. Apart from the first, each loads `settings.lua`, sets the six options to other values, and only then calls `apply`, so the options must be set by `apply` itself.

- **runs without errors:** the ready-made `main.lua` runs to the end and prints `settings applied`.
- **apply sets every option:** after `apply({})`, `number`, `relativenumber` and `expandtab` are on, `tabstop` and `shiftwidth` are 4, and `signcolumn` is `yes`. It returns the merged table, so `apply({ tabstop = 2 })` returns one with `tabstop` 2.
- **overrides reach Neovim:** `apply({ tabstop = 2 })` sets `tabstop` to 2 and the rest to the defaults; `apply({ wrapp = true })` still stops with `unknown setting: wrapp`.
- **line numbers on**, **tabs are four spaces** (a tab shows 4 columns wide, and `>>` indents by 4 spaces), **sign column always shown:** true after `apply({})`, as in the Neovim config course's first config.

It draws on: Options from Lua: vim.o; Testing headless: assert; Project: the settings module; Looping over a map: pairs; and Modules and require.
