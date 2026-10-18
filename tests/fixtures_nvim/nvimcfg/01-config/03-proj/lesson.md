+++
key = "proj"
work_area = "neovim"
nvim_config = "lesson"
editable = [
  "config/nvim/init.lua",
  "config/nvim/pack/course/start/greet/lua/greet/init.lua",
  "config/nvim/pack/course/start/greet/plugin/greet.lua",
]
project = true
builds_on = ["opts", "plug"]

[check]
type = "criteria"

[[check.items]]
name = "line numbers show in a file"
[check.items.check]
type = "command"
run = ["sh", "-c", "GOAL=numbers NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10

[[check.items]]
name = "Space then g greets"
[check.items.check]
type = "command"
run = ["sh", "-c", "GOAL=greet NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10
+++
# Project: a small config

## Concept

No new idea.

## Example

One step: `vim.o.wrap = false`.

## Try it

Turn line numbers on, make Space the leader, set greet up with your name, and map `<leader>g` to greet's `hello`. Save with `:wq`, then press **Reopen**. Press **Reset** to start over.

## Check

Line numbers show in a file; Space then g greets. Draws on Options and Load a plugin with packadd.
