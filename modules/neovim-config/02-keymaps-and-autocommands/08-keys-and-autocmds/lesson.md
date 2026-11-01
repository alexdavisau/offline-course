+++
key = "keys-and-autocmds"
work_area = "neovim"
editable = ["config/nvim/init.lua"]
nvim_config = "lesson"
project = true
builds_on = ["first-config", "what-is-a-mapping", "keymaps", "leader-key", "modes-in-a-mapping", "insert-mappings", "what-is-an-autocommand", "autocommands"]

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
name = "settings from Your config file still on"
[check.items.check]
type = "command"
run = ["nvim", "--headless", "-n", "-i", "NONE", "-c", "luafile $LESSON_DIR/check.lua", "-c", "cquit 3"]
env = { GOAL = "settings", NVIM_LOG_FILE = "$WORK_DIR/.nvim.log" }
timeout_secs = 10

[[check.items]]
name = "Space is the leader"
[check.items.check]
type = "command"
run = ["nvim", "--headless", "-n", "-i", "NONE", "-c", "luafile $LESSON_DIR/check.lua", "-c", "cquit 3"]
env = { GOAL = "leader", NVIM_LOG_FILE = "$WORK_DIR/.nvim.log" }
timeout_secs = 10

[[check.items]]
name = "<leader>w saves"
[check.items.check]
type = "command"
run = ["nvim", "--headless", "-n", "-i", "NONE", "-c", "luafile $LESSON_DIR/check.lua", "-c", "cquit 3"]
env = { GOAL = "save", NVIM_LOG_FILE = "$WORK_DIR/.nvim.log" }
timeout_secs = 10

[[check.items]]
name = "<leader>n toggles relative numbers"
[check.items.check]
type = "command"
run = ["nvim", "--headless", "-n", "-i", "NONE", "-c", "luafile $LESSON_DIR/check.lua", "-c", "cquit 3"]
env = { GOAL = "toggle", NVIM_LOG_FILE = "$WORK_DIR/.nvim.log" }
timeout_secs = 10

[[check.items]]
name = "jk leaves Insert mode"
[check.items.check]
type = "command"
run = ["nvim", "--headless", "-n", "-i", "NONE", "-c", "luafile $LESSON_DIR/check.lua", "-c", "cquit 3"]
env = { GOAL = "jk", NVIM_LOG_FILE = "$WORK_DIR/.nvim.log" }
timeout_secs = 10

[[check.items]]
name = "trailing spaces trimmed on save"
[check.items.check]
type = "command"
run = ["nvim", "--headless", "-n", "-i", "NONE", "-c", "luafile $LESSON_DIR/check.lua", "-c", "cquit 3"]
env = { GOAL = "trim", NVIM_LOG_FILE = "$WORK_DIR/.nvim.log" }
timeout_secs = 10
+++
# Project: keys and autocommands

## Concept

This is the chapter's project. There's no new idea in it: you'll add this chapter's mappings and autocommand to the config you wrote in **Your config file**.

`init.lua` starts as that project's finished config, with the ready-made `trim_spaces` function from **Autocommands in your config** added below it.

## Example

One mapping of the kind you'll write, on a different key: Space then `q` quits.

```lua
vim.keymap.set("n", "<leader>q", "<cmd>quit<cr>")
```

## Try it

Keep the settings that are already there. Below them, on the empty lines under each comment:

- make Space the leader;
- make `<leader>w` save the file, in Normal mode;
- make `<leader>n` switch relative numbers on and off, with `<cmd>set relativenumber!<cr>`;
- make `jk` in Insert mode leave Insert mode;
- run `trim_spaces` just before every write.

On each empty line press `i`, type the code, then `Esc`; for two lines in a row, press Enter between them. Type only code lines: Enter at the end of a comment line starts another comment. Save and quit with `:wq`, then press **Reopen**, and try your keys out: Space then `n` should switch the relative numbers. Then press **Check**. Each goal ticks off on its own, so you can check part-way. Press **Reset** to start again.

## Hint

If both leader mappings do nothing, look at where `vim.g.mapleader` is set: it has to come before them.

## Check

Seven goals:

- **starts without errors:** Neovim reads the whole file with no error.
- **settings from Your config file still on:** line numbers and relative numbers on, tabs and indents 4 spaces wide, the sign column always shown.
- **Space is the leader:** `vim.g.mapleader` is a single space.
- **<leader>w saves:** in a new, changed file, Space then `w` writes it to disk.
- **<leader>n toggles relative numbers:** Space then `n` switches `relativenumber`, and again switches it back.
- **jk leaves Insert mode:** typing `ihellojkx` in a new file leaves `hell`.
- **trailing spaces trimmed on save:** after `:write`, the file on disk has no spaces at the ends of its lines.

A leader mapping made before the leader was set gets its own message. It draws on: Project: your first config; What a mapping is; Keymaps in your config; The leader key; Modes in a mapping; Insert-mode mappings; What an autocommand is; and Autocommands in your config.
