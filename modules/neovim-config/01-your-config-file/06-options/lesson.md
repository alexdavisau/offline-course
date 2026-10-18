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

An **option** is one of Neovim's settings. A config sets one with a line like this:

```lua
vim.o.wrap = false
```

That's `<name>` inside the table `vim.o`, given a new value. The value's kind must suit the option:

- an on/off option takes `true` or `false`, with no quotes;
- a number option takes a number, with no quotes: `vim.o.scrolloff = 8`;
- a text option takes text in quotes: `vim.o.mouse = "a"`.

Option names are all lowercase. Neovim reads the config only as it starts, so to see a change, save and quit, then start Neovim again.

## Example

A config holding these two lines:

```lua
vim.o.cursorline = true
vim.o.shiftwidth = 2
```

highlights the line the cursor is on, and makes each indent 2 columns wide, the next time Neovim starts.

## Try it

The Neovim panel has this lesson's `config/nvim/init.lua` open. Under each comment there's an empty line:

1. turn on line numbers (the option `number`);
2. make tabs 4 columns wide (the option `tabstop`).

Move to each empty line, press `i`, type the line, then `Esc`. Save and quit with `:wq`, then press **Reopen**: Neovim starts with your config, and the line numbers show. Then press **Check**. Press **Reset** to start again.

## Hint

If Neovim shows a red error when it starts, read the line number it gives: the most common slip is quotes round a number or round `true`.

## Check

The config must start without an error, `number` must be on and `tabstop` must be 4. `vim.opt.number = true` and `vim.cmd("set tabstop=4")` pass too. `"4"`, `"true"` and `Number` each fail with Neovim's error and a plain fix.
