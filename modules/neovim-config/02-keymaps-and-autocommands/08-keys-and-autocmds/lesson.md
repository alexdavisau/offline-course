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
run = ["sh", "-c", "GOAL=starts NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10

[[check.items]]
name = "chapter 1 settings still on"
[check.items.check]
type = "command"
run = ["sh", "-c", "GOAL=chapter1 NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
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
run = ["sh", "-c", "GOAL=relnum NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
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

This is the chapter's project. There's no new idea in it: you'll add a leader, mappings and an autocommand to the config you wrote in **Your config file**, so it grows into one config you could use every day.

## Example

One step of the pattern, with different keys: a config with `,` as its leader and `<leader>q` mapped to quit:

```lua
vim.g.mapleader = ","
vim.keymap.set("n", "<leader>q", "<cmd>quit<cr>")
```

The leader line comes first, so the mapping uses `,`.

## Try it

The Neovim panel has `config/nvim/init.lua` open. It starts as the config from the last project, plus the ready-made `trim_spaces` function. Keep everything that's there, and add:

1. Space as the leader;
2. `<leader>w` saves the file, and `<leader>n` switches relative numbers on and off (`<cmd>set relativenumber!<cr>`);
3. `jk` in Insert mode leaves Insert mode;
4. trailing spaces trimmed every time a file is saved.

Save and quit with `:wq`, press **Reopen** and try each one, then press **Check**. Each goal ticks off on its own. Press **Reset** to start again.

## Hint

If Space then `w` does nothing, look at where the leader line sits compared with the mappings.

## Check

Seven goals:

- **starts without errors:** Neovim reads the whole config with no error.
- **chapter 1 settings still on:** numbers and relative numbers, 4-column tabs, 4-space indents and the sign column.
- **Space is the leader:** `vim.g.mapleader` is a single space (not `"<Space>"`).
- **`<leader>w` saves:** Space then `w` writes a changed scratch file to disk.
- **`<leader>n` switches relative numbers:** Space then `n` flips `relativenumber`.
- **jk leaves Insert mode:** `ihellojkx` leaves the line `hell`.
- **trailing spaces trimmed on save:** after `:write`, the file on disk has no spaces or tabs at the ends of its lines.

A leader set after the mappings fails the two `<leader>` goals with a message about the order. It draws on: Your first config; What a mapping is; Keymaps in your config; The leader key; Modes in a mapping; Insert-mode mappings; What an autocommand is; and Autocommands in your config.
