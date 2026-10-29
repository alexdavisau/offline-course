+++
key = "first-config"
work_area = "neovim"
editable = ["config/nvim/init.lua"]
nvim_config = "lesson"
project = true
builds_on = ["what-is-a-config", "where-config-lives", "lua-values", "run-some-lua", "lua-tables", "options"]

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
name = "line numbers on"
[check.items.check]
type = "command"
run = ["nvim", "--headless", "-n", "-i", "NONE", "-c", "luafile $LESSON_DIR/check.lua", "-c", "cquit 3"]
env = { GOAL = "numbers", NVIM_LOG_FILE = "$WORK_DIR/.nvim.log" }
timeout_secs = 10

[[check.items]]
name = "tabs are four spaces"
[check.items.check]
type = "command"
run = ["nvim", "--headless", "-n", "-i", "NONE", "-c", "luafile $LESSON_DIR/check.lua", "-c", "cquit 3"]
env = { GOAL = "tabs", NVIM_LOG_FILE = "$WORK_DIR/.nvim.log" }
timeout_secs = 10

[[check.items]]
name = "sign column always shown"
[check.items.check]
type = "command"
run = ["nvim", "--headless", "-n", "-i", "NONE", "-c", "luafile $LESSON_DIR/check.lua", "-c", "cquit 3"]
env = { GOAL = "signs", NVIM_LOG_FILE = "$WORK_DIR/.nvim.log" }
timeout_secs = 10
+++
# Project: your first config

## Concept

This is the chapter's project. There's no new idea in it: you'll use what this chapter taught to write a small config you could really use.

Six options, set the way the last lesson showed. Some are on/off, some are numbers, one is text, so take care with each value's kind.

## Example

A different pair of options: a highlighted cursor line, and a line drawn down the screen at column 80. `colorcolumn` is a text option, so its value goes in quotes:

```lua
vim.o.cursorline = true
vim.o.colorcolumn = "80"
```

## Try it

`config/nvim/init.lua` has a comment for each step, with empty lines under it to type on. Set these options:

- line numbers on (`number`) and relative numbers on (`relativenumber`: each line shows how far it is from the cursor);
- tabs and indents 4 columns wide, made of spaces: `tabstop` (how wide a tab shows), `shiftwidth` (how wide one indent is) and `expandtab` (indent with spaces, not tab characters);
- the sign column always shown: `signcolumn = "yes"`. It's the narrow strip beside the line numbers where tools put marks.

On each empty line press `i`, type the code, then `Esc`; for two lines in a row, press Enter between them. Type only code lines: Enter at the end of a comment line starts another comment. Save and quit with `:wq`, then press **Reopen** to see the result, and press **Check**. Each goal ticks off on its own, so you can check part-way. Press **Reset** to start again.

## Hint

If one goal won't tick even though the line is there, look at its value: text needs quotes, and numbers and `true` don't.

## Check

Four goals:

- **starts without errors:** Neovim reads the whole file with no error.
- **line numbers on:** `number` and `relativenumber` are both on.
- **tabs are four spaces:** a tab shows 4 columns wide, and `>>` in a new file indents by 4 spaces, with no tab character.
- **sign column always shown:** `signcolumn` is `yes` (or `yes:` with a number). An unquoted `yes`, which Neovim silently ignores, gets its own message.

It draws on: What a config file is; Where the config file lives; Values in Lua; Running some Lua; Tables in Lua; and Setting options.
