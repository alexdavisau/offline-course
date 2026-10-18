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
run = ["sh", "-c", "GOAL=start NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10

[[check.items]]
name = "settings from Your config file still on"
[check.items.check]
type = "command"
run = ["sh", "-c", "GOAL=settings NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10

[[check.items]]
name = "Space is the leader"
[check.items.check]
type = "command"
run = ["sh", "-c", "GOAL=leader NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10

[[check.items]]
name = "<leader>w saves"
[check.items.check]
type = "command"
run = ["sh", "-c", "GOAL=save NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10

[[check.items]]
name = "<leader>n switches relative numbers"
[check.items.check]
type = "command"
run = ["sh", "-c", "GOAL=toggle NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10

[[check.items]]
name = "jk leaves Insert mode"
[check.items.check]
type = "command"
run = ["sh", "-c", "GOAL=jk NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10

[[check.items]]
name = "trailing spaces trimmed on save"
[check.items.check]
type = "command"
run = ["sh", "-c", "GOAL=trim NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10
+++
# Project: keys and autocommands

## Concept

This is the chapter's project. There's no new idea in it: you'll add mappings, a leader and an autocommand to the config you wrote in **Your config file**.

The starter is that project's finished config, with the ready-made `trim_spaces` function from **Making an autocommand** added, and an empty line at the bottom to type on.

## Example

One mapping of the same kind, with a different key and command:

```lua
vim.keymap.set("n", "<leader>q", "<cmd>q<cr>")
```

With Space as the leader, Space then `q` quits Neovim, as `:q` does.

## Try it

In `config/nvim/init.lua`:

- keep the settings from **Your config file**;
- make Space the leader;
- make `<leader>w` save the file;
- make `<leader>n` switch relative numbers on and off (`<cmd>set relativenumber!<cr>`);
- make `jk` leave Insert mode;
- trim the spaces at line ends just before every write, with the starter's `trim_spaces`.

Save and quit with `:wq`, press **Reopen**, try your keys, then press **Check**. Each goal ticks off on its own, so you can check part-way. Press **Reset** to start again.

## Hint

Every `<leader>` mapping must come after the line that sets the leader.

## Check

Seven named goals, each checked in a fresh Neovim started with the config:

- **starts without errors:** no error from `init.lua` at start-up.
- **settings from Your config file still on:** line numbers and relative numbers on, a tab 4 columns wide, `>>` indents by four spaces, and the sign column always shown.
- **Space is the leader:** `vim.g.mapleader` is a space, and no `<leader>` mapping was made before it (one made earlier uses `\`).
- **<leader>w saves:** in a changed scratch file, Space then `w` writes it to disk.
- **<leader>n switches relative numbers:** Space then `n` turns `relativenumber` off and on again.
- **jk leaves Insert mode:** typing `hellojk` then `x` in Insert mode leaves `hell`.
- **trailing spaces trimmed on save:** a scratch file written with `:write` has no spaces at its line ends on disk.

The leader goals that fail only because the leader is wrong say so. It draws on: Project: a first config; What a mapping is; Making a keymap; The leader key; Modes in a mapping; Insert-mode mappings; What an autocommand is; and Making an autocommand.
