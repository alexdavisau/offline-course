+++
key = "small-config"
work_area = "neovim"
editable = [
  "config/nvim/init.lua",
  "config/nvim/lua/settings.lua",
  "data/nvim/site/pack/course/opt/greet/lua/greet/init.lua",
  "data/nvim/site/pack/course/opt/greet/plugin/greet.lua",
]
nvim_config = "lesson"
project = true
builds_on = ["keys-and-autocmds", "what-is-the-runtime-path", "require-a-file", "what-is-a-plugin", "pack-start", "setup", "packadd", "plugin-managers"]

[check]
type = "criteria"

[[check.items]]
name = "starts without errors"
[check.items.check]
type = "command"
run = ["nvim", "--headless", "-n", "-i", "NONE", "-c", "luafile $LESSON_DIR/check.lua", "-c", "cquit 3"]
env = { GOAL = "start", NVIM_LOG_FILE = "$WORK_DIR/.nvim.log" }
timeout_secs = 10

[[check.items]]
name = "settings in lua/settings.lua"
[check.items.check]
type = "command"
run = ["nvim", "--headless", "-n", "-i", "NONE", "-c", "luafile $LESSON_DIR/check.lua", "-c", "cquit 3"]
env = { GOAL = "settings", NVIM_LOG_FILE = "$WORK_DIR/.nvim.log" }
timeout_secs = 10

[[check.items]]
name = "greet loaded with packadd"
[check.items.check]
type = "command"
run = ["nvim", "--headless", "-n", "-i", "NONE", "-c", "luafile $LESSON_DIR/check.lua", "-c", "cquit 3"]
env = { GOAL = "packadd", NVIM_LOG_FILE = "$WORK_DIR/.nvim.log" }
timeout_secs = 10

[[check.items]]
name = "greet set up"
[check.items.check]
type = "command"
run = ["nvim", "--headless", "-n", "-i", "NONE", "-c", "luafile $LESSON_DIR/check.lua", "-c", "cquit 3"]
env = { GOAL = "setup", NVIM_LOG_FILE = "$WORK_DIR/.nvim.log" }
timeout_secs = 10

[[check.items]]
name = "<leader>g greets"
[check.items.check]
type = "command"
run = ["nvim", "--headless", "-n", "-i", "NONE", "-c", "luafile $LESSON_DIR/check.lua", "-c", "cquit 3"]
env = { GOAL = "greets", NVIM_LOG_FILE = "$WORK_DIR/.nvim.log" }
timeout_secs = 10

[[check.items]]
name = "earlier keys still work"
[check.items.check]
type = "command"
run = ["nvim", "--headless", "-n", "-i", "NONE", "-c", "luafile $LESSON_DIR/check.lua", "-c", "cquit 3"]
env = { GOAL = "earlier", NVIM_LOG_FILE = "$WORK_DIR/.nvim.log" }
timeout_secs = 10

[[check.items]]
name = "a plugin of your own under pack/mine/start"
optional = true
[check.items.check]
type = "command"
run = ["nvim", "--headless", "-n", "-i", "NONE", "-c", "luafile $LESSON_DIR/check.lua", "-c", "cquit 3"]
env = { GOAL = "own-plugin", NVIM_LOG_FILE = "$WORK_DIR/.nvim.log" }
timeout_secs = 10
+++
# Project: a small config of your own

## Concept

This is the chapter's project, and the module's last. There's no new idea in it: you'll reshape the config from **Keymaps and autocommands** the way real configs are laid out, with settings in their own file and a plugin loaded from a package.

`init.lua` starts as that project's finished config, with comments for the new steps at the bottom. `greet` waits in `data/nvim/site/pack/course/opt/greet/`, and `config/nvim/lua/settings.lua` is there with empty lines to type on.

## Example

One step of the kind you'll take, on different data: a file `lua/view.lua` that holds a single option,

```lua
vim.o.cursorline = true
```

loaded from `init.lua` with `require("view")`, in place of the line that used to sit in `init.lua`.

## Try it

Keep everything from **Keymaps and autocommands** working, and:

1. **Move the six settings into `lua/settings.lua`.** Type `:w`, then `:e config/nvim/lua/settings.lua` and Enter. Type the six settings lines there, on the empty lines (Enter between them is fine), then `:w`. Type only code lines: Enter at the end of a comment line starts another comment. Type `:e config/nvim/init.lua` and Enter to come back, and delete the old settings lines with `dd`. Then load `settings` with `require`, under its comment.
2. **Load greet with packadd**, and set it up with `greeting` set to `"Welcome"` and `name` set to your name.
3. **Map `<leader>g` in Normal mode to say hello**, with greet's `:Greet` command.

Save and quit with `:wq`, then press **Reopen**, and press Space then `g`: the bottom line welcomes you. Then press **Check**. Each goal ticks off on its own, so you can check part-way. Press **Reset** to start again.

**Stretch:** make a plugin of your own under `pack/mine/start`, like `hello` in **Packages that load at start**, that does something you'd like at start.

## Hint

If Neovim says `module 'greet' not found`, the `packadd` line has to come before the setup line.

## Check

Six goals, and one stretch goal:

- **starts without errors:** Neovim reads every file with no error.
- **settings in lua/settings.lua:** `init.lua` loads `settings` with `require`. Then the check sets `number`, `relativenumber`, `expandtab`, `tabstop`, `shiftwidth` and `signcolumn` back to Neovim's defaults, clears `package.loaded.settings` and runs `require("settings")` again: all six must come back (numbers on, 4-wide spaces, sign column always shown). Settings also left in `init.lua` still pass; an empty `settings.lua` fails.
- **greet loaded with packadd:** `vim.g.loaded_greet` is set.
- **greet set up:** `did_setup`, with `greeting` exactly `"Welcome"` and a `name` that isn't empty or `"friend"`.
- **<leader>g greets:** pressing Space then `g` sets `vim.g.greet_last` to `Welcome, <name>!`.
- **earlier keys still work:** Space is the leader, `<leader>w` saves, `<leader>n` switches relative numbers, `jk` leaves Insert mode, and spaces at line ends are trimmed on write.
- **stretch, a plugin of your own under pack/mine/start:** a `.lua` file under `pack/mine/start/<plugin>/`, in `data/nvim/site` or `config/nvim`.

It draws on: Project: keys and autocommands; What the runtime path is; Splitting a config into files; What a plugin is; Packages that load at start; Setting a plugin up; Packages that wait: packadd; and Plugin managers.
