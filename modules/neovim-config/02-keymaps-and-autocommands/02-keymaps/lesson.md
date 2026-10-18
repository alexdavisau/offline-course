+++
key = "keymaps"
work_area = "neovim"
editable = ["config/nvim/init.lua"]
nvim_config = "lesson"

[check]
type = "command"
run = ["sh", "-c", "NVIM_LOG_FILE=/dev/null exec nvim --headless -n -i NONE -c \"luafile $LESSON_DIR/check.lua\" -c 'cquit 3'"]
timeout_secs = 10
+++
# Keymaps in your config

## Concept

A mapping goes in `init.lua`, one `vim.keymap.set` line per mapping, and works from the next start.

The action can be keys, written as you'd type them (`"dw"`), or a **command**, the kind you type after `:`. A command is written `<cmd>…<cr>`: `<cmd>` starts it, then comes the command, then `<cr>`, which stands for pressing Enter. So

```lua
vim.keymap.set("n", "X", "<cmd>quit<cr>")
```

makes `X` in Normal mode run `:quit`. Without `<cr>` the command is never finished, so it never runs.

`<cr>` and `<cmd>` are written in angle brackets, any capitals: `<CR>` works too.

## Example

With

```lua
vim.keymap.set("n", "U", "<cmd>quit!<cr>")
```

in `init.lua`, Neovim starts as usual, and pressing `U` in Normal mode closes it without saving, as `:q!` would.

## Try it

The Neovim panel has `config/nvim/init.lua` open. On the empty line under the comment, add a mapping so that pressing `Q` in Normal mode saves the file (the command is `w`).

Press `i`, type the line, then `Esc`. Save and quit with `:wq`, press **Reopen**, and try `Q` after making a small change. Then press **Check**. Press **Reset** to start again.

## Hint

If `Q` does nothing, look at the first input: Normal mode is `"n"`. If it shows `:w` at the bottom but doesn't save, the command isn't finished.

## Check

In a changed scratch file, pressing `Q` in Normal mode must write the file to disk. Any action that saves passes: `<cmd>w<cr>`, `:w<CR>`, `<cmd>write<cr>` or a Lua function. A mapping for Insert mode (`"i"`) and `":w"` without `<cr>` fail, each with its own message.
