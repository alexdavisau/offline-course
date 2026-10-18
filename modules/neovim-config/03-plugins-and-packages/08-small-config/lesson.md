+++
key = "small-config"
work_area = "neovim"
editable = [
  "config/nvim/init.lua",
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
run = ["sh", "-c", "GOAL=starts NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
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
run = ["sh", "-c", "GOAL=earlier NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10

[[check.items]]
name = "stretch: a plugin of your own"
optional = true
[check.items.check]
type = "command"
run = ["sh", "-c", "GOAL=own NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10
+++
# Project: a small config

## Concept

This is the chapter's project, and the last step of the config you've been building. There's no new idea in it: you'll split the config into files and add a plugin, with Neovim's own packages and no manager.

## Example

One step of the pattern, with a different plugin: loading `notes` from `opt/`, setting it up, and mapping a key to its command:

```lua
vim.cmd.packadd("notes")
require("notes").setup({ folder = "~/notes" })
vim.keymap.set("n", "<leader>j", "<cmd>Notes<cr>")
```

## Try it

The Neovim panel has `config/nvim/init.lua` open: the config from **Project: keys and autocommands**, with greet shipped in `data/nvim/site/pack/course/opt/greet/`. Keep everything it does, and:

1. Move the six chapter 1 options into a new file, `config/nvim/lua/settings.lua` (open it with `:e`, type them in, save with `:w ++p`), delete them from `init.lua`, and load the file with `require`.
2. Load greet with packadd, and set it up with `greeting = "Welcome"` and your own name.
3. Map `<leader>g` in Normal mode to say hello (greet's command is `:Greet`).

Save and quit with `:wq`, press **Reopen** and try Space then `g`, then press **Check**. Each goal ticks off on its own. Press **Reset** to start again.

**Stretch:** make a small plugin of your own under `data/nvim/site/pack/mine/start/<name>/`, with a file in its `plugin/` folder.

## Hint

Order matters in `init.lua`: the leader before the mappings, and greet's packadd before its setup and before anything that uses it.

## Check

Six goals, and one stretch goal:

- **starts without errors:** Neovim reads the whole config with no error.
- **settings in lua/settings.lua:** `settings` was loaded with `require`, and the chapter 1 options are all set.
- **greet loaded with packadd:** greet's `plugin/` file ran (`vim.g.loaded_greet`).
- **greet set up:** greet's setup ran with `greeting = "Welcome"` and a name that isn't empty or `"friend"`.
- **`<leader>g` greets:** pressing Space then `g` sets `vim.g.greet_last` to `Welcome, <name>!`.
- **earlier keys still work:** Space leader, `<leader>w` saves, `<leader>n` switches relative numbers, `jk` leaves Insert mode, trailing spaces trimmed on save.
- **stretch: a plugin of your own:** a folder under `pack/mine/start/` (in `data/nvim/site` or the config folder) with a Lua file in it, on the runtime path. It never blocks a pass.

It draws on: Project: keys and autocommands; The runtime path; Splitting your config into files; What a plugin is; Plugins that load at start; Setting a plugin up; Plugins that wait: packadd; and What a plugin manager does.
