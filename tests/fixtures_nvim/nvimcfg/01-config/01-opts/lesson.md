+++
key = "opts"
work_area = "neovim"
nvim_config = "lesson"
editable = ["config/nvim/init.lua"]

[check]
type = "command"
run = ["sh", "-c", "NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10
+++
# Options

## Concept

`vim.o.<name> = <value>` sets an option.

## Example

`vim.o.wrap = false` turns line wrapping off.

## Try it

Turn on line numbers and make tabs 4 columns wide. Save with `:wq`, then press **Reopen**. Press **Reset** to start over.

## Check

No start-up error; `number` is on; `tabstop` is 4.
