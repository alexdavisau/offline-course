+++
key = "options"
work_area = "neovim"
editable = ["config/nvim/init.lua"]
nvim_config = "lesson"

[check]
type = "command"
run = ["nvim", "--headless", "-n", "-i", "NONE", "-c", "luafile $LESSON_DIR/check.lua", "-c", "cquit 3"]
env = { NVIM_LOG_FILE = "$WORK_DIR/.nvim.log" }
timeout_secs = 10
+++
# Setting options

## Concept

An **option** is one of Neovim's settings. Your config sets one by storing a value in `vim.o`, the options table:

```lua
vim.o.ignorecase = true
vim.o.scrolloff = 3
vim.o.background = "light"
```

The value's kind depends on the option:

- an on/off option takes `true` or `false`, without quotes;
- a number option takes a number, without quotes;
- a text option takes text, in quotes.

Option names are all lower case. Get the kind or the name wrong and Neovim stops reading the file at that line, so the lines below it never run.

`:help 'ignorecase'` (the name in single quotes) tells you what any option does and what kind of value it takes.

The config runs as Neovim starts, so to see a change: save and quit with `:wq`, then press **Reopen**.

## Example

These two lines turn on a highlight for the line the cursor is on, and make Neovim remember the last 500 commands you typed:

```lua
vim.o.cursorline = true
vim.o.history = 500
```

After `:wq` and **Reopen**, the cursor's line is highlighted.

## Try it

The Neovim panel has your config file, `config/nvim/init.lua`, open. Under each comment there's an empty line to type on. Set two options:

- turn on line numbers: the option is `number`;
- make tabs 4 columns wide: the option is `tabstop`, which takes a number.

Move to each empty line, press `i`, type the line, then `Esc`. Save and quit with `:wq`, then press **Reopen**: the line numbers show down the side. Then press **Check**. Press **Reset** to start again.

## Hint

If Neovim shows an error at the bottom when it opens, read the line number in it: that line has a value of the wrong kind or a misspelt name.

## Check

Neovim must start without an error, with `number` on and `tabstop` 4. `vim.opt.number = true` and `vim.cmd("set ts=4")` also pass.
