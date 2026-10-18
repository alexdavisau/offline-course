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
builds_on = ["first-config", "keys-and-autocmds", "what-is-the-runtime-path", "require-a-file", "what-is-a-plugin", "pack-start", "setup", "packadd", "plugin-managers"]

[check]
type = "criteria"

[[check.items]]
name = "starts without errors"
[check.items.check]
type = "command"
run = ["sh", "-c", "GOAL=start NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10

[[check.items]]
name = "settings in lua/settings.lua"
[check.items.check]
type = "command"
run = ["sh", "-c", "GOAL=settings NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10

[[check.items]]
name = "greet loaded with packadd"
[check.items.check]
type = "command"
run = ["sh", "-c", "GOAL=packadd NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10

[[check.items]]
name = "greet set up"
[check.items.check]
type = "command"
run = ["sh", "-c", "GOAL=setup NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10

[[check.items]]
name = "<leader>g greets"
[check.items.check]
type = "command"
run = ["sh", "-c", "GOAL=greets NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10

[[check.items]]
name = "earlier keys still work"
[check.items.check]
type = "command"
run = ["sh", "-c", "GOAL=keys NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10

[[check.items]]
name = "a plugin of your own under pack/mine/start"
optional = true
[check.items.check]
type = "command"
run = ["sh", "-c", "GOAL=own NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10
+++
# Project: a small config

## Concept

This is the chapter's project, and the module's last. There's no new idea in it: you'll reshape your config from **Keymaps and autocommands** the way real configs are kept, with settings in their own file and a plugin loaded and set up.

The starter is that project's finished config. Two things are new in the working copy: an almost empty `config/nvim/lua/settings.lua`, and `greet`, waiting in `data/nvim/site/pack/course/opt/greet/`.

## Example

One step of the move, on a different option. To move `vim.o.cursorline = true` from `init.lua` into a file `lua/look.lua`:

1. `:e config/nvim/lua/look.lua`, press `i`, type the line again, press `Esc`, then `:w ++p`;
2. `:e config/nvim/init.lua`, go to the old line and delete it with `dd`;
3. on an empty line in `init.lua`, press `i` and type `require("look")`, press `Esc`, then `:w`.

## Try it

Keep everything from **Keymaps and autocommands** working, and:

- move the six settings (`number`, `relativenumber`, `tabstop`, `shiftwidth`, `expandtab`, `signcolumn`) into `config/nvim/lua/settings.lua`, and `require` it from `init.lua`;
- load `greet` with packadd;
- set greet up with `greeting = "Welcome"` and your own name;
- map `<leader>g` to say hello (greet's `:Greet` command does that).

Type just the option lines, not their comments: in a Lua file, `Enter` at the end of a comment line starts the next line with `--` as well (delete it with `x`). Save with `:w` in each file, then `:wq`, press **Reopen**, and try your keys. Press **Check**: each goal ticks off on its own. **Stretch:** add a plugin of your own under `pack/mine/start`, as in **Packages that load at start**. Press **Reset** to start again.

## Hint

Neovim runs `init.lua` from the top down: greet's packadd comes before its setup, and the leader before every `<leader>` mapping.

## Check

Six named goals and a stretch goal, each checked in a fresh Neovim started with the config:

- **starts without errors:** no error at start-up.
- **settings in lua/settings.lua:** `init.lua` loaded `settings` with `require`. Then the check sets the six options back to Neovim's defaults, clears `settings` from `package.loaded`, and runs `require("settings")` again: it must set all six (so an empty `settings.lua` with the options still in `init.lua` fails).
- **greet loaded with packadd:** greet's `plugin/` file ran, from its `opt` folder.
- **greet set up:** `greeting` is `"Welcome"` and `name` is some text other than `"friend"`.
- **<leader>g greets:** Space then `g` sets `vim.g.greet_last` to `Welcome, <your name>!`.
- **earlier keys still work:** Space is the leader, `<leader>w` saves, `<leader>n` switches relative numbers, `jk` leaves Insert mode, and spaces are trimmed on save.
- **Stretch, a plugin of your own under pack/mine/start:** a `plugin/` file under `pack/mine/start/<name>/` ran at start.

It draws on: Project: a first config; Project: keys and autocommands; The runtime path; Splitting a config into files; What a plugin is; Packages that load at start; Setting up a plugin; Packages that wait; and Plugin managers.
