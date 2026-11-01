+++
key = "autocommands"
work_area = "neovim"
editable = ["config/nvim/init.lua"]
nvim_config = "lesson"

[check]
type = "command"
run = ["nvim", "--headless", "-n", "-i", "NONE", "-c", "luafile $LESSON_DIR/check.lua", "-c", "cquit 3"]
env = { NVIM_LOG_FILE = "$WORK_DIR/.nvim.log" }
timeout_secs = 10
+++
# Autocommands in your config

## Concept

A config makes an autocommand with a call that has two inputs, the event's name and a **table of choices**:

```lua
vim.api.nvim_create_autocmd("BufReadPost", { callback = show_size })
```

`callback` is the choice that says what to run: a **function**, a piece of Lua with a name that runs each time it's called. `show_size` here stands for one made earlier in the file.

Give `callback` the function's name **alone**, with no brackets. `show_size()` with brackets would call the function right now, once, as the config starts, and hand `callback` whatever came back, not the function. Neovim then has nothing to run later.

## Example

With a function `beep` made earlier in the file:

```lua
vim.api.nvim_create_autocmd("InsertLeave", { callback = beep })
```

`beep` runs every time you leave Insert mode.

## Try it

`config/nvim/init.lua` already has a function called `trim_spaces`, ready made: it removes the spaces at the ends of the current file's lines. Make an autocommand that runs `trim_spaces` just before every write.

Press `i` on the empty line under the comment, type the code, then `Esc`. Save and quit with `:wq`, then press **Reopen**.

Try it out: press `G` to go to the empty line at the bottom, press `i`, type `-- end` and three spaces, then `Esc`. Save with `:w`, then press `$`: the cursor stops on the `d`, because the spaces are gone. Quit with `:q`, press **Reopen**, then **Check**. Press **Reset** to start again.

## Hint

If Neovim shows an error about `'command' or 'callback'` when it opens, look at the brackets after `trim_spaces`.

## Check

A new file with spaces at the ends of its lines is written with `:write`; the file on disk must have no spaces left at the line ends. `BufWritePost`, which trims only after the file is on disk, gets its own message, and so does `callback = trim_spaces()`.
