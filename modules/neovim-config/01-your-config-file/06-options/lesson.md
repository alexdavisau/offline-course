+++
key = "options"
work_area = "neovim"
editable = ["config/nvim/init.lua"]
nvim_config = "lesson"

[check]
type = "command"
run = ["sh", "-c", "NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10
+++
# Setting options

## Concept

An **option** is one of Neovim's settings, such as whether long lines wrap. Options live in the table `vim.o`, so you set one with:

```lua
vim.o.<name> = <value>
```

The value's kind depends on the option:

- on or off: `true` or `false`, with no quotes;
- a number: no quotes;
- text: in quotes.

Option names are lower case, spelt exactly as Neovim spells them. `:help` followed by an option's name tells you what it does and which kind of value it takes.

An option set in `init.lua` takes effect when Neovim starts. Save and quit with `:wq`, then press **Reopen**.

## Example

```lua
vim.o.wrap = false
vim.o.scrolloff = 5
```

After `:wq` and **Reopen**, long lines run off the edge of the window instead of wrapping, and the cursor keeps 5 lines between itself and the top or bottom of the window.

## Try it

The Neovim panel has your config, `config/nvim/init.lua`, open. Under its two comment lines:

1. turn on line numbers: the option is `number`;
2. make tabs 4 columns wide: the option is `tabstop`, a number without quotes.

Move to each empty line with `j`, press `i`, type the line, then press `Esc`. Save and quit with `:wq`, then press **Reopen**: line numbers should show down the side. Then press **Check**.

If Neovim shows an error at the bottom as it starts, press `Enter`, then fix the line the error names. Press **Reset** to go back to the starting file.

## Hint

`true`, `false` and numbers go without quotes. Only text goes in quotes.

## Check

Neovim must start without an error from `init.lua`, with `number` on and `tabstop` 4. `vim.opt.tabstop = 4` and `vim.cmd("set ts=4")` pass too. A quoted `"4"` or `"true"`, or `Number` with a capital, fails with a message that names the fix.
