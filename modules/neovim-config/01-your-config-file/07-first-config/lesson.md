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
run = ["sh", "-c", "GOAL=starts NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10

[[check.items]]
name = "line numbers on"
[check.items.check]
type = "command"
run = ["sh", "-c", "GOAL=numbers NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10

[[check.items]]
name = "tabs are four spaces"
[check.items.check]
type = "command"
run = ["sh", "-c", "GOAL=tabs NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10

[[check.items]]
name = "sign column always shown"
[check.items.check]
type = "command"
run = ["sh", "-c", "GOAL=signs NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10
+++
# Project: your first config

## Concept

This is the chapter's project. There's no new idea in it: you'll use options, values and quotes, all together, to write a small config you could really use.

## Example

One step of the pattern, with different options: a config that turns on `cursorline` (highlight the cursor's line) and sets `mouse` (a text option) to `"a"`:

```lua
vim.o.cursorline = true
vim.o.mouse = "a"
```

An on/off option takes `true`; a text option takes its text in quotes.

## Try it

The Neovim panel has `config/nvim/init.lua` open, with a comment for each step and empty lines below it. Make your config do this:

1. Show line numbers (`number`) and relative numbers (`relativenumber`: each line shows how far it is from the cursor, handy for counts such as `5j`).
2. Make tabs and indents 4 columns wide, made of spaces: `tabstop` (how wide a tab is), `shiftwidth` (how wide one indent is) and `expandtab` (on: typing Tab puts in spaces).
3. Always show the **sign column**, the narrow strip left of the numbers where tools put marks: `signcolumn` takes the text `yes`.

Save and quit with `:wq`, press **Reopen** to see it, then press **Check**. Each goal ticks off on its own, so you can check part-way. Press **Reset** to start again.

## Hint

If the sign column doesn't show and Neovim gave no error, look at the kind of value `signcolumn` takes.

## Check

Four goals:

- **starts without errors:** Neovim reads the whole config with no error.
- **line numbers on:** `number` and `relativenumber` are both on.
- **tabs are four spaces:** a tab character shows 4 columns wide, and `>>` indents a line by exactly 4 spaces (not a tab).
- **sign column always shown:** `signcolumn` is `yes`. Unquoted `yes` is silently ignored, and fails with "signcolumn is still auto: text needs quotes".

It draws on: What a config file is; Where the config lives; Values in Lua; Running some Lua; Tables in Lua; and Setting options.
