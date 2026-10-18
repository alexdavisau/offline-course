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
run = ["sh", "-c", "GOAL=start NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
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
# Project: a first config

## Concept

This is the chapter's project. There's no new idea in it: you'll use options, from **Setting options**, to write a first real config, the kind you could keep.

Four options here are new names, but not new ideas:

- `relativenumber` numbers each line by its distance from the cursor (the cursor's own line keeps its real number when `number` is on too);
- `shiftwidth` is how many columns one indent moves a line;
- `expandtab` makes indents out of spaces instead of tab characters;
- `signcolumn` is the narrow column beside the line numbers where plugins put marks. `"yes"` always shows it, so text doesn't jump sideways when a mark appears.

## Example

One on/off option and one text option, different from the ones the task asks for:

```lua
vim.o.cursorline = true
vim.o.colorcolumn = "80"
```

After `:wq` and **Reopen**, the cursor's line is highlighted, and a line is drawn down column 80.

## Try it

Write a config in `config/nvim/init.lua` that:

- turns on line numbers and relative numbers;
- makes tabs and indents 4 columns wide, made of spaces (`tabstop`, `shiftwidth`, `expandtab`);
- always shows the sign column (`signcolumn`, set to `"yes"`).

The starter has an empty line under each comment to type on; while you type in Insert mode, `Enter` starts the next line. Save and quit with `:wq`, then press **Reopen** to see the result, and press **Check**. Each goal ticks off on its own. Press **Reset** to start again.

## Hint

If one option doesn't seem to change, look at its value's kind: on/off, number or text.

## Check

Four named goals, each checked on its own, after Neovim has started with the config:

- **starts without errors:** no error from `init.lua` at start-up (Neovim's own message is shown if there is one).
- **line numbers on:** `number` and `relativenumber` are both on.
- **tabs are four spaces:** a tab character is 4 columns wide, and `>>` on a line indents it by exactly four spaces.
- **sign column always shown:** `signcolumn` is `yes` (or `yes:` and a number). An unquoted `yes` is silently ignored by Neovim, and gets its own message.

It draws on: What a config file is; Where the config lives; Values in Lua; Printing and joining text; Tables in Lua; and Setting options.
